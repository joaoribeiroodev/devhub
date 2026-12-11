use crate::model::{GlobalPackage, GlobalPackageGroup};
use crate::shell::{run, which};
use serde_json::Value;

pub fn scan_all() -> Vec<GlobalPackageGroup> {
    let mut groups = vec![];
    if let Some(g) = scan_npm() {
        groups.push(g);
    }
    if let Some(g) = scan_pipx_or_pip() {
        groups.push(g);
    }
    if let Some(g) = scan_cargo() {
        groups.push(g);
    }
    groups
}

fn scan_npm() -> Option<GlobalPackageGroup> {
    if !which("npm") {
        return None;
    }
    let out = run("npm", &["ls", "-g", "--depth=0", "--json"])?;
    let json: Value = serde_json::from_str(&out.stdout).ok()?;
    let deps = json.get("dependencies")?.as_object()?;

    let packages = deps
        .iter()
        .filter(|(name, _)| name.as_str() != "npm") // npm itself, not very interesting
        .map(|(name, info)| GlobalPackage {
            name: name.clone(),
            version: info
                .get("version")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
        })
        .collect();

    Some(GlobalPackageGroup {
        ecosystem: "npm".to_string(),
        note: None,
        packages,
    })
}

/// Prefers pipx (each tool in its own isolated venv) over a flat `pip list`,
/// which mixes real apps with transitive libs and risks breaking the system
/// Python if touched carelessly.
fn scan_pipx_or_pip() -> Option<GlobalPackageGroup> {
    if which("pipx") {
        let out = run("pipx", &["list", "--short"])?;
        let packages = out
            .stdout
            .lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                let name = parts.next()?.to_string();
                let version = parts.next().map(|s| s.to_string());
                Some(GlobalPackage { name, version })
            })
            .collect();
        return Some(GlobalPackageGroup {
            ecosystem: "python".to_string(),
            note: Some("via pipx (isolado)".to_string()),
            packages,
        });
    }

    if which("pip3") || which("pip") {
        let bin = if which("pip3") { "pip3" } else { "pip" };
        let out = run(bin, &["list", "--format=json", "--not-required"])?;
        let json: Value = serde_json::from_str(&out.stdout).ok()?;
        let packages = json
            .as_array()?
            .iter()
            .filter_map(|v| {
                let name = v.get("name")?.as_str()?.to_string();
                let version = v.get("version").and_then(|x| x.as_str()).map(|s| s.to_string());
                Some(GlobalPackage { name, version })
            })
            .collect();
        return Some(GlobalPackageGroup {
            ecosystem: "python".to_string(),
            note: Some("pip global (sem isolamento, considere instalar pipx)".to_string()),
            packages,
        });
    }

    None
}

/// `cargo install --list` output looks like:
///   ripgrep v14.1.0:
///       rg
///   cargo-watch v8.5.2:
///       cargo-watch
fn scan_cargo() -> Option<GlobalPackageGroup> {
    if !which("cargo") {
        return None;
    }
    let out = run("cargo", &["install", "--list"])?;
    let packages = out
        .stdout
        .lines()
        .filter(|l| !l.starts_with(' ') && l.contains(" v"))
        .filter_map(|l| {
            let mut parts = l.trim_end_matches(':').splitn(2, " v");
            let name = parts.next()?.to_string();
            let version = parts.next().map(|s| s.to_string());
            Some(GlobalPackage { name, version })
        })
        .collect();

    Some(GlobalPackageGroup {
        ecosystem: "cargo".to_string(),
        note: None,
        packages,
    })
}

pub fn remove_package(ecosystem: &str, name: &str) -> Option<crate::shell::CmdOutput> {
    match ecosystem {
        "npm" => run("npm", &["uninstall", "-g", name]),
        "python" => {
            if which("pipx") {
                run("pipx", &["uninstall", name])
            } else {
                let bin = if which("pip3") { "pip3" } else { "pip" };
                run(bin, &["uninstall", "-y", name])
            }
        }
        "cargo" => run("cargo", &["uninstall", name]),
        _ => None,
    }
}
