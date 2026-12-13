//! `mothercore fetch` and `mothercore unzip` (`mothercore_net`): kept for scripts and older launchers; the
//! launcher (`Mothercore Launcher.exe`) uses `mothercore_net` itself.

use std::path::Path;

use anyhow::{Context, Result};

/// `mothercore fetch`.
pub fn run(url: &str, out: Option<&Path>, location: bool, size: bool) -> Result<()> {
    if location {
        println!("{}", mothercore_net::location(url)?);
        return Ok(());
    }
    if size {
        println!("{}", mothercore_net::size(url)?);
        return Ok(());
    }
    mothercore_net::download(url, out.context("a file to write the download to")?, |_, _| {})
}

/// `mothercore unzip`.
pub fn unzip(archive: &Path, dir: &Path, members: &[String]) -> Result<()> {
    mothercore_net::unzip(archive, dir, members)
}
