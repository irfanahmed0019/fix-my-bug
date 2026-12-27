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

## Complete five-language GitHub CI run

[Run 52159757184](https://github.com/irfanahmed0019/fix-my-bug/actions/runs/52159757184) completed successfully on commit `544667aadfba295c8ff1d65d8772f55bb4e5f102`. Ubuntu 24.04.5 x86-64, GCC/G++ 13.3.0, Python 3.12.3, rustc 1.101.0, OpenJDK 17.0.21.1. Fresh source build with all five toolchains; **10/10 rows passed**. The independently calculated baseline and stress outputs were 425955 and 489188 respectively.

### Baseline (3,000 iterations, median ms)

| Pair | FMB build | Direct build | FMB run | Direct run | FMB total | Direct total |
|---|---:|---:|---:|---:|---:|---:|
| C | 10.76 | 24.29 | 0.54 | 0.57 | 11.31 | 24.86 |
| Python | 34.47 | 17.49 | 11.65 | 11.46 | 46.14 | 28.95 |
| Rust | 81.74 | 43.22 | 0.89 | 0.85 | 82.64 | 44.08 |
| Java | 349.34 | 310.22 | 33.23 | 34.25 | 382.24 | 336.98 |
| C++ | 70.88 | 33.04 | 0.60 | 0.56 | 71.52 | 33.65 |

### Stress (2,700,000 iterations, median ms)

| Pair | FMB build | Direct build | FMB run | Direct run | FMB total | Direct total |
|---|---:|---:|---:|---:|---:|---:|
| C | 10.99 | 23.88 | 9.31 | 9.60 | 20.27 | 33.64 |
| Python | 34.64 | 17.19 | 222.76 | 218.89 | 257.29 | 236.08 |
| Rust | 82.25 | 43.21 | 11.87 | 11.59 | 94.22 | 54.88 |
| Java | 350.05 | 299.84 | 44.14 | 46.36 | 394.36 | 343.52 |
| C++ | 71.81 | 32.29 | 9.58 | 9.49 | 81.38 | 41.78 |

[Relevant CI log excerpt](ci-ubuntu24-output.txt). The complete raw CSV and JSON are available as artifacts on the workflow run page. The CI totals reflect the median of paired total timings, not the sum of two independent medians.
