#!/usr/bin/env python3
"""Measure FMB and direct builds. Never overwrite source or leave binaries behind."""

import argparse
import csv
import os
from pathlib import Path
import shutil
import signal
import statistics
import subprocess as sp
import sys
import tempfile
import threading
import time

LANG = {
    ".c": "Fmbc",
    ".py": "Fmbp",
    ".rs": "Fmbr",
    ".java": "Fmbj",
    ".cpp": "Fmbcpp",
    ".cc": "Fmbcpp",
    ".cxx": "Fmbcpp",
    ".C": "Fmbcpp",
}
NAMES = ["demo.c", "demo.py", "demo.rs", "demo.java", "demo.cpp"]


def measure(cmd, label, timeout):
    """Run the display independently so the timer never waits for a refresh."""
    done = threading.Event()
    interactive = sys.stderr.isatty()

    def tick():
        while not done.wait(0.025):
            print(
                f"\r  {label:<10} {(time.perf_counter() - start) * 1000:10.2f} ms …",
                end="",
                file=sys.stderr,
                flush=True,
            )

    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        ticker = threading.Thread(target=tick, daemon=True)
        if interactive:
            print(f"  {label:<10}       0.00 ms …", end="", file=sys.stderr, flush=True)
        start = time.perf_counter()
        if interactive:
            ticker.start()
        try:
            p = sp.Popen(
                cmd, stdin=sp.DEVNULL, stdout=out, stderr=err, start_new_session=True
            )
            try:
                status = wait_exact(p, timeout)
            except (TimeoutError, KeyboardInterrupt):
                try:
                    os.killpg(p.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                p.wait()
                raise
        finally:
            elapsed = (time.perf_counter() - start) * 1000
            done.set()
            if interactive:
                ticker.join()
                print("\r\033[K", end="", file=sys.stderr)
            print(f"  {label:<10} {elapsed:10.2f} ms", file=sys.stderr, flush=True)
        out.seek(0)
        err.seek(0)
        stdout, stderr = out.read(), err.read()
    if status:
        sys.stderr.buffer.write(stderr + stdout)
        raise RuntimeError(f"{label} exited with status {status}")
    return elapsed, stdout, stderr


def wait_exact(proc, seconds):
    # Debian pidfds avoid polling delays on the short builds.
    import select

    try:
        fd = os.pidfd_open(proc.pid)
    except (AttributeError, OSError):
        try:
            return proc.wait(timeout=seconds)
        except sp.TimeoutExpired:
            raise TimeoutError from None
    try:
        if not select.select([fd], [], [], seconds)[0]:
            raise TimeoutError
        return proc.wait()
    finally:
        os.close(fd)


def commands(src, folder, direct, driver):
    kind = LANG[src.suffix]
    product = folder / ("app" + {".py": ".pyc", ".java": ".jar"}.get(src.suffix, ""))
    launch = [product]
    if kind == "Fmbp":
        launch = [sys.executable, product]
    elif kind == "Fmbj":
        launch = ["java", "-jar", product]
    if not direct:
        return [driver or kind, "--build", src, "-o", product], launch
    if kind == "Fmbj":
        javac = (
            ["javac"]
            if shutil.which("javac")
            else ["java", "-m", "jdk.compiler/com.sun.tools.javac.Main"]
        )
        return javac + ["-proc:none", "-encoding", "UTF-8", "-d", folder, src], [
            "java",
            "-cp",
            folder,
            src.stem,
        ]
    if kind == "Fmbp":
        return [
            sys.executable,
            "-c",
            "import py_compile,sys;py_compile.compile(sys.argv[1],sys.argv[2],doraise=True)",
            src,
            product,
        ], launch
    tool = {
        "Fmbc": ["gcc", "-O0"],
        "Fmbr": ["rustc", "--edition=2021"],
        "Fmbcpp": ["g++", "-std=c++17", "-Wall", "-Wextra", "-Wpedantic"],
    }[kind]
    return tool + [src, "-o", product], launch


def main():
    parser = argparse.ArgumentParser(
        description="Live build timer for trusted, noninteractive single-file programs. Defaults to all five demos."
    )
    parser.add_argument("files", nargs="*", type=Path)
    parser.add_argument(
        "--compare",
        action="store_true",
        help="Also build with the direct toolchain and verify stdout",
    )
    parser.add_argument(
        "--repeat", type=int, default=1, help="Trials per tool, default 1"
    )
    parser.add_argument(
        "--csv", type=Path, help="New CSV file for individual measurements"
    )
    parser.add_argument("--build-only", action="store_true", help="Do not execute")
    parser.add_argument(
        "--timeout", type=int, default=10, help="Execution time limit in seconds"
    )
    parser.add_argument("--driver", help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.repeat < 1 or args.timeout < 1:
        parser.error("Use positive counts and times.")
    paths = args.files
    if not paths:
        root = (
            Path(__file__).resolve().parent if "__file__" in globals() else Path.cwd()
        )
        if not (root / "demo.c").exists():
            if (root / "lab" / "demo.c").is_file():
                root = root / "lab"
            else:
                root = root.parent / "share" / "fmb" / "lab"
        paths = [root / name for name in NAMES]
    for src in paths:
        if not src.is_file() or src.suffix not in LANG:
            parser.error(f"Check source path and extension: {src}")
    records = []
    for src in paths:
        src = src.absolute()
        samples = {"FMB": []}
        if args.compare:
            samples["Direct"] = []
        for trial in range(args.repeat):
            reference = None
            for tool in list(samples) if trial % 2 == 0 else list(samples)[::-1]:
                print(
                    f"\n{src.name}  |  {tool}  |  {trial + 1}/{args.repeat}",
                    file=sys.stderr,
                    flush=True,
                )
                with tempfile.TemporaryDirectory(prefix="fmb-timer-") as tmp:
                    build, run = commands(src, Path(tmp), tool == "Direct", args.driver)
                    build_ms, _, warnings = measure(build, "Build", 90)
                    if warnings and trial == 0:
                        sys.stderr.buffer.write(warnings)
                    run_ms = None
                    if not args.build_only:
                        run_ms, result, err = measure(run, "Execution", args.timeout)
                        if err and trial == 0:
                            sys.stderr.buffer.write(err)
                        if reference is not None and result != reference:
                            raise RuntimeError(
                                f"Output mismatch in {src.name}. Check input and output before comparing speed."
                            )
                        reference = result
                        if trial == 0 and tool == "FMB":
                            sys.stdout.buffer.write(result)
                            sys.stdout.flush()
                    samples[tool].append((build_ms, run_ms))
                    records.append(
                        [
                            src.name,
                            tool,
                            trial + 1,
                            round(build_ms, 4),
                            "" if run_ms is None else round(run_ms, 4),
                        ]
                    )
        for key, data in samples.items():
            med = statistics.median
            summary = (
                f"Median {src.name} | {key}: build {med(x for x, _ in data):.2f} ms"
            )
            if not args.build_only:
                summary += f", execution {med(y for _, y in data):.2f} ms"
            print(summary, file=sys.stderr)
    if args.csv:
        with args.csv.open("x", newline="") as out:
            writer = csv.writer(out)
            writer.writerow(["file", "tool", "trial", "build_ms", "execution_ms"])
            writer.writerows(records)


if __name__ == "__main__":
    try:
        main()
    except TimeoutError:
        sys.exit("FMB timer stopped the process at its time limit.")
    except (RuntimeError, OSError) as problem:
        sys.exit(f"FMB timer: {problem}")
    except KeyboardInterrupt:
        sys.exit(130)
