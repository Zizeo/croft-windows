#![cfg_attr(not(unix), allow(dead_code))]
//! Croft Cloud client (`croft login`, `croft logout`, `croft status`, `croft daemon`).
//!
//! Public, auditable client connector (cloud daemon hosting runs in WSL2 on native Windows).

pub mod auth;
pub mod config;
pub mod crypto;

pub mod daemon {
    use anyhow::Result;

    pub fn run() -> Result<()> {
        anyhow::bail!(
            "croft daemon is not supported on native Windows; run croft in WSL2 for cloud hosting"
        )
    }

    pub fn ensure_daemon_running() {}
}

use std::path::Path;

use anyhow::Result;

/// Fast startup check: always `None` on native Windows (auto-hosting runs in WSL2).
pub fn auto_host_persist_on_close() -> Option<bool> {
    None
}

/// Launch a plain `croft` invocation under `session_host` (unsupported on native Windows).
pub fn run_auto_hosted(
    _workspace: &Path,
    _open_file: Option<&Path>,
    _zen: bool,
    _restore_session: Option<&Path>,
    _persist_on_close: bool,
) -> Result<()> {
    anyhow::bail!("croft cloud auto-hosting is not supported on native Windows; run croft in WSL2")
}
