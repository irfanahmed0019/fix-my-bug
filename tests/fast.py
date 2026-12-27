"""Integration tests. Pass the absolute or relative path of the fmb executable."""

import sys, os, subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from concurrent.futures import ThreadPoolExecutor

exe = str(Path(sys.argv[1]).resolve())
examples = Path(__file__).resolve().parents[1] / "examples"


def run(name, stdin="", code=0, flags=("--fast",), needle=""):
    p = subprocess.run(
        [exe, *flags, name],
        input=stdin,
        text=True,
        capture_output=True,
        env=dict(os.environ, FMB_CACHE_TRACE="1"),
        timeout=30,
    )
    assert p.returncode == code and needle in p.stderr, (name, p)
    return p


with TemporaryDirectory(prefix="fmb test ") as tmp:
    root = Path(tmp)
    for name in ["demo.py", "demo.rs", "Demo.java", "demo.cpp"]:
        src = root / name
        src.write_bytes((examples / name).read_bytes())
        first = run(src, needle="cache: miss")
        again = run(src, needle="cache: hit")
        assert first.stdout == again.stdout and first.stdout.endswith("6! = 720\n")
        src.write_text(src.read_text().replace("7", "5").replace("6", "4"))
        assert run(src, needle="cache: miss").stdout.endswith("4! = 24\n")
        bad = examples / (
            "errors/Typo.java" if name.endswith(".java") else "errors/typo" + src.suffix
        )
        src.write_bytes(bad.read_bytes().replace(b"class Typo", b"class Demo"))
        for _ in range(2):
            err = run(src, code=1).stderr
            assert (
                "Suggestion :" in err
                and "Try " in err
                and "total" in err.split("Try ")[-1].splitlines()[0]
            ), err
        print(name, "cache, edits and diagnostics OK", flush=True)
    py = root / "read.py"
    py.write_text("age=0\nprint(input())\n")
    assert run(py, "abc\n", needle="W001").stdout == "abc\n"
    assert run(py, "xyz\n", needle="W001").stdout == "xyz\n"
    py.write_text("print(3/0)")
    for _ in range(2):
        run(py, code=1, needle="Division by zero")
    run(py, flags=("--safe", "--fast"), code=1, needle="Options")
    py.write_text("raise SystemExit(23)")
    run(py, code=23)
    for ext, dep, body in [
        (
            "cpp",
            "val.h",
            '#include "val.h"\n#include <cstdio>\nint main(){printf("%d", VALUE); }',
        ),
        ("rs", "val.rs", 'mod val; fn main(){print!("{}",val::VALUE);}'),
    ]:
        src = root / ("read." + ext)
        src.write_text(body)
        for val in [21, 32]:
            (root / dep).write_text(
                f"#define VALUE {val}"
                if ext == "cpp"
                else f"pub const VALUE: i32 = {val};"
            )
            for status in ["miss", "hit"]:
                assert run(src, needle="cache: " + status).stdout == str(val)
    py.write_text("print(42)")
    with ThreadPoolExecutor(4) as pool:
        assert all(p.stdout == "42\n" for p in pool.map(run, [py] * 8))
    print(
        "Fresh stdin, warning replay, runtime errors, flags, exit status, C++ headers, Rust modules and concurrent launches OK"
    )
