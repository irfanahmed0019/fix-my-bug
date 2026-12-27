"""Measure compilation and linking, excluding execution of the C program."""
from pathlib import Path
from statistics import median
from subprocess import run, DEVNULL
from tempfile import TemporaryDirectory
from time import perf_counter

compilers = {"FMB": ["target/release/fmb"], "GCC": ["gcc", "-O0"]}
with TemporaryDirectory() as folder:
    root = Path(folder)
    for n in (10, 1000):
        code = "int main(void){int x=0;\n" + "x=x+1;\n"*n + "return x%100;}"
        (root / f"add{n}.c").write_text(code)
    for source in [Path("examples/demo.c"), *sorted(root.glob("*.c"))]:
        timings = {name: [] for name in compilers}
        for trial in range(22):
            order = list(compilers)
            if trial % 2:
                order.reverse()
            for name in order:
                command = compilers[name] + [str(source), "-o", str(root/"program")]
                start = perf_counter()
                run(command, check=True, stdout=DEVNULL)
                elapsed = (perf_counter()-start)*1000
                (root/"program").unlink()
                if trial >= 2:
                    timings[name].append(elapsed)
        print(source.name, {k: round(median(v),2) for k,v in timings.items()}, "ms")
