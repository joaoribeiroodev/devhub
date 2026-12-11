use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run, CmdOutput};

pub fn is_available() -> bool {
    crate::shell::which("pyenv")
}

/// `pyenv version` prints e.g. "3.12.1 (set by /home/user/.pyenv/version)"
fn active_version() -> Option<String> {
    run("pyenv", &["version"]).and_then(|o| {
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
    let installed = run("pyenv", &["versions", "--bare"])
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
        language: "python".to_string(),
        manager: "pyenv".to_string(),
        versions,
        unmanaged: false,
    }]
}

pub fn install(version: &str) -> Option<CmdOutput> {
    run("pyenv", &["install", version])
}

pub fn switch_global(version: &str) -> Option<CmdOutput> {
    run("pyenv", &["global", version])
}

/// Pins the version for one project only, via that project's
/// `.python-version` file.
pub fn switch_local(version: &str, project_dir: &str) -> Option<CmdOutput> {
    crate::shell::run_in("pyenv", &["local", version], project_dir)
}

pub fn remove(version: &str) -> Option<CmdOutput> {
    run("pyenv", &["uninstall", "-f", version])
}
