# TinyBuilder 0.1 candidate for development testing

This unsigned experimental portable package contains the native Rust CLI and a
pinned llama.cpp runtime. No model weights or lab executables are included.

**Security hold:** the b6500 runtime shipped in earlier development packages is
covered by published GGUF parsing advisories. Do not load models in those
packages. New Rust builds reject that revision before inference. Model-free
inspection remains available. Treat this b12359 candidate as model-free.
Do not supply a model or use /model. The separate b12658 lab result does
not qualify this runtime. Do not swap runtime folders between builds.
No Python, Rust, Ollama or Git is needed at run time on a compatible host.
OS/library prerequisites and clean-machine support are not yet established.
The Linux x64 candidate targets Ubuntu 22.04 and glibc 2.35. Clean-machine acceptance remains pending.

Extract the entire inner archive into a new directory (keep runtime next to
tinybuilder). Verify the archive SHA-256 against artifact.json from trusted CI.
Open a terminal in that directory. On Windows use .\tinybuilder.exe; on
macOS/Linux use ./tinybuilder. Run --version and doctor --project PATH.
In manifest-bound builds, doctor checks the adjacent runtime inventory.
For older packages, pass --runtime with the absolute path to the extracted
runtime directory. A successful inventory check does not qualify inference.

Run tui --project PATH for interactive inspection. Use /cat FILE, /search TEXT,
/help and /quit. For one-shot commands use read FILE --project PATH,
search TEXT --project PATH or inspect QUESTION --project PATH.
Alternatively, run app (or launch with no arguments), select the project
folder and press Enter at the GGUF prompt. The line interface supports
/cat, /search and /inspect. Paths with surrounding double quotes are accepted.
No file editing or command execution. Do not bypass OS security warnings; unsigned packages
are for controlled development testing only.

Exit with /quit. Remove the extracted application folder only, never your
project or separately stored model. No installer, signing, notarization,
clean-machine or independent redistribution approval is claimed.
See build.json and runtime/runtime-manifest.json for provenance and inventory.
