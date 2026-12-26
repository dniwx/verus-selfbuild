#!/usr/bin/env python3
"""Verify all reference_proof.rs files with Verus.

Windows:
    python verify_references.py --verus D:\\path\\to\\verus.exe
Linux/macOS:
    VERUS_BIN=/path/to/verus python verify_references.py
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
RESULT_RE = re.compile(r"verification results::\s*(\d+)\s+verified,\s*(\d+)\s+errors")
TIMEOUT_RE = re.compile(r"resource limit|timeout", re.I)


def find_verus(explicit: str | None) -> str:
    candidates = [explicit, os.environ.get("VERUS_BIN"), shutil.which("verus")]
    for cand in candidates:
        if cand:
            p = Path(cand)
            if p.is_file():
                return str(p.resolve())
            found = shutil.which(cand)
            if found:
                return found
    raise SystemExit(
        "verus not found. Pass --verus /path/to/verus or set VERUS_BIN."
    )


def verify_one(verus: str, path: Path, timeout: int) -> dict:
    cmd = [verus, "--crate-name", "selfbuilt_ref", str(path)]
    try:
        proc = subprocess.run(
            cmd,
            cwd=str(ROOT),
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            timeout=timeout,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
    except subprocess.TimeoutExpired as exc:
        out = (exc.stdout or "")
        if isinstance(out, bytes):
            out = out.decode("utf-8", "replace")
        return {
            "ok": False,
            "verified": 0,
            "errors": 1,
            "compile_error": False,
            "timeout": True,
            "out": out,
        }

    m = RESULT_RE.search(proc.stdout)
    if not m:
        return {
            "ok": False,
            "verified": 0,
            "errors": 1,
            "compile_error": True,
            "timeout": bool(TIMEOUT_RE.search(proc.stdout)),
            "out": proc.stdout,
        }
    verified, errors = int(m.group(1)), int(m.group(2))
    return {
        "ok": proc.returncode == 0 and errors == 0,
        "verified": verified,
        "errors": errors,
        "compile_error": False,
        "timeout": False,
        "out": proc.stdout,
    }


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--verus", help="path to verus executable")
    ap.add_argument("--timeout", type=int, default=180)
    ap.add_argument("--json", action="store_true", help="print JSON result")
    ap.add_argument("--out", help="write JSON result to this path")
    args = ap.parse_args()

    verus = find_verus(args.verus)
    manifest = json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))
    results = []
    for case in manifest["cases"]:
        cid = case["case_id"]
        path = ROOT / cid / "reference_proof.rs"
        res = verify_one(verus, path, args.timeout)
        res["case_id"] = cid
        results.append(res)
        mark = "OK" if res["ok"] else "FAIL"
        print(
            f"{mark:4} {cid:24} verified={res['verified']:3} "
            f"errors={res['errors']:3} compile_error={res['compile_error']} "
            f"timeout={res['timeout']}",
            flush=True,
        )
    n_ok = sum(1 for r in results if r["ok"])
    summary = {
        "n": len(results),
        "n_ok": n_ok,
        "failed": [r["case_id"] for r in results if not r["ok"]],
        "results": results,
    }
    print(f"\nsummary: {n_ok}/{len(results)} verified")
    if args.out:
        out_path = Path(args.out)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    if args.json:
        print(json.dumps(summary, ensure_ascii=False, indent=2))
    return 0 if n_ok == len(results) else 1


if __name__ == "__main__":
    sys.exit(main())
