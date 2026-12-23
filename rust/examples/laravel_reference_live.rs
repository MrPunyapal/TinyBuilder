//! Separate compile-pinned constrained pilot; ordinary builds cannot launch it.
#![cfg_attr(not(windows), allow(dead_code))]
#[cfg(windows)]
#[path = "smoke/development.rs"]
mod admission;
#[path = "reference_factual/contract.rs"]
mod contract;
#[allow(dead_code)]
#[path = "smoke/diagnostic.rs"]
mod diagnostic;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/driver.rs"]
mod driver;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/fixture.rs"]
mod fixture;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/identity.rs"]
mod identity;
#[cfg(windows)]
#[path = "reference_factual/live.rs"]
mod live;
#[allow(dead_code)]
#[path = "smoke/policy.rs"]
mod policy;
#[allow(dead_code)]
#[path = "laravel_reference_pilot.rs"]
mod preview;
#[allow(dead_code)]
#[path = "smoke/contract.rs"]
mod smoke;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/windows.rs"]
mod windows;
#[allow(dead_code)]
#[path = "smoke/wire.rs"]
mod wire;

use anyhow::Result;
use sha2::{Digest, Sha256};
fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn baseline() -> Result<Vec<preview::Row>> {
    preview::preview(&preview::corpus()?)
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        let rows = baseline()?;
        for (i, row) in rows.iter().enumerate() {
            contract::prepare(i, row)?;
        }
        println!(
            "model-free source preparation: {} verified rows",
            rows.len()
        );
        return Ok(());
    }
    #[cfg(windows)]
    if live::run(&args).is_ok() {
        return Ok(());
    }
    anyhow::bail!("reference factual pilot unavailable or stopped")
}
