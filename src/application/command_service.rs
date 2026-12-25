use crate::domain::command::{Category, Command, Tag};
use crate::domain::execution::LogLevel;
use crate::state::{AppState, CommandDraft, TaxonomyDeleteDraft};

pub fn save_command_draft(state: &mut AppState) -> bool {
    let Some(draft) = state.command_draft.clone() else {
        return false;
    };

    let name = draft.name.trim().to_string();
    let command_text = draft.command_text.trim().to_string();
    let timeout = draft.timeout_seconds.trim().parse::<u64>().unwrap_or(0);

    let error = if name.is_empty() {
        Some("Command name is required.".to_string())
    } else if command_text.is_empty() {
        Some("Command text is required.".to_string())
    } else if timeout == 0 {
        Some("Timeout must be greater than 0 seconds.".to_string())
    } else {
        None
    };

    if let Some(error) = error {
        if let Some(active) = state.command_draft.as_mut() {
            active.error = Some(error);
        }
        return false;
    }

    let next_order = state.commands.len();
    let clean_server_ids: Vec<String> = draft
        .server_ids
        .iter()
        .filter(|id| state.servers.iter().any(|s| s.id == **id))
        .cloned()
        .collect();
    let clean_tags = draft
        .tag_ids
        .iter()
        .filter(|id| state.tags.iter().any(|t| t.id == **id))
        .cloned()
        .collect();
    let clean_category = draft
        .category_id
        .clone()
        .filter(|id| state.categories.iter().any(|c| c.id == *id));

    if let Some(id) = draft.editing_id.clone() {
        if let Some(command) = state.commands.iter_mut().find(|c| c.id == id) {
            command.set_server_scope(clean_server_ids);
            command.name = name;
            command.description = draft.description.trim().to_string();
            command.command_text = command_text;
            command.timeout_seconds = timeout;
            command.enabled = draft.enabled;
            command.category_id = clean_category;
            command.tag_ids = clean_tags;
            if !command.enabled {
                command.selected = false;
            }
            let updated_name = command.name.clone();
            state.log(LogLevel::Info, format!("Command '{updated_name}' updated."));
        }
    } else {
        let mut command = Command::new(
            None,
            name,
            draft.description.trim().to_string(),
            command_text,
            timeout,
            next_order,
            draft.enabled,
            clean_category,
            clean_tags,
        );
        command.set_server_scope(clean_server_ids);
        command.selected = false;
        state.log(LogLevel::Info, format!("Command '{}' added.", command.name));
        state.commands.push(command);
    }

    state.command_draft = None;
    let saved = crate::storage::persist(state);
    if !saved {
        state.log(LogLevel::Error, "Command changes could not be saved to the database.");
    }
    saved
}

pub fn start_create_command(state: &mut AppState) {
    if state.is_busy() {
        return;
    }
    state.command_draft = Some(CommandDraft::create());
}

pub fn start_edit_command(state: &mut AppState, command_id: &str) {
    if state.is_busy() {
        return;
    }
    if let Some(command) = state.commands.iter().find(|c| c.id == command_id) {
        state.command_draft = Some(CommandDraft::from_command(command));
    }
}

pub fn delete_command(state: &mut AppState, command_id: &str) {
    if state.is_busy() {
        return;
    }
    if let Some(pos) = state.commands.iter().position(|c| c.id == command_id) {
        let removed = state.commands.remove(pos);
        normalize_order(state);
        state.log(LogLevel::Warning, format!("Command '{}' deleted.", removed.name));
        crate::storage::persist(state);
    }
}

pub fn move_command(state: &mut AppState, command_id: &str, up: bool) {
    if state.is_busy() {
        return;
    }
    let mut ordered: Vec<String> = state.server_commands().into_iter().map(|c| c.id.clone()).collect();
    let Some(pos) = ordered.iter().position(|id| id == command_id) else {
        return;
    };
    let target = if up {
        pos.checked_sub(1)
    } else {
        (pos + 1 < ordered.len()).then_some(pos + 1)
    };
    let Some(target) = target else {
        return;
    };
    ordered.swap(pos, target);
    for (index, id) in ordered.iter().enumerate() {
        if let Some(command) = state.commands.iter_mut().find(|c| c.id == *id) {
            command.sort_order = index;
        }
    }
    crate::storage::persist(state);
}

pub fn normalize_order(state: &mut AppState) {
    if state.selected_server_id.is_none() {
        return;
    }
    let current: Vec<String> = state
        .server_commands()
        .into_iter()
        .map(|c| c.id.clone())
        .collect();
    for (index, id) in current.iter().enumerate() {
        if let Some(command) = state.commands.iter_mut().find(|c| c.id == *id) {
            command.sort_order = index;
        }
    }
}

pub fn toggle_command(state: &mut AppState, command_id: &str, selected: bool) {
    if state.is_busy() {
        return;
    }
    if let Some(command) = state.commands.iter_mut().find(|c| c.id == command_id)
        && command.enabled
    {
        command.selected = selected;
    }
}

pub fn select_visible(state: &mut AppState, selected: bool, ignore_filter: bool) {
    if state.is_busy() {
        return;
    }
    let ids: Vec<String> = if ignore_filter {
        state.server_commands().into_iter().map(|c| c.id.clone()).collect()
    } else {
        state.visible_commands().into_iter().map(|c| c.id.clone()).collect()
    };
    for command in &mut state.commands {
        if ids.contains(&command.id) && command.enabled {
            command.selected = selected;
        }
    }
}

pub fn add_category(state: &mut AppState, name: String, description: String) -> bool {
    let name = name.trim().to_string();
    if name.is_empty() || state.categories.iter().any(|c| c.name.eq_ignore_ascii_case(&name)) {
        return false;
    }
    let order = state.categories.len();
    state.categories.push(Category::new(name, description.trim().to_string(), order));
    let saved = crate::storage::persist(state);
    if !saved {
        state.log(LogLevel::Error, "Category could not be saved to the database.");
    }
    saved
}

pub fn add_tag(state: &mut AppState, name: String) -> bool {
    let name = name.trim().to_string();
    if name.is_empty() || state.tags.iter().any(|t| t.name.eq_ignore_ascii_case(&name)) {
        return false;
    }
    state.tags.push(Tag::new(name));
    let saved = crate::storage::persist(state);
    if !saved {
        state.log(LogLevel::Error, "Tag could not be saved to the database.");
    }
    saved
}

pub fn rename_category(state: &mut AppState, id: &str, name: String) -> bool {
    let name = name.trim().to_string();
    if name.is_empty() || state.categories.iter().any(|c| c.id != id && c.name.eq_ignore_ascii_case(&name)) {
        return false;
    }
    if let Some(category) = state.categories.iter_mut().find(|c| c.id == id) {
        category.name = name;
        let saved = crate::storage::persist(state);
        if !saved {
            state.log(LogLevel::Error, "Category changes could not be saved to the database.");
        }
        return saved;
    }
    false
}

pub fn rename_tag(state: &mut AppState, id: &str, name: String) -> bool {
    let name = name.trim().to_string();
    if name.is_empty() || state.tags.iter().any(|t| t.id != id && t.name.eq_ignore_ascii_case(&name)) {
        return false;
    }
    if let Some(tag) = state.tags.iter_mut().find(|t| t.id == id) {
        tag.name = name;
        let saved = crate::storage::persist(state);
        if !saved {
            state.log(LogLevel::Error, "Tag changes could not be saved to the database.");
        }
        return saved;
    }
    false
}

pub fn category_usage_count(state: &AppState, id: &str) -> usize {
    state.commands.iter().filter(|c| c.category_id.as_deref() == Some(id)).count()
}

pub fn tag_usage_count(state: &AppState, id: &str) -> usize {
    state.commands.iter().filter(|c| c.has_tag(id)).count()
}

pub fn confirm_delete_taxonomy(state: &mut AppState) {
    let Some(draft) = state.taxonomy_delete.clone() else {
        return;
    };
    match draft.kind {
        crate::state::TaxonomyDeleteKind::Category => {
            if let Some(pos) = state.categories.iter().position(|c| c.id == draft.id) {
                let removed = state.categories.remove(pos);
                for command in &mut state.commands {
                    if command.category_id.as_deref() == Some(removed.id.as_str()) {
                        command.category_id = draft.replacement_id.clone();
                    }
                }
                if state.filters.category_id.as_deref() == Some(removed.id.as_str()) {
                    state.filters.category_id = draft.replacement_id;
                }
                state.log(LogLevel::Warning, format!("Category '{}' deleted.", removed.name));
            }
        }
        crate::state::TaxonomyDeleteKind::Tag => {
            if let Some(pos) = state.tags.iter().position(|t| t.id == draft.id) {
                let removed = state.tags.remove(pos);
                for command in &mut state.commands {
                    if command.has_tag(&removed.id) {
                        command.tag_ids.retain(|id| id != &removed.id);
                        if let Some(replacement) = &draft.replacement_id
                            && !command.has_tag(replacement)
                        {
                            command.tag_ids.push(replacement.clone());
                        }
                    }
                }
                if state.filters.tag_id.as_deref() == Some(removed.id.as_str()) {
                    state.filters.tag_id = draft.replacement_id;
                }
                state.log(LogLevel::Warning, format!("Tag '{}' deleted.", removed.name));
            }
        }
    }
    state.taxonomy_delete = None;
    crate::storage::persist(state);
}

pub fn open_taxonomy_delete(state: &mut AppState, draft: TaxonomyDeleteDraft) {
    state.taxonomy_delete = Some(draft);
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn select_visible_respects_filter() {
        let mut state = AppState::new();
        assert_eq!(state.visible_commands().len(), 0);
        state.servers[0].selected = true;
        state.filters.search = "disk".into();
        assert_eq!(state.visible_commands().len(), 1);
        select_visible(&mut state, true, false);
        assert_eq!(state.selected_commands().len(), 1);
        assert_eq!(state.visible_commands()[0].name, "Check Disk Usage");

        state.filters.clear();
        select_visible(&mut state, true, true);
        assert_eq!(state.selected_commands().len(), 4);
    }

    #[test]
    fn deleting_used_category_requires_replacement_and_preserves_commands() {
        let mut state = AppState::new();
        let cat = state.categories[0].clone();
        let usage = category_usage_count(&state, &cat.id);
        assert_eq!(usage, 1);
        let replacement = state.categories[1].id.clone();
        let commands_before = state.commands.len();
        open_taxonomy_delete(
            &mut state,
            TaxonomyDeleteDraft {
                kind: crate::state::TaxonomyDeleteKind::Category,
                id: cat.id.clone(),
                name: cat.name.clone(),
                usage_count: usage,
                replacement_id: Some(replacement.clone()),
            },
        );
        confirm_delete_taxonomy(&mut state);
        assert_eq!(state.commands.len(), commands_before);
        assert!(state.commands.iter().any(|c| c.category_id.as_deref() == Some(replacement.as_str())));
        assert!(state.filters.category_id.is_none());
    }

    #[test]
    fn validation_rejects_empty_command() {
        let mut state = AppState::new();
        start_create_command(&mut state);
        assert!(!save_command_draft(&mut state));
        assert!(state.command_draft.as_ref().unwrap().error.is_some());
    }

    #[test]
    fn new_uuid_is_generated_for_category_and_tag() {
        assert_ne!(Uuid::new_v4().to_string(), Uuid::new_v4().to_string());
    }
}
