use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run, CmdOutput};

pub fn is_available() -> bool {
    crate::shell::which("goenv")
}

/// `goenv version` prints e.g. "1.22.0 (set by /home/user/.goenv/version)"
/// or "system (set by ...)" when no version is pinned — same shape as pyenv.
fn active_version() -> Option<String> {
    run("goenv", &["version"]).and_then(|o| {
        o.stdout
            .split_whitespace()
            .next()
            .map(|s| s.to_string())
    })
}

pub fn scan() -> Vec<RuntimeInfo> {
    if !is_available() {
        return vec![];
    }
    let installed = run("goenv", &["versions", "--bare"])
        .map(|o| {
            o.stdout
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    if installed.is_empty() {
        return vec![];
    }

    let active = active_version();
    let versions = installed
        .into_iter()
        .map(|v| VersionEntry {
            active: Some(&v) == active.as_ref(),
            version: v,
            scope: None,
        })
        .collect();

    vec![RuntimeInfo {
        language: "go".to_string(),
        manager: "goenv".to_string(),
        versions,
        unmanaged: false,
    }]
}

pub fn install(version: &str) -> Option<CmdOutput> {
    run("goenv", &["install", version])
}

pub fn switch_global(version: &str) -> Option<CmdOutput> {
    run("goenv", &["global", version])
}

/// Pins the version for one project only, via that project's `.go-version`
/// file.
pub fn switch_local(version: &str, project_dir: &str) -> Option<CmdOutput> {
    crate::shell::run_in("goenv", &["local", version], project_dir)
}

pub fn remove(version: &str) -> Option<CmdOutput> {
    run("goenv", &["uninstall", "-f", version])
}
