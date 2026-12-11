use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run, run_login_shell, which, CmdOutput};

/// On Unix, nvm is a shell function (not a binary), so every call needs to
/// source nvm.sh first inside a login shell. On Windows, the dominant nvm
/// (coreybutler/nvm-windows) ships a real nvm.exe with its own CLI and no
/// shell sourcing — so the two platforms are handled with separate logic
/// below rather than pretending they're the same tool.
const SOURCE: &str = r#"export NVM_DIR="$HOME/.nvm"; [ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh""#;

fn unix_nvm_sh_path() -> String {
    format!("{}/.nvm/nvm.sh", std::env::var("HOME").unwrap_or_default())
}

pub fn is_available() -> bool {
    if cfg!(windows) {
        which("nvm")
    } else {
        std::path::Path::new(&unix_nvm_sh_path()).exists()
    }
}

fn nvm_unix(args: &str) -> Option<CmdOutput> {
    run_login_shell(&format!("{SOURCE}; nvm {args}"))
}

fn nvm_windows(args: &[&str]) -> Option<CmdOutput> {
    run("nvm", args)
}

/// `nvm ls --no-colors` (Unix) prints lines such as:
///   ->     v20.11.0
///          v18.19.0
///   default -> v20.11.0 (-> v20.11.0)
/// We pull every "vX.Y.Z" we see and mark the one on the "->" line active.
pub fn scan() -> Vec<RuntimeInfo> {
    if !is_available() {
        return vec![];
    }
    let versions = if cfg!(windows) {
        scan_windows()
    } else {
        scan_unix()
    };
    if versions.is_empty() {
        return vec![];
    }
    vec![RuntimeInfo {
        language: "node".to_string(),
        manager: "nvm".to_string(),
        versions,
        unmanaged: false,
    }]
}

fn scan_unix() -> Vec<VersionEntry> {
    let out = match nvm_unix("ls --no-colors") {
        Some(o) => o,
        None => return vec![],
    };
    let mut versions = vec![];
    for line in out.stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("default") || trimmed.starts_with("iojs") || trimmed.is_empty() {
            continue;
        }
        if let Some(v) = extract_version(trimmed) {
            versions.push(VersionEntry {
                active: trimmed.starts_with("->"),
                version: v,
                scope: None,
            });
        }
    }
    versions
}

/// `nvm list` on nvm-windows prints lines like:
///     * 20.11.0 (Currently using 64-bit executable)
///       18.19.0
/// The version currently in use is marked with a leading "*".
fn scan_windows() -> Vec<VersionEntry> {
    let out = match nvm_windows(&["list"]) {
        Some(o) => o,
        None => return vec![],
    };
    let mut versions = vec![];
    for line in out.stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(v) = extract_version(trimmed) {
            versions.push(VersionEntry {
                active: trimmed.starts_with('*'),
                version: v,
                scope: None,
            });
        }
    }
    versions
}

/// Accepts both the Unix style ("v20.11.0") and the Windows style
/// ("20.11.0", no leading "v").
fn extract_version(line: &str) -> Option<String> {
    line.split_whitespace().find_map(|tok| {
        let stripped = tok.trim_start_matches('v').trim_start_matches('*').trim();
        let starts_digit = stripped.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false);
        (starts_digit && stripped.contains('.')).then(|| stripped.to_string())
    })
}

pub fn install(version: &str) -> Option<CmdOutput> {
    if cfg!(windows) {
        nvm_windows(&["install", version])
    } else {
        nvm_unix(&format!("install {version}"))
    }
}

/// Unix nvm persists the default via a shell alias ("nvm alias default").
/// nvm-windows has no alias concept — "nvm use" switches the active install
/// immediately and it stays that way until changed again, so that's its
/// equivalent of a global/default switch.
pub fn switch_global(version: &str) -> Option<CmdOutput> {
    if cfg!(windows) {
        nvm_windows(&["use", version])
    } else {
        nvm_unix(&format!("alias default {version}"))
    }
}

pub fn remove(version: &str) -> Option<CmdOutput> {
    if cfg!(windows) {
        nvm_windows(&["uninstall", version])
    } else {
        nvm_unix(&format!("uninstall {version}"))
    }
}

/// Neither nvm nor nvm-windows has a built-in "local" command; the
/// convention both and most editors/CI setups understand is a `.nvmrc` file
/// with the version in the project root. On Windows this still needs a
/// wrapper or plugin to be applied automatically by `nvm use` — nvm-windows
/// itself doesn't read it — so the output says that plainly.
pub fn switch_local(version: &str, project_dir: &str) -> Option<CmdOutput> {
    let path = std::path::Path::new(project_dir).join(".nvmrc");
    match std::fs::write(&path, format!("{version}\n")) {
        Ok(()) => {
            let note = if cfg!(windows) {
                " (o nvm-windows não lê esse arquivo sozinho — é só a convenção que editores e CI usam)"
            } else {
                ""
            };
            Some(CmdOutput {
                success: true,
                stdout: format!("Escrito {} com a versão {version}{note}.", path.display()),
                stderr: String::new(),
            })
        }
        Err(e) => Some(CmdOutput {
            success: false,
            stdout: String::new(),
            stderr: format!("Não foi possível escrever {}: {e}", path.display()),
        }),
    }
}
