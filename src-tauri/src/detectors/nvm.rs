use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run_login_shell, CmdOutput};

/// nvm is a shell function (not a binary), so every call needs to source
/// nvm.sh first inside a login shell.
const SOURCE: &str = r#"export NVM_DIR="$HOME/.nvm"; [ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh""#;

pub fn is_available() -> bool {
    std::path::Path::new(&format!(
        "{}/.nvm/nvm.sh",
        std::env::var("HOME").unwrap_or_default()
    ))
    .exists()
}

fn nvm(args: &str) -> Option<CmdOutput> {
    run_login_shell(&format!("{SOURCE}; nvm {args}"))
}

/// `nvm ls --no-colors` prints lines such as:
///   ->     v20.11.0
///          v18.19.0
///   default -> v20.11.0 (-> v20.11.0)
/// We pull every "vX.Y.Z" we see and mark the one on the "->" line active.
pub fn scan() -> Vec<RuntimeInfo> {
    if !is_available() {
        return vec![];
    }
    let out = match nvm("ls --no-colors") {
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

fn extract_version(line: &str) -> Option<String> {
    line.split_whitespace()
        .find(|tok| tok.starts_with('v') && tok.chars().nth(1).map(|c| c.is_ascii_digit()).unwrap_or(false))
        .map(|v| v.trim_start_matches('v').to_string())
}

pub fn install(version: &str) -> Option<CmdOutput> {
    nvm(&format!("install {version}"))
}

pub fn switch_global(version: &str) -> Option<CmdOutput> {
    nvm(&format!("alias default {version}"))
}

pub fn remove(version: &str) -> Option<CmdOutput> {
    nvm(&format!("uninstall {version}"))
}

/// nvm has no built-in "local" command; the convention it and most editors/
/// CI setups understand is a `.nvmrc` file with the version in the project
/// root, which `nvm use` (or an nvm shell hook) then picks up automatically.
pub fn switch_local(version: &str, project_dir: &str) -> Option<CmdOutput> {
    let path = std::path::Path::new(project_dir).join(".nvmrc");
    match std::fs::write(&path, format!("{version}\n")) {
        Ok(()) => Some(CmdOutput {
            success: true,
            stdout: format!("Escrito {} com a versão {version}.", path.display()),
            stderr: String::new(),
        }),
        Err(e) => Some(CmdOutput {
            success: false,
            stdout: String::new(),
            stderr: format!("Não foi possível escrever {}: {e}", path.display()),
        }),
    }
}
