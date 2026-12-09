# Historical draft of the Python standalone release notes

These notes record an earlier Python packaging plan. See the
[current native 0.1 release requirements](RELEASE_0_1.md).

The earlier plan called for bundling Python 3.12 and llama.cpp, with GGUF
models installed separately. The planned targets were Windows x64, macOS ARM64,
and Linux x64.

Before publication replace pending entries with verified release metadata: candidate commit/tag, platform and minimum OS/CPU, artifact filename/exact bytes/SHA-256, signature and notarization status, runtime build, model catalog revision/license/digest/bytes, actual storage paths, CPU and acceleration evidence, known issues and links to acceptance runs. Publish only qualified combinations; omit unavailable artifacts rather than invent URLs. Attach notices and applicable license texts. Obtain explicit maintainer approval.

Historical source CLI evidence: 18/18 read inspections, 3/3 health and 3/3 repair edits, 0/12 validation edits, native MCP 0/3; corrected parameter follow-up 0/3, fresh reads 2/3 and native MCP 0/1. See [Windows report](../benchmarks/results/2026-11-16-windows-preview-validation.md) and [parameter follow-up](../benchmarks/results/2026-11-16-parameter-followup.md). These are small samples with externally managed Ollama, not standalone qualification. Reference controls are not model-generated successes.

Use [onboarding](STANDALONE.md) and [security](SECURITY.md). Experimental only; review every change, keep permissions minimal, use trusted disposable projects, and report sanitized issues. No official publication is authorized by these notes.
