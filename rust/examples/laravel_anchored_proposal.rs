//! Separately compile-pinned proposal-only pilot; ordinary builds cannot launch it.
#![allow(dead_code)]
#[cfg(windows)]
#[path = "smoke/development.rs"]
mod admission;
#[path = "anchored_proposal/contract.rs"]
mod contract;
#[path = "smoke/diagnostic.rs"]
mod diagnostic;
#[cfg(windows)]
#[path = "smoke/driver.rs"]
mod driver;
#[cfg(windows)]
#[path = "smoke/fixture.rs"]
mod fixture;
#[cfg(windows)]
#[path = "smoke/identity.rs"]
mod identity;
#[cfg(windows)]
#[path = "anchored_proposal/live.rs"]
mod live;
#[path = "smoke/policy.rs"]
mod policy;
#[path = "smoke/contract.rs"]
mod smoke;
#[cfg(windows)]
#[path = "smoke/windows.rs"]
mod windows;
#[path = "anchored_proposal/wire.rs"]
mod wire;
use anyhow::Result;
use sha2::{Digest, Sha256};
fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn baseline() -> Result<Vec<contract::Pin>> {
    contract::pins()
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        let rows = baseline()?;
        for i in 0..rows.len() {
            contract::prepare(i, &rows)?;
        }
        println!(
            "model-free proposal preparation: {} verified rows",
            rows.len()
        );
        return Ok(());
    }
    #[cfg(windows)]
    if live::run(&args).is_ok() {
        return Ok(());
    }
    anyhow::bail!("anchored proposal pilot unavailable or stopped")
}
