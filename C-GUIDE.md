# FMB • FixMyBug 0.8.0 • C guide

A small teaching compiler for Debian 13 x86-64. Rust implements the lexer, recursive descent parser, scoped name checks and x86-64 assembly emitter. No external crates. On Debian x86-64, GNU as and ld assemble and link directly with libc. The cc driver is a fallback if startup files are missing. Native mode never silently switches to GCC.

## 0.6 • Ownership and borrowing

From this folder on Debian x86-64, install build-essential and use the included binary or build from source. To replace an earlier installation, run cargo install --offline --path . --force and verify with fmb --version.

```sh
./fmb --safe examples/safe.c
./fmb --safe --check examples/moved.c
./fmb --safe --check examples/borrow.c
./fmb --safe --check examples/lifetime.c
```

The first program prints Before: 80 and After: 90. The remaining examples deliberately fail. Fix moved.c by reading through current. In borrow.c place the view and its reads in a smaller block before changing score. In lifetime.c put age, view and the read in the same block, declaring age first.

| Native safe syntax | Effect |
|---|---|
| int *q = p; | Transfer a live heap allocation to q in the same block. No data copy. |
| const int *r = q; | Share read access to the entire buffer. |
| int *w = &*q; | Borrow the buffer exclusively, including checked indexing. |
| const int *r = &x; | Read a local integer through *r. |
| int *w = &x; | Temporarily give w exclusive access to a local integer. |

These are FMB rules. In standard C an assignment copies a pointer. Plain FMB keeps its previous native subset. --safe --audit adds a GCC syntax check. --gcc cannot be combined with --safe.

Borrowing lasts until the closing brace, even after the last use. A shared borrow allows owner reads and prevents writes, moves and release. An exclusive borrow blocks direct owner access. Place temporary views inside braces to end a borrow. Only the owner can free a heap allocation. An uninitialized const int pointer can be bound once in its declaring block to an earlier declaration. Binding it across blocks is rejected conservatively.

The parser tracks active declarations, with one storage slot per allocation site. A move changes the active owner without allocating another buffer. Views refer to their root variable by index, so name shadowing cannot redirect them. See src/safety.rs, src/memory.rs and tests/safe.rs.

This is a teaching subset, not a formal memory guarantee. It has no general alias analysis, reborrowing, nonlexical lifetimes, function-level borrowing, unrestricted pointer arithmetic or cross-block moves. Safe mode does not prevent signed arithmetic overflow or sandbox programs. Use only trusted inputs.

## Try it from this directory

```sh
sudo apt install build-essential
chmod +x fmb
./fmb examples/demo.c
./fmb --check examples/broken.c
./fmb --tokens examples/demo.c
./fmb -S examples/demo.c
```

The factorial demo ends with 6! = 720. The broken example deliberately fails. Add a semicolon after 20 and check again. Diagnostics stop at the first error. Tokens print each lexeme and its category. -S writes assembly. Plain ./fmb hello.c compiles and runs in one step. ./fmb --build hello.c saves ./hello without running. -o alone also selects build only. Existing outputs are protected. --run without -o uses a temporary executable that is removed after execution. Use -o with a fresh filename. Only run trusted programs. --run returns the program exit code.

## Build and verify with stable Rust and Cargo

```sh
cargo build --release --offline
cargo test --release --offline
python3 benchmark.py
cargo install --path . --offline
```

The build produces target/release/fmb. C tests require GCC and GNU timeout. The full suite also requires the language tools listed in README.md. Benchmark reports median wall time over 20 measured processes per command after two warmups including startup. It measures three small workloads and says nothing about generated program speed.

## Supported subset

One int main() or int main(void). Decimal signed 32-bit arithmetic, parentheses, comparison, short-circuit logic, unary + - !, scoped int variables (one per declaration), assignments and standalone postfix ++ or --, if/else, for, while, break, continue, return, comments. printf accepts a literal with up to five %d conversions and %% escapes. Optional stdio.h or stdlib.h include is recognized directly.

No general preprocessor, other functions, stack arrays, general pointers, floats or scanf. Simple immediate arithmetic is optimized during emission. Locals default to zero as a teaching extension. Avoid signed overflow, division by zero and uninitialized reads. Only the runtime checks described below are provided. Nesting is limited. This is a subset checker and can accept some invalid standard C or give generic syntax errors for unsupported features.

## Read the source

Start with src/lexer.rs, then program, block, statement, expression in src/compiler.rs. Follow the output path in src/backend.rs and error messages in src/diagnostics.rs. The parser emits instructions directly as it checks each statement. Integer results use eax, intermediate values use the stack and variables use frame offsets. Inspect -S output alongside the demo to see how loops become labels and jumps.

## Updating a previous installation

Run cargo install --path . --force from the extracted project. If Bash cannot find fmb, use ~/.cargo/bin/fmb or add ~/.cargo/bin to PATH. During development, cargo run -- --run examples/demo.c runs the current Rust source. The bundled ./fmb stays unchanged when you edit the source.

## Learning diagnostics

Run these from the FMB directory.

```sh
./fmb --check examples/warnings.c
./fmb --run --loop-limit 5 examples/warnings.c
./fmb --check examples/typo.c
./fmb --run examples/divide.c
```

Warnings go to stderr and allow compilation to continue. W001 means no expression reads that declaration. Assignments and standalone increments do not count as using a value. The analysis follows block scope, but does not determine which branches run. W002 flags simple always-true conditions and conditions whose variables are never updated when no break or return appears in the body. A loop that never starts may still trigger this warning. More complex infinite loops can escape the warning.

Try fixing warnings.c by removing age and adding i++ inside the loop. Check the file again. For typo.c change totla to total. For divide.c check people before dividing.

The generated program stops with exit code 101 on division or remainder by zero, signed division overflow, or a loop exceeding its budget. Each loop gets 1,000,000 body entries by default, reset each time control enters the loop from outside. This guard can stop legitimate long loops and adds runtime overhead. Set --loop-limit 5000000 at compilation to allow more, or --loop-limit 0 to disable the loop guard. Avoid disabling it for the broken example. This is neither a timeout nor a sandbox.

Diagnostics embed the source filename and line number in executables with runtime guards. Consider this before sharing a binary. Warnings use terminal color unless NO_COLOR is set.

## Correction previews

Run ./fmb --check examples/typo.c to see the corrected printf line. FMB suggests a nearby visible variable when the match is unique. It also recognizes common one-edit misspellings of printf. Only the highlighted token is replaced in the preview. Your file stays unchanged.

Warnings and runtime panics use two lines each. Prefix a local name with an underscore to silence W001 for that variable. For example, change int total = 5 to int _total = 5 and update any references. FMB never edits the source automatically.


## 0.4 logic and compatibility

Run from the extracted FMB directory.

```sh
./fmb --check examples/logic.c
./fmb --check --count 5 --pass-mark 40 examples/logic.c
./fmb --count 5 --pass-mark 40 examples/fixed.c
./fmb --audit --check examples/demo.c
./fmb --gcc examples/compat.c
./fmb --gcc --build examples/compat.c -o length
```

Native mode adds two-line teaching hints. W003 checks simple sum/total/accumulator replacements inside recognized loops. W004 checks reversed comparisons updating named extrema. W005 checks zero-based minima. W006 checks simple ascending for headers. W007 checks a strict pass comparison against --pass-mark. W008 checks an average divisor against --count. W009 checks addition of passed students in a failed-count printout.

These are token patterns for introductory programs. They assume common English variable names, simple braced loops, particular expression shapes and printf labels. They can miss bugs or warn on intentional code. Count applies to every recognized loop and average. Use it only when they share one target. The checks do not prove correctness or change your code.

--audit asks gcc -fsyntax-only to check the file before native analysis. GCC errors stop the build and its warnings appear separately from the FMB count. --gcc delegates a single C file to the installed GCC with -std=c17 -Wall -Wextra -Wpedantic -Wshadow -Wconversion -Wformat=2 and links libm. It supports --check, --build, --run, -S and -o. Use --check first on unfamiliar files. GCC mode has no native loop guards, arithmetic traps or FMB logic checks. It is not a general GCC command-line replacement. Use gcc directly for multi-file builds and extra flags.

References
- https://gcc.gnu.org/onlinedocs/gcc/Warning-Options.html
- https://gcc.gnu.org/onlinedocs/gcc/C-Dialect-Options.html

## 0.5 • Owned integer buffers

Run these commands from the extracted FMB directory. The last two demonstrate intentional failures.

```sh
./fmb examples/owned.c
./fmb --check examples/released.c
./fmb examples/bounds.c
```

Declare an owner inside a braced block with int *p = calloc(n, sizeof(int)) or int *p = malloc(sizeof(int)). Both start with zero values in native FMB. Standard C malloc leaves the bytes uninitialized. Use *p or p[index] for a read or assignment. Buffer lengths must be positive. A negative or too-large index, allocation failure or nonpositive length causes a runtime panic with exit status 101.

Each declaration owns its allocation. Native FMB emits cleanup at scope exit, break, continue, return and FMB panic. Explicit free(p) is optional and allowed as a standalone statement in the declaring block. A second free or a later access in that block is rejected. Avoid pointer aliases, pointer arithmetic, pointer reassignment, passing ownership to another function and conditional free. The compiler rejects unsupported forms. Use --safe for the restricted borrowing rules above. Automatic cleanup is specific to the native backend. GCC mode has ordinary C semantics. Never run intentionally unsafe examples with --gcc.

Read src/memory.rs for allocation and bounds checks. src/compiler.rs emits control flow and cleanup. The test in tests/ownership.rs uses linker wrappers to count calls to calloc and free on fifteen paths, including a simulated allocation failure. Run cargo test --offline --release.

### Timings

After cargo build --release, run python3 compare.py. results-v0.6.txt contains the earlier v0.6 reference run comparing --safe with GCC -O0 and -O2. The safe example has different pointer semantics under GCC and relies on process exit to reclaim its allocation there. Times include process startup, with assembly and linking in the build measurement. Each cell is the median of 21 timed trials following three warmups, rotating compiler order and comparing stdout. The speed example uses 900,000 iterations. FMB includes runtime guards. GCC processes real headers and supports a much larger language. These small benchmarks cannot predict general performance.
