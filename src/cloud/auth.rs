//! `croft login`, `croft logout`, and `croft status` stubs on native Windows.

use anyhow::{Result, bail};

pub fn login(
    _server: Option<String>,
    _machine_name: Option<String>,
    _passphrase: Option<String>,
    _auto_host: bool,
) -> Result<()> {
    bail!("croft login is not supported on native Windows; run croft in WSL2 for cloud hosting")
}

pub fn logout() -> Result<()> {
    bail!("croft logout is not supported on native Windows; run croft in WSL2 for cloud hosting")
}

pub fn status() -> Result<()> {
    bail!("croft status is not supported on native Windows; run croft in WSL2 for cloud hosting")
}
