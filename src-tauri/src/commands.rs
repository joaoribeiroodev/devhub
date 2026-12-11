use crate::model::{ActionResult, CatalogItem, EnvironmentReport};
use crate::shell::CmdOutput;
use crate::{detectors, packages, winget};

fn to_result(out: Option<CmdOutput>) -> ActionResult {
    match out {
        Some(o) => ActionResult {
            success: o.success,
            output: o.combined(),
        },
        None => ActionResult {
            success: false,
            output: "Não foi possível executar o comando (ferramenta não encontrada no PATH)."
                .to_string(),
        },
    }
}

#[tauri::command]
pub fn scan_environment() -> EnvironmentReport {
    EnvironmentReport {
        runtimes: detectors::scan_all(),
        global_packages: packages::scan_all(),
        available_managers: detectors::available_managers(),
    }
}

#[tauri::command]
pub fn install_version(manager: String, language: String, version: String) -> ActionResult {
    let out = match manager.as_str() {
        "asdf" => detectors::asdf::install(&language, &version),
        "pyenv" => detectors::pyenv::install(&version),
        "rustup" => detectors::rustup::install(&version),
        "volta" => detectors::volta::install(&version),
        "nvm" => detectors::nvm::install(&version),
        "goenv" => detectors::goenv::install(&version),
        "sdkman" => detectors::sdkman::install(&language, &version),
        other => {
            return ActionResult {
                success: false,
                output: format!("Gerenciador desconhecido: {other}"),
            }
        }
    };
    to_result(out)
}

#[tauri::command]
pub fn switch_version(
    manager: String,
    language: String,
    version: String,
    project_dir: Option<String>,
) -> ActionResult {
    let out = match (manager.as_str(), project_dir.as_deref()) {
        // Global/default switch (no project folder given).
        ("asdf", None) => detectors::asdf::switch_global(&language, &version),
        ("pyenv", None) => detectors::pyenv::switch_global(&version),
        ("rustup", None) => detectors::rustup::switch_global(&version),
        ("volta", None) => detectors::volta::switch_global(&version),
        ("nvm", None) => detectors::nvm::switch_global(&version),
        ("goenv", None) => detectors::goenv::switch_global(&version),
        ("sdkman", None) => detectors::sdkman::switch_global(&language, &version),

        // Per-project ("local") switch, scoped to project_dir.
        ("asdf", Some(dir)) => detectors::asdf::switch_local(&language, &version, dir),
        ("pyenv", Some(dir)) => detectors::pyenv::switch_local(&version, dir),
        ("rustup", Some(dir)) => detectors::rustup::switch_local(&version, dir),
        ("volta", Some(dir)) => detectors::volta::switch_local(&version, dir),
        ("nvm", Some(dir)) => detectors::nvm::switch_local(&version, dir),
        ("goenv", Some(dir)) => detectors::goenv::switch_local(&version, dir),
        ("sdkman", Some(_)) => {
            return ActionResult {
                success: false,
                output: "sdkman ainda não suporta versão por projeto aqui (use a versão global por enquanto).".to_string(),
            }
        }

        (other, _) => {
            return ActionResult {
                success: false,
                output: format!("Gerenciador desconhecido: {other}"),
            }
        }
    };
    to_result(out)
}

#[tauri::command]
pub fn remove_version(manager: String, language: String, version: String) -> ActionResult {
    let out = match manager.as_str() {
        "asdf" => detectors::asdf::remove(&language, &version),
        "pyenv" => detectors::pyenv::remove(&version),
        "rustup" => detectors::rustup::remove(&version),
        "volta" => detectors::volta::remove_all(),
        "nvm" => detectors::nvm::remove(&version),
        "goenv" => detectors::goenv::remove(&version),
        "sdkman" => detectors::sdkman::remove(&language, &version),
        other => {
            return ActionResult {
                success: false,
                output: format!("Gerenciador desconhecido: {other}"),
            }
        }
    };
    to_result(out)
}

#[tauri::command]
pub fn remove_global_package(ecosystem: String, name: String) -> ActionResult {
    to_result(packages::remove_package(&ecosystem, &name))
}

#[tauri::command]
pub fn catalog_available() -> bool {
    winget::is_available()
}

/// Scans the full install-anything catalog. Sequential winget calls under
/// the hood (see winget.rs), so this can take a while — the frontend shows
/// a loading state and this is only triggered on demand, not on every
/// regular environment scan.
#[tauri::command]
pub fn scan_catalog() -> Vec<CatalogItem> {
    winget::scan_catalog()
}

#[tauri::command]
pub fn install_catalog_item(id: String) -> ActionResult {
    to_result(winget::install(&id))
}

#[tauri::command]
pub fn remove_catalog_item(id: String) -> ActionResult {
    to_result(winget::uninstall(&id))
}
