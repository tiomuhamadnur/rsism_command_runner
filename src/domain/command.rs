use uuid::Uuid;

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub description: String,
    pub sort_order: usize,
}

impl Category {
    pub fn new(name: String, description: String, sort_order: usize) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            description,
            sort_order,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Tag {
    pub id: String,
    pub name: String,
}

impl Tag {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Command {
    pub id: String,
    /// Legacy single-server field kept in sync with `server_ids.first()` for compatibility.
    /// `None` means global command usable on all selected servers.
    pub server_id: Option<String>,
    /// Multi-server scope. Empty means Global (applies to all selected servers).
    pub server_ids: Vec<String>,
    pub name: String,
    pub description: String,
    pub command_text: String,
    pub timeout_seconds: u64,
    pub sort_order: usize,
    pub enabled: bool,
    pub selected: bool,
    pub category_id: Option<String>,
    pub tag_ids: Vec<String>,
}

impl Command {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        server_id: Option<String>,
        name: String,
        description: String,
        command_text: String,
        timeout_seconds: u64,
        sort_order: usize,
        enabled: bool,
        category_id: Option<String>,
        tag_ids: Vec<String>,
    ) -> Self {
        let server_ids = server_id.iter().cloned().collect();
        Self {
            id: Uuid::new_v4().to_string(),
            server_id,
            server_ids,
            name,
            description,
            command_text,
            timeout_seconds,
            sort_order,
            enabled,
            selected: false,
            category_id,
            tag_ids,
        }
    }

    pub fn set_server_scope(&mut self, mut server_ids: Vec<String>) {
        server_ids.dedup();
        self.server_id = server_ids.first().cloned();
        self.server_ids = server_ids;
    }

    #[allow(dead_code)]
    pub fn is_global(&self) -> bool {
        self.server_ids.is_empty()
    }

    pub fn applies_to_server(&self, server_id: &str) -> bool {
        self.server_ids.is_empty() || self.server_ids.iter().any(|id| id == server_id)
    }

    pub fn matches_filter(
        &self,
        category_id: Option<&str>,
        tag_id: Option<&str>,
        search: &str,
    ) -> bool {
        if let Some(category) = category_id
            && self.category_id.as_deref() != Some(category)
        {
            return false;
        }
        if let Some(tag) = tag_id
            && !self.tag_ids.iter().any(|id| id == tag)
        {
            return false;
        }
        let query = search.trim().to_lowercase();
        if query.is_empty() {
            return true;
        }
        self.name.to_lowercase().contains(&query)
            || self.description.to_lowercase().contains(&query)
            || self.command_text.to_lowercase().contains(&query)
    }

    pub fn has_tag(&self, tag_id: &str) -> bool {
        self.tag_ids.iter().any(|id| id == tag_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_command() -> Command {
        Command::new(
            Some("server-1".into()),
            "Restart Zabbix Agent".into(),
            "Restart service".into(),
            "sudo systemctl restart zabbix-agent".into(),
            60,
            0,
            true,
            Some("cat-service".into()),
            vec!["tag-restart".into(), "tag-zabbix".into()],
        )
    }

    #[test]
    fn filter_by_category_tag_and_search() {
        let cmd = sample_command();
        assert!(cmd.matches_filter(Some("cat-service"), Some("tag-zabbix"), "RESTART"));
        assert!(!cmd.matches_filter(Some("cat-monitoring"), None, ""));
        assert!(!cmd.matches_filter(None, Some("tag-other"), ""));
        assert!(cmd.matches_filter(None, None, "systemctl"));
        assert!(!cmd.matches_filter(None, None, "postgresql"));
        assert!(cmd.matches_filter(None, None, "  "));
    }

    #[test]
    fn selection_starts_deselected_and_has_tag_works() {
        let cmd = sample_command();
        assert!(!cmd.selected);
        assert!(cmd.has_tag("tag-restart"));
        assert!(!cmd.has_tag("tag-daily"));
    }
}
