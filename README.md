# FixMyBug · FMB 0.8.0

[![build-and-test](https://github.com/irfanahmed0019/fix-my-bug/actions/workflows/ci.yml/badge.svg)](https://github.com/irfanahmed0019/fix-my-bug/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

**A Rust-powered teaching compiler that turns confusing errors into clear next steps.**

FMB began as a small C compiler to help beginners answer three questions: **What went wrong? Why did it happen? How can I fix it?** Its native C backend emits x86-64 assembly with beginner-focused diagnostics; a unified command-line workflow also supports single-file Python, Rust, Java and C++ through their existing toolchains.

[Quick start](#quick-start) · [See a real diagnostic](#what-an-error-looks-like) · [Architecture](#how-the-native-c-path-works) · [Benchmark](#benchmark) · [Windows Studio preview](#windows-studio-preview)

![FixMyBug helps beginners understand an unknown variable and preview the suggested correction.](docs/illustrations/fmb-intro.webp)

*Illustration based on the real `examples/typo.c` diagnostic; not a live terminal screenshot.*

## Try it in two commands

With Rust/Cargo and the system C toolchain installed, from the extracted project directory:

```sh
cargo build --release --offline --locked
./target/release/fmb examples/demo.c
```

Expected ending: `6! = 720`. See [Build from source](#build-from-source) for all prerequisites. Native C supports a teaching subset, not complete C. Use only trusted source files; this compiler is not a sandbox.

## What it is

- **Native C front end** written in Rust. Lexer, parser, logic checks, diagnostics, and an x86-64 code generator that assembles and links with `as` and `ld`. No GCC needed for the default C path.
- **Beginner diagnostics.** Errors name the likely typo, the scope, the lifetime problem, or the wrong loop shape, with a suggested corrected line instead of a raw compiler dump.
- **Optional ownership rules for C.** `--safe` adds moves, lexical borrowing, exclusivity and lifetime restrictions inside the supported integer-buffer subset, so a first-year student meets the rules before meeting Rust.
- **Five launchers.** `Fmbc` (C), `Fmbp` (Python), `Fmbr` (Rust), `Fmbj` (Java), `Fmbcpp` (C++). Lowercase aliases (`fmbc`, `fmbp`, …) do the same thing. The generic `fmb` picks a language from the file extension.
- **Practice lab.** Planted-bug exercises in all five languages, graded by `lab/test.py`, with a live timer for classroom use.
- **GCC race.** `fmb_race.py` builds and runs the same C file with GCC and with FMB, checks that both print the same thing, and reports the timing.

## What an error looks like

`Fmbc --check examples/typo.c`, where line 5 spells `total` as `totla`:

```text
  ========== FMB ERROR ==========

  Module      : Compiler
  Message     : Unknown name 'totla'

  Explanation : No variable with that name is available here.

  Suggestion  : Did you mean 'total'?

                printf("%d",total);

  ===============================

  --> examples/typo.c:5:17
      |
    5 |     printf("%d",totla);
      |                 ^^^^^
```

`Fmbc --check examples/broken.c`, where line 2 has no semicolon:

```text
  Message     : Missing ';'
  Explanation : C needs a semicolon to mark the end of this statement.
  Suggestion  : Add ';' at the caret below.
```

Logic warnings for common beginner patterns in loops, totals, averages and comparisons are heuristics. They can be wrong, and they are advisory only.

## How the native C path works

![FMB compilation pipeline: C source, lexer, parser and checks, x86-64 assembly, GNU as and ld, executable.](docs/illustrations/fmb-pipeline.webp)

```text
C source
  -> file and option validation
  -> lexer
  -> parser with scoped names and memory checks
  -> x86-64 assembly emission
  -> GNU assembler and linker (libc)
  -> executable, or diagnostics
```

FMB emits assembly while it parses statements. There is no separate AST, intermediate representation or optimisation pipeline in this version, and native mode never silently falls back to GCC.

| File | Responsibility |
|---|---|
| `src/lexer.rs` | Tokenisation |
| `src/compiler.rs` | Parsing, semantic checks and native assembly emission |
| `src/backend.rs` | Assembly, linking, executable lifecycle, GCC mode |
| `src/diagnostics.rs` | Errors, warnings and correction suggestions |
| `src/logic.rs` | Classroom logic heuristics |
| `src/memory.rs`, `src/safety.rs` | Buffer ownership, cleanup and borrowing checks |
| `src/languages.rs`, `src/runner.py` | Unified dispatch and the non-C adapters |
| `src/timer.py` | The live timer |

## What the native C mode does not do

All of the following were checked against this build:

- One `int main()` or `int main(void)` per file. A second, user-defined function is rejected with `Expected 'main' here`.
- Integers only. A `float` is rejected with `Unsupported character ... Use integer expressions and ASCII names`.
- `#include <stdio.h>` and `<stdlib.h>` only. Any other directive, `#define` included, gets `Use stdio.h or stdlib.h ... Remove other directives`.
- No `scanf`. It is rejected as `Unknown name 'scanf'`, because input handling is not part of the subset.
- No unrestricted pointers, stack arrays, structs or the rest of the C standard. The `--safe` ownership rules cover a restricted integer-buffer subset only.
- `--safe`, the runtime guards and the lexical borrowing checks are teaching aids, not a memory-safety sandbox. They do not isolate or contain untrusted code.
- The bundled launchers in the ZIP target x86-64 Debian 13; the Debian package requires glibc 2.39 or later. On older glibc they do not start; build from source there.

## Screenshots

These are the real terminal sessions from this build, rendered as images. They are terminal output, not screenshots of a desktop app.

Build and test run (Ubuntu 22.04, Rust 1.101, GCC 11.4, OpenJDK 11):

![cargo build and cargo test](docs/screenshots/build.png)

The same program in all five languages (`examples/demo.c`, `demo.py`, `demo.rs`, `Demo.java`, `demo.cpp`):

![five language demos](docs/screenshots/run.png)

GCC `-O0` against native FMB on `examples/demo.c`, 10 measured trials plus a warmup:

![GCC vs FMB race](docs/screenshots/bench.png)

## Benchmark

Both programs run once per pair, alternating order, and the race aborts unless stdout and the exit code match exactly.

Command that produced these numbers, from the repository root with `fmbc` on `PATH`:

```sh
python3 fmb_race.py examples/demo.c -n 10
```

| Measure | GCC `-O0` | FMB | Faster |
|---|---|---|---|
| Build | 19.954 ms | 10.565 ms | FMB 1.89x |
| Execution | 1.468 ms | 1.452 ms | close (<5%) |
| Build + run | 21.420 ms | 12.057 ms | FMB 1.78x |

Medians over 10 trials, on x86-64 Ubuntu 22.04 with GCC 11.4.0 and Rust 1.101.0. A previous run of the same command on the same machine gave 1.70x on build and 1.62x on build + run, so treat the ratio as roughly 1.6x to 1.9x, not a fixed figure.

What the numbers mean: the time is dominated by process startup and the compiler driver, not by the factorial loop. GCC's driver does more work before `main` runs, and FMB's C path goes straight to assembly, so FMB finishes the whole build-and-run cycle sooner. Once both programs are running, execution time is the same within noise. The 5% close-call rule in the script is a display heuristic, not a statistical test.

## Five-language stress matrix

In [GitHub Actions run 52159757184](https://github.com/irfanahmed0019/fix-my-bug/actions/runs/52159757184), **all 10 baseline and stress rows passed**, including Rust. All languages performed the same bounded 2.7-million-iteration integer workload and returned the independently calculated expected answer `489188`. Five measured pairs after a warm-up, alternating tool order, median milliseconds below. Host: Ubuntu 24.04 x86-64, GCC/G++ 13.3, Python 3.12.3, rustc 1.101, OpenJDK 17.

| Pair | FMB build | Direct build | FMB run | Direct run | FMB total | Direct total |
|---|---:|---:|---:|---:|---:|---:|
| C | 10.99 | 23.88 | 9.31 | 9.60 | 20.27 | 33.64 |
| Python | 34.64 | 17.19 | 222.76 | 218.89 | 257.29 | 236.08 |
| Rust | 82.25 | 43.21 | 11.87 | 11.59 | 94.22 | 54.88 |
| Java | 350.05 | 299.84 | 44.14 | 46.36 | 394.36 | 343.52 |
| C++ | 71.81 | 32.29 | 9.58 | 9.49 | 81.38 | 41.78 |

The direct baselines are GCC -O0 for C, CPython bytecode, rustc edition 2021, javac + runnable JAR, and G++17. Native FMB C was faster to build on this workload; the four adapters invoke existing language toolchains and generally add wrapper overhead. This is a specific workload comparison, not a general speed ranking. See the [method, raw measurements and independent Debian run](benchmarks/STRESS.md).

```bash
python3 benchmarks/fmb_matrix.py --engine target/release/fmb --repeat 5 --out matrix-results
```

## Build from source

Needs Rust and Cargo (1.75 or newer; the code is edition 2021 and uses no external crates), `build-essential`/`binutils` for `as` and `ld`, Python 3.10+ for the Python adapter and the lab, and a JDK for the Java adapter.

```sh
sudo apt install build-essential binutils python3 default-jdk-headless
cargo build --release --offline
cargo test --release --offline
./target/release/fmb --version      # FMB 0.8.0
./target/release/Fmbc --doctor      # what is on PATH right now
```

The source builds with no network access: `Cargo.toml` has no dependencies and `Cargo.lock` pins nothing but the crate itself, so `--offline` is enough. `./package.sh` builds the release ZIP and the Debian package from a tested tree.

To use the launchers from anywhere, either add `target/release` to `PATH` or install them:

```sh
cargo install --offline --path . --force
export PATH="$HOME/.cargo/bin:$PATH"
```

`cargo install` replaces earlier Cargo-installed commands of the same name. If an older Cargo install shadows `/usr/bin/fmb`, check with `/usr/bin/fmb --version`.

## Quick start

```sh
mkdir -p ~/fmb-practice
cp -rn examples ~/fmb-practice/
cd ~/fmb-practice

Fmbc examples/demo.c        # native C
Fmbp examples/demo.py       # Python
Fmbr examples/demo.rs       # Rust
Fmbj examples/Demo.java     # Java
Fmbcpp examples/demo.cpp    # C++
```

Each prints factorials ending with `6! = 720`.

From the extracted source ZIP you can also run the bundled launchers directly, for example `./Fmbp examples/demo.py`. They are built for Debian 13 (glibc 2.39); on an older glibc they fail with a `GLIBC_2.39 not found` error, so build from source there. Keep them on a case-sensitive filesystem, and run `chmod +x fmb fmbc fmbp fmbr fmbj fmbcpp Fmbc Fmbp Fmbr Fmbj Fmbcpp` if your extractor drops permissions.

If you installed the Debian package, the demos live in `/usr/share/doc/fmb-fixmybug/examples`, which is read-only, hence the copy step above.

## Command reference

| Launcher | Inputs | Toolchain | `--build` output | `-S` output |
|---|---|---|---|---|
| Fmbc | `.c` | Native Rust-written FMB subset, optional GCC | Linux executable | x86-64 assembly |
| Fmbp | `.py` | CPython 3.10+ | `.pyc` | Python bytecode listing |
| Fmbr | `.rs` | `rustc`, edition 2021 | Linux executable | assembly |
| Fmbj | `.java` | JDK, tested with OpenJDK 21 | `.jar` | `javap` bytecode listing |
| Fmbcpp | `.cpp` `.cc` `.cxx` `.C` | `g++`, C++17 | Linux executable | assembly |

The Python, Rust, Java and C++ adapters are Python 3.10+ standard-library code embedded in the Rust launcher; their compilers, interpreters and runtime libraries must be on `PATH`. Native C runs without Python. Java also works through the `javac` and `javap` modules of the `java` executable; use a single entry class matching the file name with `public static void main(String[] args)`. A `.jar` still needs Java to run. Use a matching Python version for `.pyc`. None of the launchers resolve Cargo crates, Gradle, Maven, pip dependencies or multi-file builds.

| Flag | Behaviour |
|---|---|
| filename only | Build and run. Temporary build products are cleaned up. |
| `--check` | Compile or analyse without launching `main`. Python checks syntax with extra name hints; dynamic errors appear only when run. |
| `--tokens` | Show teaching tokens. Rust, Java and C++ use an approximate scanner, not their full compiler token streams. |
| `--build` | Save the artifact beside the source. Refuses to overwrite an existing path. |
| `-o PATH` | Set a new output path. Add `--run` to execute as well. |
| `-S` | Write assembly or disassembly. Use `-o` to avoid collisions between same-stem files. |
| `--audit` | Extra toolchain checks and diagnostics. C runs GCC checks before native processing. |
| `--safe` | Enable the protections listed below. |
| `--timeout 5` | Stop a run after five seconds, including time waiting for input. Build time is separate. |
| `--time` | Time a single noninteractive program. |
| `--loop-limit 50` | Add loop guards for supported loops. Zero disables the guard. |
| `--count 5 --pass-mark 40` | Hint about expected iteration counts and inclusive passing grades in recognisable classroom patterns. |
| `--gcc` | C-only compatibility mode. Bypasses the native FMB protections. |
| `--doctor` | Check which tools are available on `PATH`. |
| `--help`, `--version` | Print usage or the release number. |

## Practice with errors

```sh
Fmbc --check examples/typo.c
Fmbp examples/errors/typo.py
Fmbr --check examples/errors/typo.rs
Fmbj --check examples/errors/Typo.java
Fmbcpp --check examples/errors/typo.cpp
```

The examples deliberately spell `total` as `totla`. Look for the suggested corrected line. Warnings are advisory and can miss issues or flag intentional code. FMB may also include the language's own runtime trace. Set `NO_COLOR=1` to turn off FMB styling. For the native C grammar and ownership examples, see [C-GUIDE.md](C-GUIDE.md).

## Build, save and run

```sh
Fmbp --build examples/demo.py -o practice.pyc
python3 practice.pyc
Fmbj --build examples/Demo.java -o practice.jar
java -jar practice.jar
Fmbr --build examples/demo.rs -o rust-demo
./rust-demo
Fmbcpp --safe --run examples/demo.cpp
Fmbc --safe examples/safe.c
```

## The lab

`lab/` holds three planted-bug exercises (Grades, Checkout, Port) in all five languages, each with a buggy version, a fixed version, expected output and notes for the teacher.

```sh
python3 lab/test.py --verify-pack   # 30/30 checks pass on this tree
python3 lab/timer.py --compare --repeat 3
```

`lab/test.py` proves every bug still reproduces and every fix still passes. `lab/timer.py` is the classroom timer; `Fmbc --time lab/demo.c` is the same thing for one file. The timer expects noninteractive, single-file programs.

## Safety and limits

| Mode | What `--safe` actually enables |
|---|---|
| Native C | FMB ownership transfers, lexical borrowing and lifetime restrictions in the supported integer-buffer subset |
| Python | Interpreter development mode when running through FMB |
| Rust | `forbid(unsafe_code)` in the input crate and overflow checks, alongside standard Rust borrowing rules |
| Java | Assertions and JVM verification when running through FMB |
| C++ | libstdc++ assertions, AddressSanitizer and UndefinedBehaviorSanitizer. The runner defaults to `ASAN_OPTIONS=detect_leaks=0`; override with `detect_leaks=1` where supported |

These checks do not sandbox code. `--check` does not execute the target program, but compilation itself should only be used on trusted sources. Java and Python runtime options are not recorded in saved artifacts; run `java -ea -Xverify:all -jar practice.jar` or `python3 -X dev practice.pyc` if you need them separately.

Native C defaults to one million entries per loop activation. The four other languages enable iteration guards only with an explicit positive `--loop-limit`; they transform temporary copies or the Python AST and count entries per loop site across repeated visits, including outer-loop repeats. C++ counters are per thread. Python comprehensions, macros, unbraced bodies and complex loop headers may be unsupported or missed. Java and Python exceptions can be caught by the program. Rust modules and source-relative resources may need their original paths. Prefer `--timeout` for complex programs. Timers and guards are learning aids, not resource isolation.

The same short flags work across languages, but the available hints depend on the source structure. Rules based on names and loop shapes cannot infer intent. Use the language's normal project tooling for production builds.

## Continuous integration

`.github/workflows/ci.yml` runs on every push and pull request:

1. installs `build-essential`, `binutils`, Python 3, a JDK and the Rust toolchain,
2. `cargo build --release --offline --locked`,
3. `cargo test --release --offline --locked` (unit tests plus the C, diagnostics, language-matrix, logic, ownership and safety suites),
4. runs one demo per launcher and checks it prints `6! = 720`,
5. runs `python3 lab/test.py --verify-pack`.

A second job runs `fmb_race.py` against GCC and prints the timings. It fails only if the two programs disagree on output or exit code, so timing noise never breaks the build.

## Verified on this build

Run on x86-64 Ubuntu 22.04 with Rust 1.101.0, GCC 11.4.0, Python 3.10.12 and OpenJDK 11.0.30:

- `cargo build --release` succeeds in about 2 seconds from clean.
- `cargo test --release` passes all 28 tests across 6 test targets.
- All five launchers print the same factorials for their demos, including the Rust adapter.
- `python3 lab/test.py --verify-pack` reports 30/30 checks passed.
- The GitHub Actions workflow `build-and-test` (run [52157730038](https://github.com/irfanahmed0019/fix-my-bug/actions/runs/52157730038)) passed on Ubuntu 24.04: build, all tests, one demo per launcher, the deliberate-error check, the 30/30 lab pack, and the GCC-vs-FMB race with matching outputs and exit codes.
- `fmb_race.py` confirms identical stdout and exit codes for GCC and FMB, and reports the numbers above.

The Ubuntu source build did not use the bundled Debian 13 binaries because its glibc is older, and CI does not exercise those prebuilt binaries either: it builds from source on Ubuntu 24.04.

## Windows Studio preview 0.3

[Download FMB Studio for Windows (0.3)](extras/FMB-Studio-Windows-Preview-0.3.zip). The companion editor provides a compact IDE workbench with file navigation, syntax highlighting, one-click Run, Check, Tokens, Stop, a docked output pane and an optional ChatGPT prompt preview. Source code and diagnostics are never uploaded automatically.

On Windows, install Python 3.10+ and Debian 13 WSL, extract the archive, and double-click `Start-FMB-Studio.cmd`. The genuine Linux-native FMB compiler runs inside WSL. It is not a native Windows compiler or a signed Windows executable.

Preview 0.3 includes the Astra-designed interface, clearer loader and missing-tool diagnostics, language/filename synchronization, safer HTTP and runtime handling, and MIT licensing. **39 Linux integration tests and mocked JavaScript editor checks passed.** Actual Windows/WSL and the latest browser layout still require on-device verification. Standard input works where the selected backend supports it; native FMB C does not support `scanf` (use GCC compatibility mode). The archive contains setup instructions, source, tests and logs.

## Repository layout

```
src/            lexer, parser, compiler, diagnostics, safety, memory, logic, language adapters
launchers/      the ten launcher entry points: five languages, upper- and lower-case (fmb itself is built from src/main.rs)
tests/          cargo integration suites (cli, diagnostics, languages, logic, ownership, safe)
examples/       demo and teaching programs for each language, including deliberate errors
lab/            planted-bug exercises, grader and timer
fmb_race.py     GCC vs FMB benchmark
benchmark.py    in-repo micro-benchmarks
package.sh      builds the source ZIP and the .deb
C-GUIDE.md      the native C grammar and ownership guide
```

## Version

0.8.0. Adds the five-language workflow, the live timer and the practice lab on top of the earlier native C compiler (0.6 results are still in `results-v0.6.txt`).

## License

Released under the [MIT License](LICENSE).
