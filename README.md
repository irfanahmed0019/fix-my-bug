# FixMyBug 0.9.0

One terminal workflow for five languages. These are single-file tools for Debian 13 on x86-64. Running a filename executes code on your machine. Use sources you trust.

## Faster runs

Use a recent Linux x86-64 computer with an executable /tmp and Python 3.10+. The included Debian build targets Debian 13 amd64. Run these commands from the extracted ZIP. After installing the Debian package, omit ./ and use your own file paths.

```sh
./fmbp --fast examples/demo.py
./fmbr --fast examples/demo.rs
./fmbj --fast examples/Demo.java
./fmbcpp --fast examples/demo.cpp
```

Repeat the same command. FMB always starts the program again. Python reuses the successful analysis and reads your script using the installed Python interpreter. Rust and C++ reuse the executable. Java reuses a JAR and starts a new JVM. To see a cache hit or miss, prefix a command with `FMB_CACHE_TRACE=1`. To force a normal fresh run, omit `--fast`. A normal run does not refresh cached entries.

- Ordinary runs defer Python imports. Basic Python scripts avoid the temporary bytecode file and run directly after analysis. G++ uses pipes. The Java compiler JVM uses an early compilation tier with a fallback for unsupported JVMs. Your Java program uses the normal JVM.
- Fast mode is opt-in for trusted, plain single-file exercises. For --safe, --audit, --check, --time, --timeout, --loop-limit, other checks, or saved outputs, omit --fast. Native C is unchanged apart from clearer correction labels.
- Entries live under `/tmp/fmb-<uid>-0.9.0` with private directory permissions. FMB retains up to 32 completed builds under normal sequential use. Delete that directory only when no FMB process is running to clear the cache. Use executable temporary storage. Programs are not sandboxed.
- FMB keys the cache by file name, working directory, source contents and metadata, environment and tool metadata. Rust and C++ also validate compiler-reported file metadata. Warnings are replayed on hits. Failed builds never populate the cache. Runtime errors use the diagnostic adapter on demand.
- Use the ordinary launcher for external Java classes, generated sources, compiler switches outside FMB, changing libraries, changed Rust toolchain selections, date/time macros, or projects that depend on directory searches. FMB cannot detect every change in implicit inputs. Avoid editing dependencies during a build. The script or program may read new input on every launch.
- For recognized typos, the CLI prints a suggestion followed by a Try line with corrected code. For errors with no reliable replacement, it gives guidance. FMB never edits the source.

### Verify the build

```sh
python3 tests/fast.py ./fmb
python3 bench_fast.py --binary ./fmb --repeat 7
```

The benchmark measures 900,000 arithmetic iterations per program. It verifies output, alternates the order, and reports median elapsed milliseconds. To compare an older version, add `--old /path/to/old/fmb`. Each round rewrites the source before the first fast command, then runs the unchanged file again. The optional --old flag measures the old launcher's normal workflow. The direct command compiles and runs or interprets the script. The direct_run column measures the already-built program or interpreter. Expect different numbers on other machines. See BENCHMARK.md and timings.json for this release's measurements.

## Live timer and bug lab

Run Fmbc --time lab/demo.c or python3 lab/timer.py --compare --repeat 3 from the source ZIP. The Debian package also provides fmb-time. See lab/README.md for the grading instructions and measurement limits. The timer expects noninteractive, single-file programs. Use --time alone with one source file.

## Quick start

If you installed the Debian package, copy the demos to a writable directory.

```sh
mkdir -p ~/fmb-practice
cp -rn /usr/share/doc/fmb-fixmybug/examples ~/fmb-practice/
cd ~/fmb-practice
Fmbc --doctor
Fmbc examples/demo.c
Fmbp examples/demo.py
Fmbr examples/demo.rs
Fmbj examples/Demo.java
Fmbcpp examples/demo.cpp
```

Each prints factorials ending with 6! = 720. Both Fmbp and fmbp work. The same capitalization choices apply to the other commands. The generic fmb command selects a language by extension. If an older Cargo installation shadows /usr/bin/fmb, use /usr/bin/fmb --version or install the source update below.

## Source ZIP

From the extracted FMB directory, run the prebuilt launchers directly, for example ./Fmbp examples/demo.py. Keep the binaries on a case-sensitive filesystem. If your extractor drops executable permissions, run chmod +x fmb fmbc fmbp fmbr fmbj fmbcpp Fmbc Fmbp Fmbr Fmbj Fmbcpp.

Install the language tools as needed. If rustc and cargo already work through rustup, keep them. Otherwise install the Debian rustc and cargo packages before rebuilding.

```sh
sudo apt install build-essential python3 default-jdk-headless
./Fmbc --doctor
cargo test --release --offline
cargo install --offline --path . --force
export PATH="$HOME/.cargo/bin:$PATH"
fmb --version
```

The last install command replaces earlier Cargo-installed commands of the same name. Debian-package users can skip Cargo installation. The source builds without external Rust crates. Run cargo run -- examples/demo.py to try the dispatcher from source. Rebuilding with Cargo updates target/release, not the bundled copies.

## Command reference

| Launcher | Inputs | Toolchain | --build output | -S output |
|---|---|---|---|---|
| Fmbc | .c | Native Rust-written FMB subset, optional GCC | Linux executable | x86-64 assembly |
| Fmbp | .py | CPython 3.10+ | .pyc | Python bytecode listing |
| Fmbr | .rs | rustc, edition 2021 | Linux executable | Assembly |
| Fmbj | .java | JDK, tested with OpenJDK 21 | .jar | javap bytecode listing |
| Fmbcpp | .cpp .cc .cxx .C | g++ C++17 | Linux executable | Assembly |

The new language adapters use Python 3.10+ standard-library code embedded in the Rust launcher. Their compilers, interpreters and runtime libraries must be installed on PATH. Native C runs without Python. Java can also use javac and javap modules exposed by the java executable. Use a single entry class matching the file name with public static void main(String[] args). A JAR still requires Java. Use a matching Python version for .pyc. These launchers do not resolve Cargo crates, Gradle, Maven, pip dependencies or multi-file builds.

| Flag | Behaviour |
|---|---|
| filename only | Build and run. Temporary build products are cleaned up. |
| --check | Compile or analyze without launching main. Python checks syntax with extra name hints. Dynamic errors may appear only when run. |
| --tokens | Display teaching tokens. Rust, Java and C++ use an approximate scanner, not their full compiler token streams. |
| --build | Save beside the source. Refuse to overwrite an existing path. |
| -o PATH | Set a new output path. Add --run to execute as well. |
| -S | Write assembly or disassembly. Use -o to avoid collisions between same-stem files. |
| --audit | Additional toolchain checks and diagnostics. C runs GCC checks before native processing. |
| --safe | Enable the protections below. |
| --timeout 5 | Stop a run after five seconds, including time waiting for input. Build time is separate. |
| --loop-limit 50 | Add loop guards for supported loops. Zero disables the guard. |
| --count 5 --pass-mark 40 | Hint about expected iteration counts and inclusive passing grades in recognizable classroom patterns. |
| --gcc | C-only compatibility mode. Bypasses native FMB protections. |
| --doctor | Check tools available on PATH. |
| --help and --version | Print usage or release number. |

## Practice with errors

```sh
Fmbc --check examples/typo.c
Fmbp examples/errors/typo.py
Fmbr --check examples/errors/typo.rs
Fmbj --check examples/errors/Typo.java
Fmbcpp --check examples/errors/typo.cpp
```

The examples deliberately spell total as totla. Look for the suggested corrected line. Warnings are advisory and can miss issues or flag intentional code. FMB may include the language's own runtime trace. Set NO_COLOR=1 to disable FMB styling. For the native C grammar and ownership examples see C-GUIDE.md.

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

## Safety and limits

| Mode | What --safe actually enables |
|---|---|
| Native C | FMB ownership transfers, lexical borrowing and lifetime restrictions in the supported integer-buffer subset |
| Python | Interpreter development mode when running through FMB |
| Rust | Forbid unsafe code in the input crate and enable overflow checks, alongside standard Rust borrowing rules |
| Java | Assertions and JVM verification when running through FMB |
| C++ | libstdc++ assertions, AddressSanitizer and UndefinedBehaviorSanitizer. The runner defaults to ASAN_OPTIONS=detect_leaks=0 for compatibility. Override it with detect_leaks=1 where supported. |

These checks do not sandbox code. --check does not execute the target program, but compilation itself should only be used on trusted sources. Java and Python runtime options are not recorded in saved artifacts. Use java -ea -Xverify:all -jar practice.jar or python3 -X dev practice.pyc when running them separately.

Native C defaults to one million entries per loop activation. The four new languages enable iteration guards only with an explicit positive --loop-limit. They transform temporary copies or the Python AST and count entries per loop site across repeated visits, including outer-loop repeats. C++ counters are per thread. Python comprehensions, macros, unbraced bodies and complex loop headers may be unsupported or missed. Java and Python exceptions can be caught by the program. Rust modules and source-relative resources may need their original paths. Prefer --timeout for complex programs. Timers and guards are learning aids, not resource isolation.

The same short flags work across languages, but the available hints depend on the source structure. Rules based on names and loop shapes cannot infer intent. Use the language's normal project tooling for production builds.
