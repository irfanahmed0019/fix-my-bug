# FMB 0.8 • Five-language practice lab

Run these commands from the folder containing this file. You need FMB 0.8 and the tools that Fmbc --doctor lists. If you installed the Debian package, the full lab is also available in /usr/share/fmb/lab. Work in an extracted copy so you can edit the problems.

## Start with matching demos

```sh
Fmbc --doctor
Fmbc --time demo.c
Fmbp --time demo.py
Fmbr --time demo.rs
Fmbj --time demo.java
Fmbcpp --time demo.cpp
```

Each program prints six factorials ending in 6! = 720. For error messages, try Fmbc Errors/typo.c, Fmbp Errors/typo.py, Fmbr Errors/typo.rs, Fmbj Errors/Typo.java or Fmbcpp Errors/typo.cpp. Compare the spelling of the variable at its declaration and where it is printed. The Python spelling error happens during execution.

## Measure build and execution separately

```sh
python3 timer.py
python3 timer.py demo.rs --build-only
python3 timer.py --compare --repeat 5 --csv results.csv
```

In a terminal the clock refreshes about every 25 ms. Short builds may show only the final reading. The two stages use fresh processes and a monotonic timer. Program output is displayed after each program finishes. The timer closes stdin and expects a zero exit code. Use trusted, noninteractive programs only. The default limit is 90 seconds for building and 10 seconds for execution. Use --timeout to adjust execution. A timeout is not a security sandbox.

Build time includes launching the driver, diagnostics, compilation and linking or packaging. Execution includes runtime startup and program exit. Python builds bytecode, so its build time differs from a normal interpreter launch. Java builds a JAR through FMB and classes directly through javac. The comparison uses GCC -O0, G++17, rustc edition 2021, CPython py_compile and javac. Compilation and execution are separate and neither result predicts performance on other hardware. Comparisons alternate order, verify matching stdout and report medians. The CSV must be a new path. Timings include the first trial. Compiled files are temporary.

## Fix a program

| Task | Mistakes per file | Focus |
|---|---:|---|
| Grades | 10 | Thresholds, loop bounds, totals, streaks and averages |
| Checkout | 8 | Discounts, rounding, shipping and taxes |
| Port | 8 | Cargo queues, service capacity and closures |

Each folder has TASK.md, bugs, fixed, and expected.txt. The same exercises are available for C, Python, Rust, Java and C++. Multiple mistakes can hide each other. Read the requirements, edit a copy of a buggy program and compare its results. The fixed folder includes repair notes. These programs deliberately compile and produce wrong numbers. Compiler warnings are hints. They do not have to catch every bug.

```sh
Fmbc --check --count 30 --pass-mark 40 Grades/bugs/Grades.c
python3 test.py Grades/bugs/Grades.c
python3 test.py Grades/fixed/Grades.c
python3 test.py --language py
python3 test.py --verify-pack
```

A file test prints a difference when answers disagree and exits with status 1. Passing means the printed output matches this dataset exactly. Without a file, test.py checks all 15 reference programs. --verify-pack also expects all 15 original buggy programs to execute successfully and disagree with their expected output. Run it before editing. A corrected file in bugs will no longer count as an original broken example.
