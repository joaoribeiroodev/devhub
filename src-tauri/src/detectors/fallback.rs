use crate::model::{RuntimeInfo, VersionEntry};
use crate::shell::{run, which};

/// Languages we know how to at least detect a single system install of,
/// when no version manager is claiming them. (binary, version flag, display id)
const CANDIDATES: &[(&str, &str, &[&str])] = &[
    ("node", "node", &["--version"]),
    ("python", "python3", &["--version"]),
    ("go", "go", &["version"]),
    ("ruby", "ruby", &["--version"]),
    ("php", "php", &["--version"]),
    ("java", "java", &["--version"]),
];

/// Scans for a bare system install of each language not already claimed by
/// a real version manager, so the user still sees it (and knows it's
/// scattered outside any manager).
pub fn scan(claimed_languages: &[String]) -> Vec<RuntimeInfo> {
    let mut result = vec![];
    for (lang, bin, flag) in CANDIDATES {
        if claimed_languages.iter().any(|c| c == lang) {
            continue;
        }
        if !which(bin) {
            continue;
        }
        if let Some(out) = run(bin, flag) {
            let raw = if out.stdout.trim().is_empty() {
                out.stderr.trim()
            } else {
                out.stdout.trim()
            };
            let version = first_version_like_token(raw).unwrap_or_else(|| raw.to_string());
            result.push(RuntimeInfo {
                language: lang.to_string(),
                manager: "system".to_string(),
                versions: vec![VersionEntry {
                    version,
                    active: true,
                    scope: Some("global".to_string()),
                }],
                unmanaged: true,
            });
        }
    }
    result
}

/// Finds something that looks like a version number inside free-form
/// `--version` output, tolerating common prefixes such as "v" (node) or
/// "go" (go version go1.24.7 linux/amd64).
fn first_version_like_token(text: &str) -> Option<String> {
    text.split_whitespace().find_map(|tok| {
        let stripped: String = tok
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let looks_like_version = stripped.contains('.') && stripped.chars().next()?.is_ascii_digit();
        looks_like_version.then_some(stripped)
    })
}
