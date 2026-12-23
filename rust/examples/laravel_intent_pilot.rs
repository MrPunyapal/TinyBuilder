//! One frozen tool-first Laravel intent pilot. Ordinary builds cannot launch.
#![allow(dead_code)]
#[cfg(windows)]
#[path = "smoke/development.rs"]
mod admission;
#[path = "intent_pilot/contract.rs"]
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
#[path = "intent_pilot/live.rs"]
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
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        let i = contract::prepare()?;
        println!("model-free intent request: {} pinned tokens", i.ids.len());
        return Ok(());
    }
    #[cfg(windows)]
    if live::run(&args).is_ok() {
        return Ok(());
    }
    anyhow::bail!("intent pilot unavailable or stopped")
}
