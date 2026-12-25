use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    println!("cargo:rerun-if-changed=assets/app-icon.rc");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_obj = out_dir.join("app-icon.res.o");
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    let result = if target_env == "msvc" {
        Command::new("rc")
            .args(["/fo"])
            .arg(&res_obj)
            .arg("assets/app-icon.rc")
            .status()
    } else {
        Command::new(env::var("WINDRES").unwrap_or_else(|_| "windres".to_string()))
            .args(["-i", "assets/app-icon.rc", "-o"])
            .arg(&res_obj)
            .status()
    };

    match result {
        Ok(status) if status.success() => {
            println!("cargo:rustc-link-arg={}", res_obj.display());
        }
        _ => println!("cargo:warning=resource compiler not found; EXE icon resource not embedded"),
    }
}
