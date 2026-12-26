# verus-selfbuild

Repository: <https://github.com/dniwx/verus-selfbuild>

A 20-case Verus dataset for studying how natural-language requirements, executable implementations, and formal specifications align. The current release is a **draft for review** (2026-12-26).

Each case contains:

- `requirement.md` — natural-language problem statement;
- `implementation.rs` — ordinary Rust; it is **correct in 11 cases and incorrect in 9 cases** (8 deliberate edits and one split whose implementation relies on an unstated sorted-input assumption);
- `reference_spec.rs` — the reference Verus specification;
- `reference_proof.rs` — a correct implementation with a Verus proof of the reference specification;
- `metadata.json` — per-case provenance, label, and file hashes.

`reference_proof.rs` is the proof artifact; do not treat `implementation.rs` as the reference solution.

## Quick start

Requirements: Python 3.10+ and a Verus executable.

```bash
python verify_references.py --verus /path/to/verus
```

On Windows:

```powershell
python verify_references.py --verus D:\path\to\verus.exe
```

The script checks all 20 `reference_proof.rs` files and prints `summary: 20/20 verified`. You can also set `VERUS_BIN` instead of `--verus`.

## Naming

| Prefix | Source | Example |
|---|---|---|
| `cf` / `lc` | VeriContest record (Codeforces / LeetCode id) | `cf1348A`, `lc1884` |
| `p` | CodeNet68 problem id | `p02952` |
| `csp` | CSP problem, named by core function | `csp_contains_k` |

`case_id` is stable. `source_id` records the original id; for the three CSP cases it is the Carina `myCase` id.

## Composition

- 8 VeriContest splits;
- 9 CodeNet68 cases with newly written specifications/proofs;
- 3 CSP cases with newly written specifications/proofs;
- 12 cases are existing CodeNet/CSP problems with newly written reference specifications/proofs; 8 are split from VeriContest;
- 9 cases contain a loop, 11 do not;
- labels: 11 `correct`, 9 `incorrect`.

The 20 cases do not overlap with `unified20`. No problem is newly invented; “newly written” refers only to the Verus specifications and proofs.

## Source fields

For VeriContest splits, `source_fields` maps the four files to the VeriContest record fields:

```json
{
  "requirement": "description",
  "implementation": "code",
  "reference_spec": "spec",
  "reference_proof": "verified"
}
```

For CodeNet68 and CSP cases, `source_fields` names the source statement and implementation files. No absolute local paths are stored.

## Labels and known limitations

- `label` describes whether `implementation.rs` agrees with the statement. It is a manual review label, not an independently validated ground truth.
- The eight VeriContest splits were labeled on 2026-12-26. Seven are `correct`; `cf2004C` is `incorrect`: its implementation and reference specification both assume the input is sorted descending, while the statement does not state that condition (the starter code does sort it).
- Eight implementations are deliberate changes made for this dataset: boundary comparisons, off-by-one loops, floor-vs-ceil, an extra hour, a dropped branch, and similar. They are intentionally easier than model-generated mistakes.
- The dataset has no per-case I/O test suite. The label and the reference proof are separate artifacts; `reference_proof.rs` is checked by Verus, but a proof passing does not by itself prove the specification matches the statement.
- The eight split `implementation.rs` files were given `pub struct Solution;` on 2026-12-26 so the Carina runner can compile them. This is an input-compatibility fix, not a problem change.
- `p02952` had an off-by-one error for `n = 100000` in the reference specification and proof. This was corrected on 2026-12-26: `100000` is not counted as a number with an odd number of digits. The reference proof was re-verified.

## Manifest fields

`manifest.json` records `name`, `version`, `status`, `naming`, `source_datasets`, `composition`, `labels`, `loops`, `verification`, and `cases`. Each case entry is identical to that case's `metadata.json` record:

- `case_id`, `source_dataset`, `source_id`, `entry`, `has_loop`, `provenance`, `adapted`, `label`, `status`;
- `reference_verification`: result of the Verus reference check;
- `files`: SHA-256 of each of the four artifacts;
- `notes`, `source_fields`, and (for split cases) `input_note`.

`cases.csv` is a flat index with case id, source, entry, loop flag, label, and provenance.

## Status

`draft_for_review`: format and file naming were audited on 2026-12-26; see [FORMAT-AUDIT.md](FORMAT-AUDIT.md). Semantic labels and fidelity still need independent human review before the dataset is treated as a benchmark. The companion weekly report reports Carina runs on this set, but those results are not part of the dataset files.

## Scope and cross-set mapping

This repository contains the **selfbuilt 20** only. The companion report also uses a separate `unified20` set (from VeriContest; includes `lc2903`), which is **not** part of this repository.

The Carina development cases mentioned in the report are not dataset ids. The CSP entries were derived from three of them:

| Carina case | Function | Selfbuilt entry |
|---|---|---|
| `myCase9` | `total_candies` | `csp_total_candies` |
| `myCase11` | `below_threshold` | `csp_below_threshold` |
| `myCase12` | `contains_k` | `csp_contains_k` |

`myCase5` (`count_opposite`) and `myCase8` (`max_passengers`) are audit examples only and are not in this repository.
