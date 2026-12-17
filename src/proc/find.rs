//! Finding a program croft starts (#2062, card 12 step 10): one rule for
//! what counts as one, and the scans every lookup makes with it.
//!
//! A program is what starting it would accept: a regular file with an
//! execute bit, links followed. A folder, or a file croft cannot run, is
//! passed over, as a shell passes it over for the next folder on `PATH`
//! (#2808). Taken as the program, it failed to start with "permission
//! denied" where the same tool ran in a terminal.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Whether `path` is a program that can be started: a regular file with an
/// execute bit, links followed. On Windows, delegates to
/// [`crate::platform::env::is_executable_file`].
pub(crate) fn runnable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        let Ok(meta) = std::fs::metadata(path) else {
            return false;
        };
        if !meta.is_file() {
            return false;
        }
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        crate::platform::env::is_executable_file(path)
    }
}

/// `name` in the first of `dirs` where it is [`runnable`].
pub(crate) fn first_in<P: AsRef<Path>>(
    name: &str,
    dirs: impl IntoIterator<Item = P>,
) -> Option<PathBuf> {
    #[cfg(unix)]
    {
        dirs.into_iter()
            .map(|dir| dir.as_ref().join(name))
            .find(|candidate| runnable(candidate))
    }
    #[cfg(not(unix))]
    {
        dirs.into_iter()
            .find_map(|dir| crate::platform::env::executable_in_dir(dir.as_ref(), name))
    }
}

/// `name` on the `PATH` value `path_var`: the first one that can run.
pub(crate) fn on_path_in(name: &str, path_var: Option<&OsStr>) -> Option<PathBuf> {
    first_in(name, std::env::split_paths(path_var?))
}

/// `name` on croft's own `PATH`.
pub(crate) fn on_path(name: &str) -> Option<PathBuf> {
    on_path_in(name, std::env::var_os("PATH").as_deref())
}

/// Where Go's installers put `go` when croft's `PATH` lacks it (#2807): the
/// official installer's folder, then Homebrew's and the usual local prefix.
/// A launcher's `PATH` often has none of them.
#[cfg(not(windows))]
const GO_HOMES: [&str; 3] = ["/usr/local/go/bin", "/opt/homebrew/bin", "/usr/local/bin"];
#[cfg(windows)]
const GO_HOMES: [&str; 1] = [r"C:\Program Files\Go\bin"];

/// The `go` every feature uses (#2807): the Testing view's `go test`, the
/// Go language server's install and the Go debugger's all ask here, so a Go
/// that runs tests also installs gopls and delve.
pub(crate) fn go() -> Option<PathBuf> {
    go_in(
        std::env::var_os("PATH").as_deref(),
        &GO_HOMES.map(PathBuf::from),
    )
}

/// [`go`] on the `PATH` value `path_var`, then in `homes`.
pub(crate) fn go_in(path_var: Option<&OsStr>, homes: &[PathBuf]) -> Option<PathBuf> {
    let on_path = path_var.map(std::env::split_paths).into_iter().flatten();
    first_in("go", on_path.chain(homes.iter().cloned()))
}

/// The folder of the `go` [`go`] finds, when croft's own `PATH` does not
/// reach it: a program croft starts that runs `go` itself, gopls loading
/// packages or delve building the program, gets it on its `PATH` (#2807).
pub(crate) fn go_dir_off_path() -> Option<PathBuf> {
    go_dir_off_path_in(
        std::env::var_os("PATH").as_deref(),
        &GO_HOMES.map(PathBuf::from),
    )
}

/// [`go_dir_off_path`] on the `PATH` value `path_var`, with `homes`.
pub(crate) fn go_dir_off_path_in(path_var: Option<&OsStr>, homes: &[PathBuf]) -> Option<PathBuf> {
    if on_path_in("go", path_var).is_some() {
        return None;
    }
    go_in(path_var, homes)?.parent().map(Path::to_path_buf)
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    #[test]
    fn windows_first_in_resolves_exe_and_cmd_and_skips_extensionless() {
        let tmp = tempfile::tempdir().unwrap();
        let first = tmp.path().join("a");
        let second = tmp.path().join("b");
        std::fs::create_dir_all(&first).unwrap();
        std::fs::create_dir_all(&second).unwrap();
        // Plain extensionless POSIX shim in `first` must be skipped on Windows.
        std::fs::write(first.join("node"), "#!/bin/sh\n").unwrap();
        std::fs::write(second.join("node.exe"), b"").unwrap();
        std::fs::write(second.join("npm.cmd"), b"@echo off\r\n").unwrap();

        assert_eq!(
            first_in("node", [&first, &second]),
            Some(second.join("node.exe"))
        );
        assert_eq!(
            first_in("npm", [&first, &second]),
            Some(second.join("npm.cmd"))
        );
        assert!(!runnable(&first.join("node")));
        assert!(runnable(&second.join("node.exe")));
        let path_var = std::env::join_paths([&first, &second]).unwrap();
        assert_eq!(
            on_path_in("node", Some(&path_var)),
            Some(second.join("node.exe"))
        );
    }
}
