use crate::model::{ActionResult, EnvironmentReport};
use crate::shell::CmdOutput;
use crate::{detectors, packages};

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
pub fn switch_version(manager: String, language: String, version: String) -> ActionResult {
    // v1 only supports switching the global/default version.
    let out = match manager.as_str() {
        "asdf" => detectors::asdf::switch_global(&language, &version),
        "pyenv" => detectors::pyenv::switch_global(&version),
        "rustup" => detectors::rustup::switch_global(&version),
        "volta" => detectors::volta::switch_global(&version),
        "nvm" => detectors::nvm::switch_global(&version),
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
pub fn remove_version(manager: String, language: String, version: String) -> ActionResult {
    let out = match manager.as_str() {
        "asdf" => detectors::asdf::remove(&language, &version),
        "pyenv" => detectors::pyenv::remove(&version),
        "rustup" => detectors::rustup::remove(&version),
        "volta" => detectors::volta::remove_all(),
        "nvm" => detectors::nvm::remove(&version),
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
