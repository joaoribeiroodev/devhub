use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// Win32's CREATE_NO_WINDOW process creation flag. Without it, every child
/// process Command::new spawns on Windows pops up its own console window —
/// which is exactly what was happening here: every scan or action ran
/// several of these commands, so the user saw a flurry of terminal windows
/// flashing open and closing. This flag is documented by Microsoft
/// (CreateProcess dwCreationFlags) and is the standard fix for background
/// child processes from a GUI app.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Builds a Command the same way everywhere in this module, so the
/// no-visible-window behavior can't be forgotten on a new call site.
#[allow(unused_mut)] // `mut` is only needed by the cfg(windows) line below
fn new_command(bin: &str) -> Command {
    let mut cmd = Command::new(bin);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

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
    let out = new_command(bin).args(args).output().ok()?;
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
    let out = new_command("bash").arg("-lc").arg(command).output().ok()?;
    Some(CmdOutput {
        success: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    })
}

/// Same as `run`, but executed with the given directory as cwd — needed for
/// per-project ("local") version pins, where the manager writes a marker
/// file (`.tool-versions`, `.python-version`, ...) into whatever directory
/// the command is run from.
pub fn run_in(bin: &str, args: &[&str], cwd: &str) -> Option<CmdOutput> {
    let out = new_command(bin).args(args).current_dir(cwd).output().ok()?;
    Some(CmdOutput {
        success: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    })
}

/// Same as `run_login_shell`, but executed with the given directory as cwd.
/// Not called yet (no shell-function-based manager needs per-project scope
/// in this version — SDKMAN's local pin via `.sdkmanrc` is a candidate for
/// a future version), kept here since `run_in` already pairs with it.
#[allow(dead_code)]
pub fn run_login_shell_in(command: &str, cwd: &str) -> Option<CmdOutput> {
    let out = new_command("bash")
        .arg("-lc")
        .arg(command)
        .current_dir(cwd)
        .output()
        .ok()?;
    Some(CmdOutput {
        success: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    })
}

/// Cheap check for whether a binary exists on PATH, without actually running it.
/// Unix has `which`; Windows doesn't ship it by default, but it has an
/// equivalent built-in: `where` (a real executable at System32\where.exe,
/// not just a shell builtin, so `Command::new` can spawn it directly).
pub fn which(bin: &str) -> bool {
    let finder = if cfg!(windows) { "where" } else { "which" };
    run(finder, &[bin]).map(|o| o.success).unwrap_or(false)
}
