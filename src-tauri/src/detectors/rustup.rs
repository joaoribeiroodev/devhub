use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run, CmdOutput};

pub fn is_available() -> bool {
    crate::shell::which("rustup")
}

pub fn scan() -> Vec<RuntimeInfo> {
    if !is_available() {
        return vec![];
    }
    let out = match run("rustup", &["toolchain", "list"]) {
        Some(o) => o,
        None => return vec![],
    };

    let versions: Vec<VersionEntry> = out
        .stdout
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            // Real-world lines look like "stable-x86_64-... (active, default)"
            // or "stable-x86_64-... (default)" depending on rustup version,
            // so just look for the word, not the exact "(default)" shape.
            let active = l.contains("default");
            let name = l
                .split(" (")
                .next()
                .unwrap_or(l)
                .trim()
                .to_string();
            VersionEntry {
                version: name,
                active,
                scope: None,
            }
        })
        .collect();

    if versions.is_empty() {
        return vec![];
    }

    vec![RuntimeInfo {
        language: "rust".to_string(),
        manager: "rustup".to_string(),
        versions,
        unmanaged: false,
    }]
}

pub fn install(toolchain: &str) -> Option<CmdOutput> {
    run("rustup", &["toolchain", "install", toolchain])
}

pub fn switch_global(toolchain: &str) -> Option<CmdOutput> {
    run("rustup", &["default", toolchain])
}

/// Pins the toolchain for one project only, via a directory override
/// (rustup tracks this itself, keyed by the project's path — no file is
/// written into the project).
pub fn switch_local(toolchain: &str, project_dir: &str) -> Option<CmdOutput> {
    crate::shell::run_in("rustup", &["override", "set", toolchain], project_dir)
}

pub fn remove(toolchain: &str) -> Option<CmdOutput> {
    run("rustup", &["toolchain", "uninstall", toolchain])
}
