#!/usr/bin/env python3
"""Live GCC vs FMB for trusted C programs. Python 3.10+, no pip packages."""

import argparse
import os
from pathlib import Path
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import time
import textwrap

COLOR = sys.stdout.isatty() and "NO_COLOR" not in os.environ


def green(s):
    return f"\033[1;32m{s}\033[0m" if COLOR else s


def measure(command, stdin, timeout):
    start = time.perf_counter_ns()
    proc = subprocess.Popen(
        command,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
    )
    try:
        output, log = proc.communicate(stdin, timeout=timeout)
    except (subprocess.TimeoutExpired, KeyboardInterrupt) as exc:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait()
        if isinstance(exc, KeyboardInterrupt):
            raise
        raise RuntimeError(
            f"{command[0]} exceeded {timeout} seconds. Check input or loops."
        ) from None
    ms = (time.perf_counter_ns() - start) / 1_000_000
    return ms, output, log, proc.returncode


def display_output(pair):
    width = min(48, (shutil.get_terminal_size().columns - 5) // 2)
    width = max(14, width)

    def preview(result):
        raw, status = result
        rows = []
        for line in raw.decode(errors="replace").replace("\x1b", "?").splitlines()[:12]:
            rows.extend(textwrap.wrap(line, width) or [""])
        if len(rows) > 12 or raw.count(b"\n") > 12:
            rows = rows[:11] + ["..."]
        return (rows or ["(no output)"]) + [f"[exit {status}]"]

    left, right = (preview(pair[k]) for k in ("GCC", "FMB"))
    print(f"\n{'GCC output':<{width}} | FMB output")
    print("-" * width + "-+-" + "-" * width)
    for i in range(max(len(left), len(right))):
        a = left[i] if i < len(left) else ""
        b = right[i] if i < len(right) else ""
        print(f"{a:<{width}} | {b}")


def row(title, a, b):
    left, right = f"{a:10.3f}", f"{b:10.3f}"
    ratio = max(a, b) / min(a, b) if min(a, b) else 1
    if ratio < 1.05:
        winner = "Close (<5%)"
    elif a < b:
        left = green(left)
        winner = f"GCC {ratio:.2f}x"
    else:
        right = green(right)
        winner = f"FMB {ratio:.2f}x"
    print(f"{title:<14} {left}   {right}   {winner}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", nargs="?", type=Path, default=Path("demo.c"))
    parser.add_argument(
        "-n", "--repeat", type=int, default=10, help="measured pairs (default 10)"
    )
    parser.add_argument(
        "-O",
        "--opt",
        choices=["0", "1", "2", "3", "s"],
        default="0",
        help="GCC optimization level",
    )
    parser.add_argument(
        "--input", type=Path, help="replay this file as stdin on every run"
    )
    parser.add_argument("--timeout", type=int, default=5, help="seconds per execution")
    args = parser.parse_args()
    if args.repeat < 1 or args.timeout < 1:
        parser.error("Use positive counts and timeouts.")
    src = args.source.absolute()
    if not src.is_file() or src.suffix != ".c":
        parser.error(f"Cannot find a C file at {src}. Pass the path to demo.c.")
    gcc = shutil.which("gcc")
    fmb = shutil.which("fmbc") or shutil.which("Fmbc")
    if not gcc or not fmb:
        parser.error(
            "Install GCC and FMB first. Check with 'gcc --version' and 'Fmbc --doctor'."
        )
    stdin = args.input.read_bytes() if args.input else b""
    stats = {"GCC": [], "FMB": []}
    print(
        f"{src.name}  |  GCC -O{args.opt} vs native FMB  |  {args.repeat} trials + warmup",
        flush=True,
    )
    print("Both programs run once per pair. Times are in milliseconds.", flush=True)
    with tempfile.TemporaryDirectory(prefix="fmb-race-") as directory:
        root = Path(directory)
        for trial in range(args.repeat + 1):
            pair = {}
            for name in ["GCC", "FMB"] if trial % 2 == 0 else ["FMB", "GCC"]:
                exe = root / f"{name}-{trial}"
                compiler = [gcc, "-O" + args.opt] if name == "GCC" else [fmb]
                build, _, warnings, status = measure(
                    compiler + [src, "-o", exe], b"", 60
                )
                if status or trial == 0 and warnings:
                    print(
                        f"\n{name} diagnostics:\n{warnings.decode(errors='replace')}",
                        file=sys.stderr,
                    )
                if status:
                    raise RuntimeError(f"{name} build failed. No valid comparison.")
                elapsed, out, err, code = measure([exe], stdin, args.timeout)
                exe.unlink()
                if code < 0 or code == 101 and b"FMB panic" in err:
                    raise RuntimeError(
                        f"{name} stopped ({code}): {err.decode(errors='replace')}"
                    )
                if err and trial == 0:
                    print(
                        f"{name} stderr: {err.decode(errors='replace')}",
                        file=sys.stderr,
                    )
                pair[name] = (out, code)
                if trial:
                    stats[name].append((build, elapsed, build + elapsed))
            if not trial or pair["GCC"] != pair["FMB"]:
                display_output(pair)
            if pair["GCC"] != pair["FMB"]:
                raise RuntimeError("Different stdout or exit codes. No speed winner.")
            if pair["GCC"][1]:
                raise RuntimeError(
                    "Both programs returned nonzero. Check program results first."
                )
            if trial == 0:
                print("\nLive totals       GCC ms       FMB ms   Faster")
            else:
                row(f"Trial {trial}", stats["GCC"][-1][2], stats["FMB"][-1][2])
    print("\nMedian            GCC ms       FMB ms   Faster")
    for i, label in enumerate(["Build", "Execution", "Build + run"]):
        row(
            label,
            *(statistics.median(x[i] for x in stats[name]) for name in ("GCC", "FMB")),
        )
    print("\nAll outputs and exit codes matched. Execution includes process startup.")
    print("The 5% close-call rule is a display heuristic, not a statistical test.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError) as exc:
        sys.exit(str(exc))
    except KeyboardInterrupt:
        sys.exit(130)
