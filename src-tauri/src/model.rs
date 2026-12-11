use serde::{Deserialize, Serialize};

/// A single installed version of a language runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionEntry {
    pub version: String,
    pub active: bool,
    /// "global", "local" (project-level) or "shell" (session-only), when known.
    pub scope: Option<String>,
}

/// One language/runtime as seen through a particular manager (or "system" when unmanaged).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeInfo {
    /// e.g. "nodejs", "python", "rust", "go"
    pub language: String,
    /// e.g. "asdf", "nvm", "pyenv", "rustup", "volta", "system"
    pub manager: String,
    pub versions: Vec<VersionEntry>,
    /// true when this is a single system-installed binary with no version manager behind it
    pub unmanaged: bool,
}

/// One globally installed package/tool, outside any project's own dependency file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalPackage {
    pub name: String,
    pub version: Option<String>,
}

/// All global packages found for one ecosystem (npm, pip, cargo, ...).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalPackageGroup {
    pub ecosystem: String,
    /// human-readable note, e.g. "via pipx (isolado)" or "pip global (sem isolamento)"
    pub note: Option<String>,
    pub packages: Vec<GlobalPackage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentReport {
    pub runtimes: Vec<RuntimeInfo>,
    pub global_packages: Vec<GlobalPackageGroup>,
    /// managers that were detected as installed on this machine
    pub available_managers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub success: bool,
    pub output: String,
}

/// One entry of the curated install-anything catalog (backed by winget),
/// with its live installed status merged in.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogItem {
    /// winget package id, e.g. "OpenJS.NodeJS.LTS" — also used by the UI as
    /// the stable key for this entry.
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub installed: bool,
    pub version: Option<String>,
}
