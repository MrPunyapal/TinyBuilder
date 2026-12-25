mod archive;
mod audit;
mod controls;
mod evidence;
mod package;
mod runtime;
mod verify;
use std::path::Path;

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn main() -> anyhow::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [cmd, mode, name] if cmd == "controls" => controls::check(mode, name)?,
        [cmd, path, meta, commit, digest, reviewed] if cmd == "verify-package" => {
            verify::package(
                Path::new(path),
                Path::new(meta),
                commit,
                digest,
                reviewed,
                None,
            )?
        }
        [cmd, root, path, meta, commit, digest, reviewed] if cmd == "verify-installed" => {
            verify::package(
                Path::new(path),
                Path::new(meta),
                commit,
                digest,
                reviewed,
                Some(Path::new(root)),
            )?
        }
        [cmd, revision, os] if cmd == "archive-url" => runtime::inspect(revision, os, None)?,
        [cmd, revision, os, input] if cmd == "inspect" => {
            runtime::inspect(revision, os, Some(Path::new(input)))?
        }
        [cmd, path] if cmd == "audit-osv" => audit::audit(Path::new(path))?,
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
        [cmd, target, commit] if cmd == "synthetic" => {
            package::build(target, commit, package::Mode::Synthetic)?
        }
        [cmd, target, commit, out] if cmd == "guided-preview" => {
            package::build(target, commit, package::Mode::Guided(Path::new(out)))?
        }
        [cmd, target, commit, archive, out] if cmd == "package" => package::build(
            target,
            commit,
            package::Mode::Candidate(Path::new(archive), Path::new(out)),
        )?,
        _ => anyhow::bail!("Invalid build-tool arguments. See tooling/README.md"),
    }
    Ok(())
}
