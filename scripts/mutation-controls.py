#!/usr/bin/env python3
"""Spec-strength mutation matrix for the verus-ic gates.

For every contract-bearing function, plant one targeted mutant in a source file, run the pinned
Verus release, and require the verifier to reject it. A mutation that is accepted means the clause
constrains nothing (a spec-strength gap). Files are restored in a finally block and the matrix ends
with a baseline-green re-check.

Usage: python3 scripts/mutation-controls.py
"""

from __future__ import annotations

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LAUNCHER = ROOT / "scripts" / "verus-0.2026.10.18"

# (id, file, old, new, package)
MUTANTS = [
    (
        "page-bytes-wrong-constant",
        "crates/verus-ic/src/stable64.rs",
        "pages * PAGE_BYTES",
        "pages * (PAGE_BYTES - 1)",
        "verus-ic",
    ),
    (
        "stable64-write-drops-data",
        "crates/verus-ic/src/stable64.rs",
        """            bytes: mem.bytes.subrange(0, offset as int)
                + data
                + mem.bytes.subrange(offset as int + data.len(), mem.bytes.len() as int),""",
        "            bytes: mem.bytes,",
        "verus-ic",
    ),
    (
        "gateway-writes-zeros",
        "crates/verus-ic/src/gateway.rs",
        "ptr_mut_write(dst, Tracked(dst_perm), block);",
        "ptr_mut_write(dst, Tracked(dst_perm), [0u8; N]);",
        "verus-ic",
    ),
    (
        "add-one-always-some",
        "examples/verified-update/src/lib.rs",
        """    if x == u64::MAX {
        None
    } else {
        Some(x + 1)
    }""",
        "    Some(x + 1)",
        "verus-ic-example-update",
    ),
    (
        "grow-to-drops-zero-fill",
        "crates/verus-ic/src/stable64.rs",
        """        Some(Mem {
            pages: new_pages,
            bytes: mem.bytes + Seq::new(
                ((new_pages as int - mem.pages as int) * (PAGE_BYTES as int)) as nat,
                |_i: int| 0u8,
            ),
        })""",
        "        Some(Mem { pages: new_pages, bytes: mem.bytes })",
        "verus-ic",
    ),
    (
        "write-then-read-wrong-offset",
        "crates/verus-ic/src/token.rs",
        "    read(Tracked(&mut *t), dst, offset);",
        "    read(Tracked(&mut *t), dst, offset + 1);",
        "verus-ic",
    ),
    (
        "driver-skips-growth",
        "crates/verus-ic/src/token.rs",
        "    let additional = target - pages;",
        "    let additional = 0;",
        "verus-ic",
    ),
    (
        "async-returns-input",
        "examples/verified-update/src/lib.rs",
        """    add_one_checked(x)
}""",
        """    Some(x)
}""",
        "verus-ic-example-update",
    ),
]


def verify(package: str) -> tuple[int, str]:
    cmd = [
        str(LAUNCHER),
        "cargo",
        "verus",
        "verify",
        "-p",
        package,
        "--features",
        "verus",
    ]
    proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    return proc.returncode, proc.stdout + proc.stderr


def first_error(output: str) -> str:
    for line in output.splitlines():
        stripped = line.strip()
        if stripped.startswith("error"):
            return stripped
    return "(no error line)"


def main() -> int:
    packages = sorted({mutant[4] for mutant in MUTANTS})
    for package in packages:
        code, output = verify(package)
        print(f"baseline {package}: exit {code}")
        if code != 0:
            print(output)
            return 1

    rows = []
    for name, relpath, old, new, package in MUTANTS:
        path = ROOT / relpath
        original = path.read_text()
        if old not in original:
            rows.append((name, "SKIP", "pattern not found"))
            continue
        path.write_text(original.replace(old, new, 1))
        try:
            code, output = verify(package)
            status = "REJECTED" if code != 0 else "ACCEPTED (spec gap)"
            rows.append((name, status, first_error(output)))
        finally:
            path.write_text(original)

    print()
    print("| mutant | result | first error |")
    print("| --- | --- | --- |")
    for name, status, error in rows:
        print(f"| {name} | {status} | {error} |")

    for package in packages:
        code, _ = verify(package)
        print(f"restored {package}: exit {code}")
        if code != 0:
            return 1

    return 0 if all(row[1] == "REJECTED" for row in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
