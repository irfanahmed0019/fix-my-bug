# Five-language stress comparison

This independent benchmark compares FMB v0.8.0 with each language's direct toolchain:

- C: FMB native C vs GCC `-O0`
- Python: FMB Python vs CPython bytecode compilation and execution
- Rust: FMB Rust vs `rustc --edition=2021`
- Java: FMB Java vs javac + equivalent runnable JAR packaging, executed with `java -jar`
- C++: FMB C++ vs G++ C++17 with matching warning flags

The four non-C launchers invoke existing language toolchains. This tests end-to-end wrapper overhead, not a distinct FMB backend for those languages.

## Method

```bash
cargo build --release --offline --locked
python3 benchmarks/fmb_matrix.py --engine target/release/fmb --repeat 5 --out matrix-results
```

Every language performs the same deterministic bounded integer work. The baseline performs 3,000 inner iterations; the stress workload performs 2,700,000. Both run three outer rounds, each computing `state=(state+(i%97)*3+r)%1000003`. The expected outputs are independently computed: `425955` for baseline and `489188` for stress. Each pair must match expected stdout and return zero before timings are recorded. Five measured pairs per workload follow a discarded warmup for each tool; order alternates. Medians are computed separately, so median build + median runtime need not equal median total. Process startup, diagnostics, linking and packaging count in wall time. These are small workload-specific tests, not a general performance ranking.

## Independent Debian 13 run

Linux x86-64, Debian 13; GCC/G++ 14.2.0; Python 3.12.16; OpenJDK 21.0.13.1. FMB bundled v0.8.0 native executable. Five measured pairs after warmup.

Stress, median milliseconds:

| Language | FMB build | Direct build | FMB run | Direct run | FMB total | Direct total |
|---|---:|---:|---:|---:|---:|---:|
| C vs GCC | 155.51 | 372.88 | 81.60 | 69.84 | 268.11 | 430.67 |
| Python vs CPython | 232.67 | 87.09 | 759.88 | 842.03 | 992.55 | 923.59 |
| Rust vs rustc | — | — | — | — | — | — |
| Java vs javac + JAR | 3206.61 | 1723.66 | 318.40 | 215.72 | 3525.01 | 1991.65 |
| C++ vs G++ | 293.04 | 105.95 | 27.41 | 24.56 | 320.46 | 130.00 |

All four available languages matched the expected answer for both workloads (8/8 available rows). Rust was not executed on this host because rustc was not installed. The GitHub Actions matrix requires all ten rows to pass; see its artifact for the current complete five-language result.

The native C driver shortened the overall build/run cycle for this workload while GCC ran the generated program faster. FMB's adapters add overhead for diagnostics and orchestration rather than replacing the other compilers. CPU and shared compute load can affect these short timings.

Raw data: [CSV](debian13-raw.csv), [summary JSON](debian13-summary.json), and [terminal log](debian13-output.txt).
