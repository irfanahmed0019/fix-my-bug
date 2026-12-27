"""Run from a terminal with FMB 0.9.0 and the five toolchains on PATH."""

from pathlib import Path
from tempfile import TemporaryDirectory
from time import perf_counter_ns
import argparse
import subprocess, shutil, json, statistics

javac = (
    ["javac"]
    if shutil.which("javac")
    else ["java", "-m", "jdk.compiler/com.sun.tools.javac.Main"]
)


def run(commands):
    start = perf_counter_ns()
    for cmd in commands:
        out = subprocess.run(cmd, stdout=subprocess.PIPE, check=True, timeout=30).stdout
    if out != expected:
        raise ValueError((cmd, out, expected))
    return round((perf_counter_ns() - start) / 1e6, 3)


p = argparse.ArgumentParser()
p.add_argument("--old", help="previous version of fmb")
p.add_argument("--binary", default="fmb")
p.add_argument("--output", default="fast-results.json")
p.add_argument("--repeat", type=int, default=7)
args = p.parse_args()
binary = args.binary
results = {}
for n in [900000]:
    value = 17
    for i in range(n):
        value = (value * 31 + i) % 100003
    expected = f"{value}\n".encode()
    loop = (
        f"int value=17;\n for(int i=0;i<{n};i++){{\n value=(value*31+i)%100003;\n }}\n"
    )
    c = (
        "#include <stdio.h>\nint main(void){\n"
        + loop
        + ' printf("%d\\n",value);\n return 0;\n}\n'
    )
    cases = [
        (
            "py",
            f"value=17\nfor i in range({n}):\n    value=(value*31+i)%100003\nprint(value)\n",
            ["python3"],
        ),
        (
            "rs",
            f'fn main(){{let mut value=17; for i in 0..{n} {{value=(value*31+i)%100003;}} println!("{{}}",value);}}',
            ["rustc", "--edition=2021"],
        ),
        (
            "java",
            "public class Race {public static void main(String[] args){\n"
            + loop
            + "System.out.println(value);}}",
            javac + ["-proc:none", "-encoding", "UTF-8"],
        ),
        ("cpp", c, ["g++", "-std=c++17", "-Wall", "-Wextra", "-Wpedantic"]),
    ]
    results[n] = {}
    for ext, code, driver in cases:
        times = {}
        with TemporaryDirectory() as folder:
            src = Path(folder) / ("Race." + ext)
            exe = Path(folder) / "program"
            direct = (
                [[driver[0], src]]
                if ext == "py"
                else [driver + ["-d", folder, src], ["java", "-cp", folder, "Race"]]
                if ext == "java"
                else [driver + [src, "-o", exe], [exe]]
            )
            current = [[binary, src]]
            fast = [[binary, "--fast", src]]
            for trial in range(args.repeat):
                src.write_text(code)
                cmds = {"direct": direct, "normal": current}
                if args.old:
                    cmds["old"] = [[args.old, src]]

                def record(name, commands):
                    times.setdefault(name, []).append(run(commands))

                def both():
                    record("fast_miss", fast)
                    record("fast_hit", fast)

                if trial % 2:
                    both()
                for name in list(cmds)[:: -1 if trial % 2 else 1]:
                    record(name, cmds[name])
                if not trial % 2:
                    both()
                record("direct_run", direct[-1:])
                print(ext, trial + 1, "/", args.repeat, flush=True)
        results[n][ext] = times
        print(
            n,
            ext,
            {k: round(statistics.median(v), 3) for k, v in times.items()},
            flush=True,
        )
        Path(args.output).write_text(json.dumps(results, indent=2))
