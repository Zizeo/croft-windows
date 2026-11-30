//! Finding and installing debug adapters: lldb-dap under each name LLVM ships it as, what
//! to say when it is missing, whether a file is a runnable binary, and Debug: Install Go
//! Debugger (delve).

use super::*;

/// Rank an executable basename as an lldb-dap candidate, or `None` if it is not
/// one. LLVM ships the adapter under several names: the bare `lldb-dap`, the
/// versioned `lldb-dap-18` that Debian/Ubuntu install (often with no
/// unversioned symlink), and the legacy `lldb-vscode[-NN]` name from older
/// releases. Higher rank wins: an unversioned binary (tracks the system
/// default) beats any versioned one, a newer LLVM release beats an older one,
/// and at equal version the modern `lldb-dap` name beats legacy `lldb-vscode`.
#[allow(dead_code)]
pub(in crate::app) fn lldb_dap_rank(name: &str) -> Option<i64> {
    crate::platform::env::lldb_dap_rank(name)
}

/// Resolve the `lldb-dap` adapter binary: the Xcode Command Line Tools copy
/// first (always present on a dev Mac), then the best-ranked match found by
/// scanning `PATH` for `lldb-dap`/`lldb-dap-NN`/`lldb-vscode[-NN]`, and on
/// Windows standard `Program Files\LLVM\bin\lldb-dap.exe` locations. `None` if
/// none is installed.
pub(in crate::app) fn lldb_dap_path() -> Option<String> {
    let xcode = "/Library/Developer/CommandLineTools/usr/bin/lldb-dap";
    if crate::proc::find::runnable(Path::new(xcode)) {
        return Some(xcode.to_string());
    }
    if let Some(path_var) = std::env::var_os("PATH") {
        let mut best: Option<(i64, String)> = None;
        for dir in std::env::split_paths(&path_var) {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                let Some(rank) = lldb_dap_rank(&name) else {
                    continue;
                };
                let full = entry.path();
                if crate::proc::find::runnable(&full)
                    && best.as_ref().is_none_or(|(r, _)| rank > *r)
                {
                    best = Some((rank, full.to_string_lossy().into_owned()));
                }
            }
        }
        if let Some((_, found)) = best {
            return Some(found);
        }
    }
    #[cfg(windows)]
    {
        let mut dirs = Vec::new();
        for var in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = std::env::var_os(var).filter(|v| !v.is_empty()) {
                dirs.push(std::path::PathBuf::from(base).join("LLVM").join("bin"));
            }
        }
        dirs.push(std::path::PathBuf::from(r"C:\Program Files\LLVM\bin"));
        if let Some(found) = crate::proc::find::first_in("lldb-dap", dirs) {
            return Some(found.to_string_lossy().into_owned());
        }
    }
    None
}

/// The error shown when no lldb-dap adapter is installed, with a host-correct
/// install hint: Xcode Command Line Tools on macOS, winget on Windows, or the
/// LLVM package elsewhere.
pub(in crate::app) fn lldb_dap_missing_message() -> String {
    let hint = if cfg!(target_os = "macos") {
        "install Xcode Command Line Tools"
    } else if cfg!(windows) {
        "install LLVM, e.g. winget install LLVM.LLVM"
    } else {
        "install LLVM, e.g. apt install lldb"
    };
    format!("lldb-dap not found ({hint})")
}

impl App {
    /// Debug: Install Go Debugger (delve) (#264). Runs `go install` in a
    /// terminal pane, where the user sees the command and its output: that
    /// visible run is the consent, as for a coverage tool. Without Go there
    /// is nothing to run it with, so it says that instead.
    pub(in crate::app) fn install_delve(&mut self) {
        let Some(go) = crate::proc::find::go() else {
            self.status = crate::dap::install::dlv_missing_message(false);
            return;
        };
        match crate::widgets::terminal::PtyTerminal::new(self.roots.primary()) {
            Ok(mut term) => {
                term.set_manual_name(Some(String::from("delve install")));
                #[cfg(windows)]
                let cmd = crate::dap::install::dlv_install_command_for(
                    crate::tasks::ShellFlavor::host_default(),
                    &go,
                );
                #[cfg(not(windows))]
                let cmd = crate::dap::install::dlv_install_command(&go);
                term.write_input(format!("{cmd}\r").as_bytes());
                self.insert_terminal(term);
                self.show_terminal = true;
                self.focus_pane(Pane::Terminal);
                self.status = String::from(
                    "Installing delve into ~/.croft/servers/go; start debugging again once it finishes",
                );
            }
            Err(e) => self.status = format!("Could not open a terminal: {e}"),
        }
    }
}
