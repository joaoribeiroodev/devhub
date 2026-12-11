use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run, CmdOutput};

pub fn is_available() -> bool {
    crate::shell::which("asdf")
}

/// Maps asdf plugin names to our normalized language ids.
fn normalize(plugin: &str) -> String {
    match plugin {
        "nodejs" => "node".to_string(),
        "python" => "python".to_string(),
        "golang" => "go".to_string(),
        "ruby" => "ruby".to_string(),
        "rust" => "rust".to_string(),
        "java" => "java".to_string(),
        other => other.to_string(),
    }
}

/// Reverses `normalize`: turns our normalized language id back into the
/// asdf plugin name asdf itself expects on the command line.
pub fn denormalize(language: &str) -> String {
    match language {
        "node" => "nodejs".to_string(),
        "go" => "golang".to_string(),
        other => other.to_string(),
    }
}

/// Returns the normalized language ids this manager currently claims
/// (has a plugin installed for), so the fallback/system scan can skip them.
/// Kept for future use by other callers; `detectors::scan_all` currently
/// derives this from the scan results instead.
#[allow(dead_code)]
pub fn claimed_languages() -> Vec<String> {
    if !is_available() {
        return vec![];
    }
    plugin_list().into_iter().map(|p| normalize(&p)).collect()
}

fn plugin_list() -> Vec<String> {
    run("asdf", &["plugin", "list"])
        .map(|o| {
            o.stdout
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Current active version per plugin, from `asdf current`.
/// Lines look like: "nodejs          20.11.0         /home/user/.tool-versions"
fn current_versions() -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    if let Some(out) = run("asdf", &["current"]) {
        for line in out.stdout.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                map.insert(parts[0].to_string(), parts[1].to_string());
            }
        }
    }
    map
}

pub fn scan() -> Vec<RuntimeInfo> {
    if !is_available() {
        return vec![];
    }
    let plugins = plugin_list();
    let currents = current_versions();
    let mut result = vec![];

    for plugin in plugins {
        let installed = run("asdf", &["list", &plugin])
            .map(|o| {
                o.stdout
                    .lines()
                    .map(|l| l.trim().trim_start_matches('*').trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        if installed.is_empty() {
            continue;
        }

        let active = currents.get(&plugin).cloned();
        let versions = installed
            .into_iter()
            .map(|v| VersionEntry {
                active: Some(&v) == active.as_ref(),
                version: v,
                scope: None,
            })
            .collect();

        result.push(RuntimeInfo {
            language: normalize(&plugin),
            manager: "asdf".to_string(),
            versions,
            unmanaged: false,
        });
    }

    result
}

pub fn install(language: &str, version: &str) -> Option<CmdOutput> {
    let plugin = denormalize(language);
    run("asdf", &["install", &plugin, version])
}

/// Sets the given version as the global default for this plugin.
pub fn switch_global(language: &str, version: &str) -> Option<CmdOutput> {
    let plugin = denormalize(language);
    run("asdf", &["global", &plugin, version])
}

/// Pins the version for one project only, by writing/updating that
/// project's `.tool-versions` file.
pub fn switch_local(language: &str, version: &str, project_dir: &str) -> Option<CmdOutput> {
    let plugin = denormalize(language);
    crate::shell::run_in("asdf", &["local", &plugin, version], project_dir)
}

pub fn remove(language: &str, version: &str) -> Option<CmdOutput> {
    let plugin = denormalize(language);
    run("asdf", &["uninstall", &plugin, version])
}
