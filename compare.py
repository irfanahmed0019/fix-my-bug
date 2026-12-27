"""Median process time in ms. Alternate compiler order. Verify stdout on every run."""
from pathlib import Path
from statistics import median
from subprocess import run, DEVNULL, PIPE
from tempfile import TemporaryDirectory
from time import perf_counter

tools = [["target/release/fmb","--safe"], ["gcc", "-O0"], ["gcc", "-O2"]]
print("milliseconds            FMB-safe    GCC-O0    GCC-O2")
with TemporaryDirectory() as folder:
    for example in ("demo", "fixed", "speed", "safe"):
        source = f"examples/{example}.c"
        builds = [[] for tool in tools]
        runs = [[] for tool in tools]
        reference = None
        for trial in range(24):
            for i in [(trial+j)%3 for j in range(3)]:
                path = Path(folder)/"program"
                args = tools[i]+[source,"-o",str(path)]
                start = perf_counter()
                run(args,check=True,stdout=DEVNULL)
                built = perf_counter()
                output = run([path],check=True,stdout=PIPE).stdout
                finished = perf_counter()
                if reference is None:
                    reference = output
                assert output == reference
                if trial >= 3:
                    builds[i].append((built-start)*1000)
                    runs[i].append((finished-built)*1000)
                path.unlink()
        for stage,data in (("build",builds),("run",runs)):
            print(f"{example+' '+stage:18}",*(f"{median(t):9.3f}" for t in data))
