# FMB 0.9.0 measurements

Seven trials per language using the same 900,000-iteration integer loop. Each value is the median elapsed time in milliseconds, including startup. All 168 timed commands or command sequences printed the expected checksum of 54283. The host was a shared Debian 13 x86-64 environment with a Xeon Platinum 8573C, Python 3.12.16, rustc 1.85.1, OpenJDK 21.0.13.1 and G++ 14.2.

| Language | 0.8 ordinary | 0.9 ordinary | 0.9 fast first | 0.9 fast repeat | Direct full | Direct run only |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Python | 183.906 | 151.472 | 159.503 | 110.448 | 106.746 | 99.440 |
| Rust | 330.720 | 323.332 | 308.446 | 10.645 | 240.170 | 8.793 |
| Java | 658.824 | 574.907 | 533.750 | 59.448 | 601.683 | 55.594 |
| C++ | 122.825 | 106.954 | 117.786 | 7.993 | 62.555 | 6.122 |

FMB's main gain comes from reusing a successful build or analysis. Full direct commands compile and execute except in Python, which runs the script. Direct run only launches the previously built executable, the Java class or the Python script. Python's two direct columns use the same command at different points in the trial. Java uses the JDK compiler module directly because the host lacks a standalone javac launcher. FMB tunes compilation for short-lived JVMs. The two Java compiler invocations have different flags.

Use bench_fast.py and timings.json to inspect the commands and raw samples. The script rewrites the source before each miss and repeats it without changes for the hit. Miss and hit refer only to the FMB cache. File system caches remain warm. Small changes such as Rust's ordinary-run difference may be measurement noise. Measurements apply to this one workload, not to general compiler speed or large projects.
