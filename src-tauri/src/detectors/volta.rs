use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run, CmdOutput};

pub fn is_available() -> bool {
    crate::shell::which("volta")
}

/// Parses `volta list all --format plain` output. Each line looks like:
///   "runtime node 20.11.0 default"
///   "runtime node 18.19.0"
/// We only care about the node runtime rows here; npm/yarn/pnpm pins show up
/// as "package" rows and are left for a future version.
pub fn scan() -> Vec<RuntimeInfo> {
    if !is_available() {
        return vec![];
    }
    let out = match run("volta", &["list", "all", "--format", "plain"]) {
        Some(o) if o.success => o,
        _ => return vec![],
    };

    let versions: Vec<VersionEntry> = out
        .stdout
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 && parts[0] == "runtime" && parts[1] == "node" {
                Some(VersionEntry {
                    version: parts[2].to_string(),
                    active: parts.get(3) == Some(&"default"),
                    scope: None,
                })
            } else {
                None
            }
        })
        .collect();

    if versions.is_empty() {
        return vec![];
    }

    vec![RuntimeInfo {
        language: "node".to_string(),
        manager: "volta".to_string(),
        versions,
        unmanaged: false,
    }]
}

pub fn install(version: &str) -> Option<CmdOutput> {
    // `volta install node@<version>` also sets it as the new default.
    run("volta", &["install", &format!("node@{version}")])
}

/// Volta doesn't have a separate "switch" verb for runtimes: installing a
/// version makes it the default, so switching re-runs install.
pub fn switch_global(version: &str) -> Option<CmdOutput> {
    install(version)
}

/// Pins the version for one project only, via `volta pin` — writes into
/// that project's package.json, so it only works where one already exists.
pub fn switch_local(version: &str, project_dir: &str) -> Option<CmdOutput> {
    crate::shell::run_in(
        "volta",
        &["pin", &format!("node@{version}")],
        project_dir,
    )
}

/// Volta can only uninstall the tool entirely (not a single pinned version),
/// so this removes node altogether; the caller should warn the user.
pub fn remove_all() -> Option<CmdOutput> {
    run("volta", &["uninstall", "node"])
}
