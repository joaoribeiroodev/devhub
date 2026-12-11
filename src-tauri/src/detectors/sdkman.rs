use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run_login_shell, CmdOutput};
use std::fs;
use std::path::PathBuf;

/// SDKMAN candidates we show. There are many more (ant, sbt, groovy, ...);
/// starting with the ones most people actually use day to day.
const CANDIDATES: &[&str] = &["java", "kotlin", "gradle", "maven", "scala"];

fn sdkman_root() -> PathBuf {
    std::env::var("SDKMAN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_default();
            PathBuf::from(home).join(".sdkman")
        })
}

pub fn is_available() -> bool {
    sdkman_root().join("bin").join("sdkman-init.sh").exists()
}

/// SDKMAN keeps its installed versions as plain directories on disk
/// ($SDKMAN_DIR/candidates/<candidate>/<version>/), with a `current` symlink
/// pointing at the active one. Reading that layout directly is far more
/// reliable than parsing `sdk list`'s human-formatted table, and doesn't
/// require sourcing SDKMAN's shell init just to look something up.
pub fn scan() -> Vec<RuntimeInfo> {
    if !is_available() {
        return vec![];
    }
    let candidates_dir = sdkman_root().join("candidates");
    let mut result = vec![];

    for candidate in CANDIDATES {
        let dir = candidates_dir.join(candidate);
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };

        let active = fs::read_link(dir.join("current"))
            .ok()
            .and_then(|target| target.file_name().map(|n| n.to_string_lossy().to_string()));

        let mut versions = vec![];
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "current" {
                continue;
            }
            if !entry.path().is_dir() {
                continue;
            }
            versions.push(VersionEntry {
                active: Some(&name) == active.as_ref(),
                version: name,
                scope: None,
            });
        }

        if !versions.is_empty() {
            versions.sort_by(|a, b| a.version.cmp(&b.version));
            result.push(RuntimeInfo {
                language: candidate.to_string(),
                manager: "sdkman".to_string(),
                versions,
                unmanaged: false,
            });
        }
    }

    result
}

/// SDKMAN's `sdk` command is a shell function sourced from sdkman-init.sh,
/// same situation as nvm, so mutating actions go through a login shell.
fn sdk(args: &str) -> Option<CmdOutput> {
    let root = sdkman_root();
    let init = root.join("bin").join("sdkman-init.sh");
    run_login_shell(&format!(
        r#"export SDKMAN_DIR="{}"; [ -s "{}" ] && \. "{}"; sdk {args}"#,
        root.display(),
        init.display(),
        init.display(),
    ))
}

pub fn install(candidate: &str, version: &str) -> Option<CmdOutput> {
    sdk(&format!("install {candidate} {version}"))
}

pub fn switch_global(candidate: &str, version: &str) -> Option<CmdOutput> {
    sdk(&format!("default {candidate} {version}"))
}

pub fn remove(candidate: &str, version: &str) -> Option<CmdOutput> {
    sdk(&format!("uninstall {candidate} {version}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Validates the scan against SDKMAN's real, documented on-disk layout
    /// (candidates/<name>/<version>/ + a `current` symlink), built here by
    /// hand rather than through SDKMAN's own installer (which the sandbox's
    /// auto-mode classifier blocks from running, piped or not).
    #[test]
    fn scan_reads_real_sdkman_layout() {
        let root = std::path::PathBuf::from("/tmp/sdkman-test-fixture");
        // Clean slate: a previous failed run could have left partial state.
        let _ = std::fs::remove_dir_all(&root);

        let java_dir = root.join("candidates/java");
        std::fs::create_dir_all(java_dir.join("21.0.1-tem")).unwrap();
        std::fs::create_dir_all(java_dir.join("17.0.9-tem")).unwrap();
        std::os::unix::fs::symlink(
            java_dir.join("21.0.1-tem"),
            java_dir.join("current"),
        )
        .unwrap();

        let gradle_dir = root.join("candidates/gradle");
        std::fs::create_dir_all(gradle_dir.join("8.5")).unwrap();
        std::os::unix::fs::symlink(gradle_dir.join("8.5"), gradle_dir.join("current")).unwrap();

        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("bin/sdkman-init.sh"), "# fixture\n").unwrap();

        unsafe { std::env::set_var("SDKMAN_DIR", &root) };
        assert!(is_available(), "fixture should look like an sdkman install");

        let runtimes = scan();
        let java = runtimes
            .iter()
            .find(|r| r.language == "java")
            .expect("java candidate should be found");
        assert_eq!(java.manager, "sdkman");
        assert_eq!(java.versions.len(), 2);
        let active: Vec<_> = java.versions.iter().filter(|v| v.active).collect();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].version, "21.0.1-tem");

        let gradle = runtimes
            .iter()
            .find(|r| r.language == "gradle")
            .expect("gradle candidate should be found");
        assert_eq!(gradle.versions.len(), 1);
        assert!(gradle.versions[0].active);
        assert_eq!(gradle.versions[0].version, "8.5");

        unsafe { std::env::remove_var("SDKMAN_DIR") };
        let _ = std::fs::remove_dir_all(&root);
    }
}
