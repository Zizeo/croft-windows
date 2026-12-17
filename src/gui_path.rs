//! Repair the `PATH` a GUI launch inherits.
//!
//! A terminal launch hands croft the PATH the user's shell built: homebrew,
//! nix, cargo, uv, everything. A GUI launch does not. macOS launchd starts
//! Croft.app (Dock click, Spotlight, an opened document) with the bare
//! `/usr/bin:/bin:/usr/sbin:/sbin`, and Ghostty's `--initial-command` runs
//! croft under `bash --noprofile --norc`, so no rc file ever puts the missing
//! directories back. Every tool croft shells out to then becomes invisible:
//! `pdftoppm` disappears and PDF previews freeze on page 1, `pdfinfo`
//! disappears and the page count with it, and the same goes for git, ripgrep,
//! language servers and the pair-programming CLIs.
//!
//! The fix is to ask the user's login shell what the PATH actually is. This is
//! what VS Code and Zed both do for the same reason. But an interactive login
//! shell takes as long as the user's rc files do, often a second or more, and
//! croft starts in milliseconds with no exceptions (#1973), so startup never
//! waits for it. The answer is remembered in croft's cache directory instead:
//! a launch puts the remembered PATH back at once, before croft spawns
//! anything, and once the editor is up asks the shell again in the background
//! so the next launch sees whatever the rc files have added since. `croft install-launcher` and
//! `croft setup-ghostty`, which a user runs before their first GUI launch,
//! remember it up front. Only a launch that arrives with launchd's exact PATH
//! does any of this, so a terminal launch costs nothing.

#[cfg(unix)]
use std::ffi::OsStr;
#[cfg(unix)]
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::time::Duration;

/// Exactly what launchd hands a GUI process. Any other PATH came from a
/// shell that already ran the user's configuration, so we leave it alone.
#[cfg(unix)]
const LAUNCHD_DIRS: [&str; 4] = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"];

/// How long the login shell gets to answer. A shell that hangs on its own rc
/// file must not leave a probe (and the process it runs in) hanging.
#[cfg(unix)]
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// Markers around the value so an interactive rc file's own chatter (banners,
/// version notices, `fastfetch`) can never be mistaken for the PATH.
#[cfg(unix)]
const BEGIN: &str = "__CROFT_PATH_BEGIN__";
#[cfg(unix)]
const END: &str = "__CROFT_PATH_END__";

/// Whether this PATH is a GUI launch's stripped inheritance rather than a
/// shell's. Empty or unset counts: it is no more usable than launchd's.
///
/// Directories inside an application bundle do not count either way. The app
/// that launched us puts its own there (Ghostty appends
/// `/Applications/Ghostty.app/Contents/MacOS`, iTerm2 its `utilities`), which
/// no user's shell would ever do, so their presence is not evidence that a
/// shell ran.
#[cfg(unix)]
fn is_stripped(path: Option<&str>) -> bool {
    let Some(path) = path.map(str::trim).filter(|p| !p.is_empty()) else {
        return true;
    };
    path.split(':')
        .filter(|e| !e.is_empty())
        .filter(|e| !e.contains(".app/"))
        .all(|e| LAUNCHD_DIRS.contains(&e.trim_end_matches('/')))
}

/// The login shell's PATH ahead of what we already have, with duplicates
/// dropped. Keeping the inherited entries means the system directories
/// survive even if the user's shell drops them.
#[cfg(unix)]
fn merge(current: Option<&str>, probed: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for entry in probed
        .split(':')
        .chain(current.unwrap_or_default().split(':'))
        .filter(|e| !e.is_empty())
    {
        if !out.contains(&entry) {
            out.push(entry);
        }
    }
    out.join(":")
}

/// Ask `shell`, started under the `inherited` PATH, for its PATH. `-l -i` so both the login files (`.zprofile`,
/// `.bash_profile`) and the interactive ones (`.zshrc`) get a say, since
/// either may be where the user builds their PATH (csh/tcsh accept `-l` only
/// as the sole argument, so that family runs `-i` alone). The value is
/// printed by an inner `/bin/sh` reading the *environment*: fish expands its
/// own quoted `$PATH` list space-joined, while the exported variable is
/// colon-joined in every shell. stdin is closed so a shell that prompts gets
/// EOF instead of blocking, and the whole thing is bounded by `timeout`,
/// [`PROBE_TIMEOUT`] in croft itself. `inherited` is what a GUI launch hands
/// the shell, never a PATH already repaired from memory (see
/// [`probe_and_remember`]).
#[cfg(unix)]
fn probe(shell: &str, inherited: Option<&str>, timeout: Duration) -> Option<String> {
    let mut cmd = probe_cmd(shell);
    match inherited {
        Some(path) => cmd.env("PATH", path),
        None => cmd.env_remove("PATH"),
    };
    run_probe(cmd, timeout)
}

/// The probe invocation for `shell`, before it is spawned. Split from
/// [`probe`] so a test can inject an environment (`HOME`) around it.
#[cfg(unix)]
fn probe_cmd(shell: &str) -> Command {
    let mut cmd = Command::new(shell);
    let name = std::path::Path::new(shell)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if name.ends_with("csh") {
        // csh/tcsh accept `-l` only as the sole argument, so the login-shell
        // marking goes the other way: a leading dash in argv[0], the same
        // convention login(1) uses. Without it tcsh reads `.cshrc` but never
        // `~/.login` - the conventional place a csh user builds `path` - and
        // the probe recovers nothing for the csh family.
        std::os::unix::process::CommandExt::arg0(&mut cmd, format!("-{name}"));
        cmd.arg("-i");
    } else {
        cmd.args(["-l", "-i"]);
    }
    cmd.arg("-c")
        .arg(format!(r#"/bin/sh -c 'printf "{BEGIN}%s{END}" "$PATH"'"#));
    cmd
}

/// Run a prepared probe command and return the PATH it printed, giving up
/// after `timeout`.
#[cfg(unix)]
fn run_probe(mut cmd: Command, timeout: Duration) -> Option<String> {
    // Its own session, so the probe has no controlling terminal. `-l -i`
    // makes the shell interactive, and an interactive zsh takes the
    // terminal's foreground process group for job control; left in croft's
    // session it steals the TTY, and once it exits croft is a background
    // process on its own terminal — enabling raw mode then fails with EIO
    // and a Dock launch dies on arrival.
    unsafe {
        std::os::unix::process::CommandExt::pre_exec(&mut cmd, || {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    // Read until the END marker, not EOF: a backgrounded grandchild from an
    // rc file (`(brew update &)`, an agent start) inherits the pipe's write
    // end and holds EOF back long after the shell answered and exited.
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            match std::io::Read::read(&mut stdout, &mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if String::from_utf8_lossy(&buf).contains(END) {
                        break;
                    }
                }
            }
        }
        let _ = tx.send(buf);
    });
    let out = rx.recv_timeout(timeout).ok();
    // Either it answered, or it is wedged and must not outlive the probe
    // holding a pipe open. The reap runs off-thread: a shell stuck in
    // uninterruptible sleep (rc file stat'ing a dead network mount) cannot
    // be killed, and a synchronous wait() on it would wedge startup after
    // all.
    let _ = child.kill();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    extract(&String::from_utf8_lossy(&out?))
}

/// Pull the PATH out from between the markers.
#[cfg(unix)]
fn extract(out: &str) -> Option<String> {
    let (_, rest) = out.split_once(BEGIN)?;
    let (path, _) = rest.split_once(END)?;
    let path = path.trim();
    (!path.is_empty()).then(|| path.to_string())
}

/// The PATH to run under, or `None` to keep what we inherited. `known` is the
/// login shell's PATH as last remembered; it is only asked for when the
/// inherited PATH needs repairing.
#[cfg(unix)]
fn repaired(current: Option<&str>, known: impl FnOnce() -> Option<String>) -> Option<String> {
    if !is_stripped(current) {
        return None;
    }
    let known = known()?;
    let merged = merge(current, &known);
    (merged != current.unwrap_or_default()).then_some(merged)
}

/// Where the login shell's PATH is remembered between launches. A cache: it
/// is rebuilt by the next probe if it goes.
#[cfg(unix)]
fn memory_path() -> PathBuf {
    crate::paths::croft_cache_dir().join("login-path")
}

/// The PATH remembered in `file` for `shell`. A PATH another shell reported
/// does not count: switching shells must not run croft under the old one's.
#[cfg(unix)]
fn recall(file: &Path, shell: &str) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    let (who, path) = text.split_once('\n')?;
    let path = path.trim();
    (who == shell && !path.is_empty()).then(|| path.to_string())
}

/// Remember `path` as `shell`'s PATH in `file`. Written beside and renamed
/// over, so a launch reading it never sees half of one.
#[cfg(unix)]
fn remember(file: &Path, shell: &str, path: &str) -> std::io::Result<()> {
    if recall(file, shell).as_deref() == Some(path) {
        return Ok(());
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = file.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, format!("{shell}\n{path}\n"))?;
    std::fs::rename(&tmp, file).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// Ask `shell` for its PATH, starting it under `inherited` as a GUI launch
/// would, and remember the answer in `file` for the next launch. Nothing is
/// remembered when the shell does not answer. The shell must not inherit a
/// PATH already repaired from memory: whatever it remembered would come back
/// in its answer, and a directory taken out of an rc file would never leave.
/// The shell gets `timeout` to answer, as for [`probe`].
#[cfg(unix)]
fn probe_and_remember(shell: &str, inherited: Option<&str>, file: &Path, timeout: Duration) {
    if let Some(path) = probe(shell, inherited, timeout) {
        let _ = remember(file, shell, &path);
    }
}

/// Ask the user's login shell for its PATH now and remember it, so the first
/// GUI launch already has it. For the setup commands a user runs from a
/// terminal before that launch; they may wait for the shell, startup never
/// does. The shell starts under launchd's PATH, not this terminal's, so it
/// answers exactly what it would for a GUI launch.
#[cfg(unix)]
pub fn remember_login_path() {
    let launchd = LAUNCHD_DIRS.join(":");
    probe_and_remember(
        &login_shell(),
        Some(&launchd),
        &memory_path(),
        PROBE_TIMEOUT,
    );
}

#[cfg(not(unix))]
pub fn remember_login_path() {}

/// The user's login shell. launchd sets `SHELL` from the user record for GUI
/// sessions; zsh is the macOS default when it does not.
#[cfg(unix)]
fn login_shell() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| String::from("/bin/zsh"))
}

/// The PATH a GUI launch inherited, kept by [`repair`] for
/// [`refresh_in_background`]. Never set on a terminal launch.
#[cfg(unix)]
static INHERITED: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

/// Put the user's real PATH back when croft was started by the GUI, without
/// waiting for their shell. Call once at startup, before anything spawns a
/// child or a thread.
#[cfg(unix)]
pub fn repair() {
    let current = std::env::var("PATH").ok();
    if !is_stripped(current.as_deref()) {
        return;
    }
    let shell = login_shell();
    let file = memory_path();
    if let Some(fixed) = repaired(current.as_deref(), || recall(&file, &shell)) {
        // SAFETY: `set_var` is only unsafe because another thread may be
        // reading the environment concurrently. This runs at the top of
        // `Cli::run`, before croft starts the tokio runtime, any watcher, or
        // any child process.
        unsafe { std::env::set_var("PATH", OsStr::new(&fixed)) };
    }
    let _ = INHERITED.set(current);
}

#[cfg(not(unix))]
pub fn repair() {}

/// Ask the login shell again, off the startup path, and remember its answer
/// for the next GUI launch. A no-op unless [`repair`] saw a GUI launch, and
/// it asks once per process however often it is called. The editor calls it
/// once it is up, and nothing else does: a short-lived command (`croft
/// open-link` from the URL handler) would exit with the probe's login shell
/// still running, and one wedged in its rc files would be left behind, while
/// an editor session normally runs past the probe's timeout, which kills such
/// a shell.
#[cfg(unix)]
pub fn refresh_in_background() {
    static ASKED: std::sync::Once = std::sync::Once::new();
    let Some(inherited) = INHERITED.get() else {
        return;
    };
    ASKED.call_once(|| {
        spawn_refresh(
            login_shell(),
            inherited.clone(),
            memory_path(),
            PROBE_TIMEOUT,
        );
    });
}

#[cfg(not(unix))]
pub fn refresh_in_background() {}

/// Ask `shell` again on a thread of its own, under the `inherited` PATH, and
/// remember its answer in `file`, for the next launch; `timeout` as for
/// [`probe`].
#[cfg(unix)]
fn spawn_refresh(
    shell: String,
    inherited: Option<String>,
    file: PathBuf,
    timeout: Duration,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || probe_and_remember(&shell, inherited.as_deref(), &file, timeout))
}
