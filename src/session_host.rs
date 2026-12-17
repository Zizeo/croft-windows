//! Multiplayer session host types, sidecars, and Windows stubs.
//! Persistent session hosting runs in WSL2 on native Windows.

use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::{Deserialize, Serialize};

mod identity;
mod protocol;
mod roster;
mod sidecars;

pub(crate) use identity::client_name;
#[cfg(test)]
pub use protocol::Control;
#[cfg(test)]
pub use protocol::Frame;
pub use protocol::Participant;
pub use protocol::encode_bytes_frame;
#[cfg(test)]
pub use roster::min_winsize;
pub use roster::session_version;
pub use roster::sole_detach_target;
pub use roster::stale_client_notice;
pub use roster::stale_client_notice_on_change;
pub use sidecars::AgentBadge;
pub use sidecars::InstanceMeta;
pub use sidecars::read_host_version;
pub use sidecars::read_presence;
pub use sidecars::write_instance_meta;

#[allow(dead_code)]
pub fn serve_with_options(
    _socket: &Path,
    _workspace: Option<&Path>,
    _inner: &[String],
    _ephemeral: bool,
) -> Result<i32> {
    anyhow::bail!(
        "session-host is not supported on native Windows; run croft in WSL2 for persistent sessions"
    )
}

#[allow(dead_code)]
pub fn attach_or_create(
    _socket: &Path,
    _workspace: Option<&Path>,
    _inner: &[String],
) -> Result<i32> {
    anyhow::bail!(
        "session-host is not supported on native Windows; run croft in WSL2 for persistent sessions"
    )
}

#[allow(dead_code)]
pub fn attach_or_create_ephemeral(
    _socket: &Path,
    _workspace: Option<&Path>,
    _inner: &[String],
) -> Result<i32> {
    anyhow::bail!(
        "session-host is not supported on native Windows; run croft in WSL2 for persistent sessions"
    )
}

#[allow(dead_code)]
pub fn attach_existing(_socket: &Path) -> Result<i32> {
    anyhow::bail!(
        "session-host is not supported on native Windows; run croft in WSL2 for persistent sessions"
    )
}

#[derive(Debug)]
pub struct InnerChannel {
    pub socket: PathBuf,
    pub presence: PathBuf,
    pub stale_marker: PathBuf,
    pub host_version: PathBuf,
}

#[allow(dead_code)]
impl InnerChannel {
    pub fn from_env() -> Option<Self> {
        None
    }

    pub fn connect(_socket: &Path, _token: &str) -> Option<Self> {
        None
    }

    pub fn drain_typing(&mut self) -> Vec<u64> {
        Vec::new()
    }

    pub fn is_dead(&self) -> bool {
        true
    }

    pub fn set_control(&mut self, _id: u64, _grant: bool) -> bool {
        false
    }

    pub fn kick(&mut self, _id: u64) -> bool {
        false
    }
}
