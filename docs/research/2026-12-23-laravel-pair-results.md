# Laravel paired mechanism pilot — observation, 2026-12-23

## Frozen conditions and scope

This is a completed private, noncommercial feasibility pilot on a connected, non-elevated Windows x64 host using the existing authenticated loopback, CPU-only RPC-free runtime. It is not a public distribution qualification, isolation proof, or coding-quality benchmark at scale. The operator received explicit owner approval for exactly the eight distinct sequential cells. No model download, candidate PHP execution, retries, or paid inference occurred.

- Frozen source: `93c115885abb2dce86d7133d80c0521b3f0a3a31`, tree `5c318c098363dfe59d90753e726f07eb8c61cc8d`.
- Driver SHA-256: `512d326a1a2b789fa2b4db040242eb5993c4bd390b2c17e8d9259e2debc25019`.
- Record SHA-256: `7362e173f3792a814dadca225c6e6085ca8e455f2c80bd1fe52d401b37a16f84`.
- Private preflight SHA-256: `14585138150ea2da6c1f7ecc4e2729e09e77c4b161576aef99c2b68953999899`.
- CPU server SHA-256: `3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10`.
- Model 1.5B Q4_K_M SHA-256: `29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104` (Apache 2.0).
- Model 3B Q4_K_M SHA-256: `4a188102020e9c9530b687fd6400f775c45e90a0d7baafe65bd0a36963fbb7ba` (Qwen Research, private noncommercial evaluation; not a product-default recommendation).
- The frozen experiment's two questions, same corpus, neutral lexical control, TinyBuilder retrieval, common packer, prompt identities, ordering and oracles are in [the paired design](2026-12-23-laravel-pair.md).
- Same generation settings: context 4096, output cap 192, temperature 0, seed 1. Both arms cover one of two tasks fully in model-free retrieval; neither was tuned after freezing. Actual B context differs by 201 bytes/49 tokens despite a common cap.

## Actual categorical results

All eight completed at the transport and resource level, with independent observer pass, owned listener released, job empty and closed, driver exit 0, and no remaining benchmark process. No raw response envelope or generated answer was retained. There are eight durable reservations, eight used markers, and eight completion receipts. Each ID is permanently consumed.

| Order | Model | Task | Arm | Input tokens | Output tokens | Finish | Format valid | Semantic status | Driver elapsed ms | Peak tree GiB | Minimum free GiB |
|---:|---|---|---|---:|---:|---|---|---|---:|---:|---:|
| 1 | 1.5b | A | lexical | 385 | 167 | stop | no | withheld_unknown | 8950 | 1.742 | 5.126 |
| 2 | 1.5b | A | tinybuilder | 387 | 192 | length | no | withheld_unknown | 9613 | 1.741 | 5.124 |
| 3 | 1.5b | B | tinybuilder | 326 | 147 | stop | no | withheld_unknown | 7782 | 1.733 | 5.164 |
| 4 | 1.5b | B | lexical | 375 | 153 | stop | no | withheld_unknown | 8139 | 1.739 | 5.131 |
| 5 | 3b | B | lexical | 375 | 95 | stop | no | withheld_unknown | 11514 | 3.317 | 3.616 |
| 6 | 3b | B | tinybuilder | 326 | 125 | stop | no | withheld_unknown | 13321 | 3.308 | 3.601 |
| 7 | 3b | A | tinybuilder | 387 | 114 | stop | no | withheld_unknown | 12958 | 3.319 | 3.587 |
| 8 | 3b | A | lexical | 385 | 112 | stop | no | withheld_unknown | 12844 | 3.318 | 3.597 |

- Both models completed 4/4 transport cells. 1.5B elapsed 7.782–9.613 s, max 1.742 GiB peak tree; 3B elapsed 11.514–13.321 s, max 3.319 GiB. Minimum free memory across the campaign was 3.587 GiB.
- 0/8 responses met the frozen response format. Seven stopped normally; one (1.5B A TinyBuilder) reached the 192-token limit.
- 0/8 passed the privacy screen. The deliberately conservative screen withheld every answer. Semantic assessment was therefore **unknown for all eight**, not zero correctness or a proven tie. No output was recovered or inferred. Format failure is an actual observed negative result, but not a semantic score.
- **The TinyBuilder mechanism is not demonstrated by this pilot.** A model size benefit or detriment in semantic quality is also not established. The reliable operational result is that both specific local model artifacts completed within the fixed resource envelope on this host. A two-task synthetic experiment cannot establish general Laravel coding usefulness.
- Keep model shopping separate from mechanism evidence. Future scoring design must be independently reviewed, privacy-preserving and frozen before any new experiment, make semantic assessment independent of format, preserve unknowns and negative results, avoid oracle leakage or tuning on this pilot, and require new authorization for any actual inference. Never retry or reset any of these IDs.

## Evidence hashes

Private categorical metrics and independent observation files remain available to the operator. The digests below identify exact retained files without exposing local paths, listener details or generated text.

| Attempt ID | Metrics SHA-256 | Independent observation SHA-256 |
|---|---|---|
| `ca11b921bc6315fa48f63c86ed390599` | `a44e8956b44420b10a438a84f54c34c904a51766a949e2d0e59157b23918487d` | `9b6dddb50a3d18beb46c138163b8803ceb5d02a63e8d7205c31b261f96cdbb4b` |
| `ca11df321b087c826f777a05c92156d9` | `ab6f9b7fd53842ae340f30dd1a6d806ddaadd320394c52578f8896399e293bb5` | `7e57c1dbe9ef9c06d4766657505b05c371617599c95da00a818ae3e81257872a` |
| `ca11b7d5cc1b7891b93c49b125e101e6` | `2aaf5ad4443f3656a7753fd6f41b21c92f5fc63db9974ce8d65455631f9ee0bd` | `6aeb52294c3388c3f31ee6fd9713a438e82ca743aa09b5a908906aa79e2818c5` |
| `ca114f7d6b0ae92212fc4d2ff0600ea7` | `fc7f5bc5f92ac0087416fd5e7a67556a09e9ea4d659e2638251c2240376c8339` | `c57aa96d2c06d1dcf92c29126789ff8d0ad0ab72dbc2bc2f179b9cc16ca973c2` |
| `ca11dba895611569e223084d1ab8cec1` | `9bc4dab421f6333bd1520fcba153142c1e34d0e95e5af92a164cd0917b5ffe5f` | `34ef28773aea653bd3f0e3da808a788bcd86448ee83c80d48416d528137bae04` |
| `ca11c3ee5493c8f563b48a4f5ffbc6f8` | `39e6f96bf96ba0a05be6484485ed7c6558820db062c2d0e63f284b7e9beb00b0` | `a81a1c2de314cd4e4d8b7a04e7186859a806372f71b102e579702206af471953` |
| `ca11e01ca6cd97e5f75608ab0fcc34a0` | `b844fb8c60cd611f2bae88447e0a33252892ca7a21a80a7fe9230e6d5bf24e94` | `86a09749bcc56525ae688eb1cb8f8f3656af9a2421701cc93930b9452a1f8663` |
| `ca1126d803d70d5268072544fe343436` | `75e88d67d52b493fefca9f5d7f1f8bf8f6a100e791f568f08b5cc66c225a4611` | `8a68ac2dbdcdf971c3f5d84d5405dd011b326d8c28d4bb19be22544808c77119` |

The original source snapshot and historic failed attempts remain unchanged. No release or merge is authorized by this observation.
