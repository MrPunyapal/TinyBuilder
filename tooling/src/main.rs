mod archive;
mod evidence;
mod package;
mod runtime;
use std::path::Path;

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn main() -> anyhow::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [cmd] if cmd == "historical" => evidence::verify(None)?,
        [cmd, report, wire] if cmd == "compare" => {
            evidence::verify(Some((Path::new(report), Path::new(wire))))?
        }
        [cmd] if cmd == "manifest" => {
            std::io::Write::write_all(&mut std::io::stdout().lock(), &evidence::manifest()?)?
        }
        [cmd, target] if cmd == "source" => {
            let pin = runtime::PINS
                .iter()
                .find(|p| p.target == target)
                .ok_or_else(|| anyhow::anyhow!("Unknown target"))?;
            println!(
                "https://github.com/ggml-org/llama.cpp/releases/download/{}/{}",
                runtime::REV,
                pin.file
            );
        }
        [cmd, target, archive, dest] if cmd == "stage" => {
            let pin = runtime::PINS
                .iter()
                .find(|p| p.target == target)
                .ok_or_else(|| anyhow::anyhow!("Unknown target"))?;
            let digest = runtime::stage(pin, Path::new(archive), Path::new(dest))?;
            println!("Unqualified input {} manifest {digest}", runtime::UPSTREAM);
        }
        [cmd, target, commit] if cmd == "synthetic" => package::build(target, commit, None)?,
        [cmd, target, commit, archive, out] if cmd == "package" => {
            package::build(target, commit, Some((Path::new(archive), Path::new(out))))?
        }
        _ => anyhow::bail!("Expected source, stage, synthetic or package. See tooling/README.md"),
    }
    Ok(())
}
