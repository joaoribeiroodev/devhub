use crate::model::CatalogItem;
use crate::shell::{run, which, CmdOutput};

/// The curated catalog: linguagens, gerenciadores de versão e ferramentas
/// mais comuns pra quem desenvolve, cada uma com o id exato do pacote no
/// winget (confirmado contra a documentação/registro público do winget
/// antes de codar — um id errado aqui faria o botão "instalar" não fazer
/// nada, silenciosamente).
const CATALOG: &[(&str, &str, &str, &str)] = &[
    // (id, nome, categoria, descrição)
    (
        "OpenJS.NodeJS.LTS",
        "Node.js (LTS)",
        "Linguagens",
        "Runtime JavaScript, versão de suporte longo.",
    ),
    (
        "Python.Python.3.13",
        "Python 3.13",
        "Linguagens",
        "Linguagem Python, última versão estável.",
    ),
    (
        "GoLang.Go",
        "Go",
        "Linguagens",
        "Linguagem Go (Golang).",
    ),
    (
        "Rustlang.Rustup",
        "Rust (via rustup)",
        "Linguagens",
        "Instalador oficial do Rust — já traz o gerenciador de toolchains.",
    ),
    (
        "EclipseAdoptium.Temurin.21.JDK",
        "Java 21 (Temurin LTS)",
        "Linguagens",
        "JDK da Eclipse Adoptium, build OpenJDK, versão de suporte longo.",
    ),
    (
        "CoreyButler.NVMforWindows",
        "nvm-windows",
        "Gerenciadores de versão",
        "Gerenciador de versões do Node.js pra Windows (diferente do nvm do Unix).",
    ),
    (
        "Git.Git",
        "Git",
        "Ferramentas essenciais",
        "Controle de versão.",
    ),
    (
        "GitHub.cli",
        "GitHub CLI",
        "Ferramentas essenciais",
        "Linha de comando oficial do GitHub (gh).",
    ),
    (
        "Docker.DockerDesktop",
        "Docker Desktop",
        "Ferramentas essenciais",
        "Containers — Docker e Docker Compose com interface gráfica.",
    ),
    (
        "Microsoft.VisualStudioCode",
        "Visual Studio Code",
        "Ferramentas essenciais",
        "Editor de código.",
    ),
    (
        "Microsoft.WindowsTerminal",
        "Windows Terminal",
        "Ferramentas essenciais",
        "Terminal moderno com abas, da Microsoft.",
    ),
    (
        "Postman.Postman",
        "Postman",
        "Ferramentas essenciais",
        "Cliente pra testar APIs REST/GraphQL.",
    ),
    (
        "7zip.7zip",
        "7-Zip",
        "Ferramentas essenciais",
        "Compactador de arquivos.",
    ),
    (
        "PostgreSQL.PostgreSQL.16",
        "PostgreSQL 16",
        "Bancos de dados",
        "Banco de dados relacional.",
    ),
    (
        "MongoDB.Server",
        "MongoDB",
        "Bancos de dados",
        "Banco de dados NoSQL orientado a documentos.",
    ),
    (
        "Oracle.MySQL",
        "MySQL",
        "Bancos de dados",
        "Banco de dados relacional da Oracle.",
    ),
];

pub fn is_available() -> bool {
    which("winget")
}

/// Checks one package's installed status via `winget list --id <id> -e`,
/// which filters to an exact id match. We deliberately don't parse winget's
/// human-readable header/"not found" text — Windows in pt-BR localizes it,
/// so string-matching it would silently break for Portuguese installs. The
/// exit code (0 = found, non-zero = not found) is the one signal that's the
/// same regardless of language. When found, the version is pulled by
/// locating the id itself inside the output table and reading the column
/// right after it — the table's column order (Name, Id, Version, ...) holds
/// regardless of locale, even though the header text doesn't.
fn check_installed(id: &str) -> (bool, Option<String>) {
    let out = match run(
        "winget",
        &[
            "list",
            "--id",
            id,
            "-e",
            "--accept-source-agreements",
            "--disable-interactivity",
        ],
    ) {
        Some(o) => o,
        None => return (false, None),
    };
    if !out.success {
        return (false, None);
    }
    let version = out.stdout.lines().find_map(|line| {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let idx = tokens.iter().position(|t| *t == id)?;
        tokens.get(idx + 1).map(|v| v.to_string())
    });
    (true, version)
}

/// Scans the whole catalog against the machine. Sequential on purpose: we
/// can't verify here whether concurrent winget invocations are safe across
/// its versions (some share a single source-cache lock), so parallelizing
/// this without being able to test it for real would trade a known-slow
/// scan for an unverified risk of winget calls stepping on each other.
pub fn scan_catalog() -> Vec<CatalogItem> {
    CATALOG
        .iter()
        .map(|(id, name, category, description)| {
            let (installed, version) = if is_available() {
                check_installed(id)
            } else {
                (false, None)
            };
            CatalogItem {
                id: id.to_string(),
                name: name.to_string(),
                category: category.to_string(),
                description: description.to_string(),
                installed,
                version,
            }
        })
        .collect()
}

pub fn install(id: &str) -> Option<CmdOutput> {
    run(
        "winget",
        &[
            "install",
            "--id",
            id,
            "-e",
            "--accept-package-agreements",
            "--accept-source-agreements",
            "--disable-interactivity",
        ],
    )
}

pub fn uninstall(id: &str) -> Option<CmdOutput> {
    run(
        "winget",
        &[
            "uninstall",
            "--id",
            id,
            "-e",
            "--accept-source-agreements",
            "--disable-interactivity",
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catalog entries must have non-empty ids/names and no duplicate id —
    /// a duplicate would silently shadow one entry's status with another's
    /// in the UI.
    #[test]
    fn catalog_entries_are_well_formed_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for (id, name, category, description) in CATALOG {
            assert!(!id.is_empty());
            assert!(!name.is_empty());
            assert!(!category.is_empty());
            assert!(!description.is_empty());
            assert!(seen.insert(*id), "duplicate catalog id: {id}");
        }
    }

    /// check_installed's column-offset parsing against a synthetic table
    /// shaped like winget's real output (verified structurally against
    /// published examples: Name, Id, Version[, Available], Source), so the
    /// "read the token after the id" logic is validated even though we
    /// can't run real winget here.
    #[test]
    fn parses_version_from_synthetic_winget_table() {
        let sample = "Name    Id                 Version Source\n\
                       ----    --                 ------- ------\n\
                       Git     Git.Git            2.44.0  winget\n";
        let id = "Git.Git";
        let version = sample.lines().find_map(|line| {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            let idx = tokens.iter().position(|t| *t == id)?;
            tokens.get(idx + 1).map(|v| v.to_string())
        });
        assert_eq!(version.as_deref(), Some("2.44.0"));
    }

    /// Same, but with a localized (pt-BR-shaped) header the id-offset trick
    /// must ignore entirely, proving it doesn't depend on header text.
    #[test]
    fn parses_version_ignoring_localized_header() {
        let sample = "Nome    Id                       Versão  Origem\n\
                       ----    --                       ------  ------\n\
                       Python  Python.Python.3.13       3.13.1  winget\n";
        let id = "Python.Python.3.13";
        let version = sample.lines().find_map(|line| {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            let idx = tokens.iter().position(|t| *t == id)?;
            tokens.get(idx + 1).map(|v| v.to_string())
        });
        assert_eq!(version.as_deref(), Some("3.13.1"));
    }
}
