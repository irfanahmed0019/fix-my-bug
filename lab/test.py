#!/usr/bin/env python3
"""Grade a practice file or verify all five versions against the reference outputs."""

import argparse
from difflib import unified_diff
from pathlib import Path
import subprocess
import sys

HOME = Path(__file__).resolve().parent
TOOLS = {"c": "Fmbc", "py": "Fmbp", "rs": "Fmbr", "java": "Fmbj", "cpp": "Fmbcpp"}
TASKS = ["Grades", "Checkout", "Port"]


def test(file, expected, broken=False):
    command = TOOLS[file.suffix[1:]]
    try:
        result = subprocess.run(
            [command, "--timeout", "5", str(file)],
            capture_output=True,
            text=True,
            timeout=60,
        )
    except (OSError, subprocess.TimeoutExpired) as problem:
        print(problem)
        return False
    if result.returncode:
        print("BUILD OR RUN FAILED", file)
        print(result.stderr)
        return False
    same = result.stdout == expected
    if broken and not same:
        print("BUG REPRODUCED", file.name)
        return True
    if same and not broken:
        print("PASS", file.name)
        return True
    if broken:
        print("OUTPUT ALREADY MATCHES", file.name)
    else:
        print("OUTPUT DIFFERS", file)
        print(
            "".join(
                unified_diff(
                    expected.splitlines(True),
                    result.stdout.splitlines(True),
                    "expected",
                    "actual",
                )
            )
        )
        if result.stderr:
            print(result.stderr)
    return False


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "file", nargs="?", type=Path, help="One edited program in a task folder"
    )
    parser.add_argument("--language", choices=list(TOOLS))
    parser.add_argument(
        "--verify-pack",
        action="store_true",
        help="Also confirm every original broken file runs and gives a different result",
    )
    args = parser.parse_args()
    if args.file:
        folder = args.file.resolve().parent.parent
        if args.file.suffix[1:] not in TOOLS or not (folder / "expected.txt").is_file():
            parser.error("Use a task file, for example Grades/bugs/Grades.c")
        return int(not test(args.file, (folder / "expected.txt").read_text()))
    results = []
    for ext in [args.language] if args.language else TOOLS:
        print("\n" + TOOLS[ext], flush=True)
        for name in TASKS:
            folder = HOME / name
            expected = (folder / "expected.txt").read_text()
            if args.verify_pack:
                results.append(test(folder / "bugs" / f"{name}.{ext}", expected, True))
            results.append(test(folder / "fixed" / f"{name}.{ext}", expected))
    print(f"\n{sum(results)}/{len(results)} checks passed")
    return int(not all(results))


if __name__ == "__main__":
    sys.exit(main())
