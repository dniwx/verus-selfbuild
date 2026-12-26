# Format and naming audit — 2026-12-26

Scope: the 20-case `verus-selfbuild` draft. This audit checked structure, naming, metadata consistency, and re-ran the reference proofs. It is not an independent semantic review.

## What changed

- Every case has the same five files: `requirement.md`, `implementation.rs`, `reference_spec.rs`, `reference_proof.rs`, `metadata.json`.
- `metadata.json` and the matching `manifest.json` entry are identical.
- Removed absolute local paths (`source_path`, `source_requirement`, `source_implementation`, `source_reference_spec`, `source_reference_proof`). Provenance is now recorded as `source_dataset`, `source_id`, `source_fields`, and `provenance`.
- Added top-level `naming`, `labels`, `loops`, and `source_datasets` fields; the composition is 8 VeriContest splits, 9 CodeNet68 cases, 3 CSP cases (12 CodeNet/CSP problems with newly written specs/proofs).
- Case ids were not renamed. `cf`/`lc` are VeriContest ids, `p` is a CodeNet68 id, and `csp_` is a CSP case named by its function. `source_id` records the original id.
- Reference verification was refreshed for all cases: 20/20 pass Verus.
- `p02952` boundary fix: `n = 100000` is no longer counted as a number with an odd number of digits. The reference specification/proof was corrected and re-verified.
- `cf2004C` is annotated in its notes: both the implementation and the reference specification assume a sorted-descending input, which the statement does not state. It remains label `incorrect`.
- All eight VeriContest split inputs have an `input_note` recording the `pub struct Solution;` compatibility fix for the Carina runner.
- Added `verify_references.py` and `cases.csv`.

## Unchanged

- Case ids and problem statements.
- Labels: 11 correct, 9 incorrect.
- Provenance composition and loop counts (9 with loop, 11 without loop).
- `implementation.rs` files other than the `pub struct Solution;` compatibility addition to the split cases.

## Checks

- 20 cases, 20/20 reference proofs verified with Verus.
- No duplicate case ids.
- Every entry function name occurs in `implementation.rs` and `reference_proof.rs`.
- No absolute local paths in per-case metadata or manifest.
- Each `files` map matches the SHA-256 of the current four artifacts.
