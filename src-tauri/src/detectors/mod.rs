pub mod asdf;
pub mod fallback;
pub mod goenv;
pub mod nvm;
pub mod pyenv;
pub mod rustup;
pub mod sdkman;
pub mod volta;

use crate::model::RuntimeInfo;

pub fn available_managers() -> Vec<String> {
    let mut managers = vec![];
    if asdf::is_available() {
        managers.push("asdf".to_string());
    }
    if nvm::is_available() {
        managers.push("nvm".to_string());
    }
    if pyenv::is_available() {
        managers.push("pyenv".to_string());
    }
    if rustup::is_available() {
        managers.push("rustup".to_string());
    }
    if volta::is_available() {
        managers.push("volta".to_string());
    }
    if goenv::is_available() {
        managers.push("goenv".to_string());
    }
    if sdkman::is_available() {
        managers.push("sdkman".to_string());
    }
    managers
}

/// Scans every known manager plus the unmanaged-system fallback, and returns
/// one RuntimeInfo per (language, manager) pair found.
pub fn scan_all() -> Vec<RuntimeInfo> {
    let mut runtimes = vec![];
    runtimes.extend(asdf::scan());
    runtimes.extend(nvm::scan());
    runtimes.extend(pyenv::scan());
    runtimes.extend(rustup::scan());
    runtimes.extend(volta::scan());
    runtimes.extend(goenv::scan());
    runtimes.extend(sdkman::scan());

    let claimed: Vec<String> = runtimes.iter().map(|r| r.language.clone()).collect();
    runtimes.extend(fallback::scan(&claimed));

    runtimes
}

#[cfg(test)]
mod tests {
    #[test]
    fn smoke_scan_all() {
        let runtimes = super::scan_all();
        println!("--- runtimes ---\n{:#?}", runtimes);
    }
}
