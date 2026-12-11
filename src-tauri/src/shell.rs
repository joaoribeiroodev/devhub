use std::process::Command;

/// Result of running a command: combined view used both for parsing and for
/// showing raw output to the user when an action is executed.
pub struct CmdOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

impl CmdOutput {
    pub fn combined(&self) -> String {
        if self.stderr.trim().is_empty() {
            self.stdout.clone()
        } else if self.stdout.trim().is_empty() {
            self.stderr.clone()
        } else {
            format!("{}\n{}", self.stdout, self.stderr)
        }
    }
}

/// Runs a binary directly (no shell), capturing stdout/stderr. Returns None if
/// the binary itself could not be spawned (e.g. not installed).
pub fn run(bin: &str, args: &[&str]) -> Option<CmdOutput> {
    let out = Command::new(bin).args(args).output().ok()?;
    Some(CmdOutput {
        success: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    })
}

/// Runs a command through a login shell (`bash -lc`). Needed for things like
/// `nvm`, which are shell functions sourced from rc files rather than real
/// binaries on PATH.
pub fn run_login_shell(command: &str) -> Option<CmdOutput> {
    let out = Command::new("bash").arg("-lc").arg(command).output().ok()?;
    Some(CmdOutput {
        success: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    })
}

/// Cheap check for whether a binary exists on PATH, without actually running it.
pub fn which(bin: &str) -> bool {
    run("which", &[bin]).map(|o| o.success).unwrap_or(false)
}
