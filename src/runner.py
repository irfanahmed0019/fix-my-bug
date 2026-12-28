"""FMB's single-file adapters. Embedded in the Rust executable at build time."""

import io
import keyword
import marshal
import os
from pathlib import Path
import re
import sys
import tokenize

tool, mode, filename, *flags = sys.argv[1:]
language = dict(fmbp="Python", fmbj="Java", fmbr="Rust", fmbcpp="C++")[tool]
options = {f.partition("=")[0]: f.partition("=")[2] for f in flags}
safe, audit = "--safe" in options, "--audit" in options
limit = int(options.get("--limit", 0))
seconds = int(options.get("--timeout", 0))
source = Path(filename).absolute()
dest = options.get("--output")
color = sys.stderr.isatty() and "NO_COLOR" not in os.environ
lines = []
warnings_seen = set()


def styled(text, number):
    return f"\033[1;{number}m{text}\033[0m" if color else text


def log(message):
    print(message, file=sys.stderr, flush=True)


def warn(code, row, title, tip):
    key = (row, code, title)
    if key in warnings_seen:
        return
    warnings_seen.add(key)
    log(
        f"{styled('warning[' + code + ']', 33)}: {title} ({filename}:{row})\n  help: {tip}"
    )


def error(title, why, fix, row=0, col=1, status=1):
    log("\n  " + styled("========== FMB ERROR ==========", 31))
    for label, value in [
        ("Module", language),
        ("Message", styled(title, 31)),
        ("Explanation", why),
        ("Suggestion", styled(fix, 32)),
    ]:
        log(f"\n  {styled(label.ljust(10), 39)} : {value}")
    if 1 <= row <= len(lines):
        line = lines[row - 1]
        caret = " " * len(line[: max(0, col - 1)].expandtabs(4))
        log(
            f"\n  --> {filename}:{row}:{col}\n{row:5} | {line.expandtabs(4)}\n      | {caret}^"
        )
    log("\n  ===============================\n")
    raise SystemExit(status)


def preview(row, col, old, new):
    if 1 <= row <= len(lines):
        line = lines[row - 1]
        start = col - 1
        if line[start : start + len(old)] == old:
            return (
                "\n  Try        : "
                + (line[:start] + new + line[start + len(old) :]).strip()
            )
    return ""


def explain(text, row, col, hint="", details=""):
    import difflib

    msg = text.lower()
    why = "The language toolchain could not compile this file."
    tip = (
        hint
        or "Start with the first diagnostic. Check the highlighted line and the line above."
    )
    line = lines[row - 1] if 1 <= row <= len(lines) else ""
    if "expected" in msg and ";" in msg:
        why = "This statement needs a semicolon."
        tip = hint or "Check the end of this statement and the previous line."
        if (
            not hint
            and line.strip()
            and not line.rstrip().endswith((";", "{", "}"))
            and col >= len(line.rstrip())
        ):
            tip = (
                "End this statement with a semicolon.\n  Try        : "
                + line.strip()
                + ";"
            )
    elif (
        "cannot find symbol" in msg
        or "not declared" in msg
        or "cannot find value" in msg
    ):
        why = "This name is missing or is outside the current scope."
        tip = hint or "Check its spelling and declare it before use."
        unknown = re.search(r"symbol:\s+(?:variable|method)\s+(\w+)", details)
        if unknown:
            name = unknown[1]
            names = re.findall(
                r"\b(?:int|double|long|float|String|boolean|var)\s+(\w+)\b", original
            )
            matches = difflib.get_close_matches(name, names, n=1, cutoff=0.55)
            if matches:
                tip = f"Did you mean '{matches[0]}'?" + preview(
                    row, col, name, matches[0]
                )
    elif "borrow" in msg or "moved value" in msg or "move out" in msg:
        why = "This operation conflicts with Rust ownership or borrowing rules."
        tip = (
            hint
            or "Check the first move or borrow. Borrow with & when you only need to read."
        )
    elif (
        "mismatched types" in msg
        or "incompatible types" in msg
        or "cannot convert" in msg
    ):
        why = "The value has a different type from the one expected here."
        tip = hint or "Compare the declared type with the value you supplied."
    elif "should be declared in a file named" in msg:
        why = "A public Java class must match its source filename."
        tip = "Rename the file to match the public class, including uppercase letters."
    elif "expected" in msg and ":" in msg and tool == "fmbp":
        why = "Python uses a colon before an indented block."
        tip = "Add a colon at the end.\n  Try        : " + line.strip() + ":"
    elif "indent" in msg:
        why = "Python uses indentation to group statements."
        tip = "Indent each block consistently. Try four spaces per level."
    elif "never closed" in msg or "unclosed" in msg or "unexpected end" in msg:
        why = "A matching closing delimiter is missing."
        tip = "Check each opening bracket, brace, parenthesis or quote."
    elif "main" in msg:
        tip = {
            "fmbr": "Add fn main() { ... } for a standalone Rust program.",
            "fmbcpp": "Add int main() { ... } for an executable.",
        }.get(tool, tip)
    error(text, why, tip, row, col)


def compile_cmd(args, rust=False):
    import subprocess as sp

    env = dict(os.environ, LC_ALL="C.UTF-8")
    result = sp.run(
        args, stdout=sp.PIPE, stderr=sp.PIPE, text=True, errors="replace", env=env
    )
    if (
        result.returncode
        and "TieredStopAtLevel" in result.stderr
        and any(
            problem in result.stderr
            for problem in (
                "Unrecognized",
                "Improperly specified",
                "Unsupported option",
            )
        )
    ):
        # Some JVMs do not support HotSpot flags.
        plain = [
            a
            for a in args
            if a not in ("-J-XX:TieredStopAtLevel=1", "-XX:TieredStopAtLevel=1")
        ]
        if len(plain) != len(args):
            return compile_cmd(plain, rust)
    diagnostic = result.stderr.strip()
    if rust:
        import json

        for line in diagnostic.splitlines():
            try:
                item = json.loads(line)
            except ValueError:
                continue
            spans = item.get("spans", [])
            spot = next((s for s in spans if s.get("is_primary")), {})
            row, col = spot.get("line_start", 0), spot.get("column_start", 1)
            helptext = next(
                (
                    x["message"]
                    for x in item.get("children", [])
                    if x["level"] == "help"
                ),
                "",
            )
            for child in item.get("children", []):
                for fix in child.get("spans", []):
                    replacement = fix.get("suggested_replacement")
                    if (
                        replacement
                        and fix.get("line_start") == row
                        and 1 <= row <= len(lines)
                    ):
                        start = fix["column_start"]
                        old = lines[row - 1][start - 1 : fix["column_end"] - 1]
                        if "similar name" in child["message"]:
                            helptext = f"Did you mean '{replacement}'?"
                        helptext += preview(row, start, old, replacement)
                        break
            label = item.get("message", "")
            if item["level"] == "warning" and row:
                warn(
                    "RUST",
                    row,
                    label,
                    helptext or "Review this line before continuing.",
                )
            if item["level"] == "error":
                if audit and item.get("rendered"):
                    log(item["rendered"])
                explain(label, row, col, helptext)
    else:
        pattern = r"(?m)^.*?:(\d+)(?::(\d+))?: (?:fatal )?(error|warning): (.+)$"
        for found in re.finditer(pattern, diagnostic):
            row, col, level, text = found.groups()
            row = int(row)
            rest = diagnostic[found.end() :].splitlines()
            col = int(
                col
                or (rest[2].find("^") + 1 if len(rest) > 2 and "^" in rest[2] else 1)
            )
            if level == "warning":
                warn("TOOL", row, text, "Review this statement and its types.")
            else:
                if audit:
                    log(diagnostic)
                suggestion = re.search(r"did you mean [‘\x27](.+?)[’\x27]", text)
                tip = ""
                if suggestion:
                    name = re.match(r"[‘\x27](\w+)", text)
                    tip = f"Did you mean '{suggestion[1]}'?"
                    if name:
                        tip += preview(row, col, name[1], suggestion[1])
                explain(text, row, col, tip, diagnostic[found.end() :])
    if result.returncode:
        error(
            "Build failed",
            diagnostic[:1800]
            or result.stdout[:800]
            or "Tool exited without a message.",
            "Check the source and installed toolchain. Use --audit for more detail.",
        )
    if diagnostic and not rust and (audit or not re.search(pattern, diagnostic)):
        log(diagnostic)
    return result.stdout


def row_of(offset):
    import bisect

    return bisect.bisect_right(starts, offset)


# Learning scanner for common single-file programs. Actual parsing belongs
# to each toolchain. Keep offsets so hints point into the original source.
scanner = re.compile(
    r"""(?P<Space>\s+)|(?P<Comment>//[^\n]*|/\*.*?\*/)|
(?P<String>\"\"\".*?\"\"\"|(?:br|r)\#\".*?\"\#|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\\n])')|
(?P<Identifier>[^\W\d]\w*)|(?P<Number>\d[\w]*(?:\.(?!\.)\d+)?)|
(?P<Operator>\.\.=|::|->|=>|==|!=|\+\+|--|\+=|-=|\*=|/=|&&|\|\||<=|>=|<<|>>|\.\.|.)""",
    re.S | re.X,
)
KEYWORDS = set(
    "int void char bool float double long short const static auto for while if else return break continue class public private protected import package new final String boolean try catch throw throws namespace using template struct fn let mut impl pub mod use trait loop in match self ref unsafe as enum async await move true false".split()
)


def show_tokens():
    if tool == "fmbp":
        for t in tokenize.generate_tokens(io.StringIO(original).readline):
            if t.type in (
                tokenize.NL,
                tokenize.NEWLINE,
                tokenize.COMMENT,
                tokenize.ENDMARKER,
            ):
                continue
            kind = (
                "Keyword" if keyword.iskeyword(t.string) else tokenize.tok_name[t.type]
            )
            print(f"{t.string!r:24} => {kind}")
    else:
        for t in spans:
            kind = "Keyword" if t[0] in KEYWORDS else t.lastgroup
            print(f"{t[0]:24} => {kind}")
    print("                         => EndOfFile")


def loop_hint(row, a, b, inclusive):
    trips = max(0, b - a + int(inclusive))
    if "--count" in options and trips != int(options["--count"]):
        warn(
            "W006",
            row,
            f"Loop header gives {trips} iterations. Expected {options['--count']}.",
            "Check the first value and whether the last value is included.",
        )
    elif audit and "--count" not in options and a == 1 and not inclusive and b > 1:
        warn(
            "W006",
            row,
            f"This loop starts at 1 and skips {b}.",
            "Check whether the last value should be included.",
        )


def hints():
    # Conservative classroom hints, separate from language correctness rules.
    text = clean

    def matches(pattern):
        for m in re.finditer(pattern, text):
            yield row_of(m.start()), m

    for r, m in matches(
        r"\bfor\s*\(\s*(?:int|long|auto)\s+(\w+)\s*=\s*(\d+)\s*;\s*\1\s*(<=?)\s*(\d+)\s*;\s*(?:\+\+\1|\1\+\+)\s*\)"
    ):
        loop_hint(r, int(m[2]), int(m[4]), m[3] == "<=")
    for r, m in matches(r"\bfor\s+\w+\s+in\s+(\d+)\s*\.\.(=?)\s*(\d+)"):
        loop_hint(r, int(m[1]), int(m[3]), bool(m[2]))
    for r, m in matches(
        r"\bwhile\s*\(?\s*(?:true|1)\s*\)?\s*\{|\bloop\s*\{|\bfor\s*\(\s*;\s*;\s*\)\s*\{"
    ):
        if not re.search(
            r"\b(?:break|return|throw|panic)\b", text[m.end() :].split("}")[0]
        ):
            warn(
                "W002",
                r,
                "This loop may run forever.",
                "Add a way to stop or set --timeout 5.",
            )
    for r, m in matches(r"\b(?:for|while|loop)\b[^{};]*(?:;[^{}]*)?\{([^{}]*)\}"):
        for assignment in re.finditer(
            r"(?m)(?:^|;)\s*(sum|total|accumulator)\s*=\s*(\w+)\s*;", m[1]
        ):
            lhs, rhs = assignment.groups()
            if lhs != rhs and rhs.isidentifier():
                warn(
                    "W003",
                    row_of(m.start(1) + assignment.start(1)),
                    f"This replaces '{lhs}' each time.",
                    f"Try {lhs} += {rhs} for a running total.",
                )
    for r, m in matches(r"\b(lowest|minimum)\s*=\s*0\s*;"):
        if re.search(r"\bif\s*\(?\s*\w+\s*<\s*" + m[1] + r"\b", text[m.end() :]):
            warn(
                "W005",
                r,
                "Only negative values lower a minimum of zero.",
                "For positive data, start with the first value.",
            )
    for r, m in matches(
        r"\bif\s*\(?\s*(\w+)\s*([<>])\s*(\w+)\s*\)?\s*\{?\s*(\w+)\s*=\s*\1\s*;"
    ):
        if m[3] == m[4] and (
            (m[2] == "<" and m[3] in ("max", "highest", "maximum"))
            or (m[2] == ">" and m[3] in ("min", "lowest", "minimum"))
        ):
            warn(
                "W004",
                r,
                "Check the comparison for " + m[3] + ".",
                "Try the opposite comparison for this extreme.",
            )
    if "--pass" in options:
        for r, m in matches(
            r"\bif\s*\(?\s*\w+\s*>\s*(\d+)\s*\)?\s*\{?\s*passed\s*(?:\+\+|\+=\s*1)"
        ):
            if int(m[1]) == int(options["--pass"]):
                warn(
                    "W007",
                    r,
                    "This excludes the passing mark.",
                    "Use >= if this score passes.",
                )

    print_hints()
    if tool == "fmbj":
        for r, m in matches(
            r"\b(?:int|long|double|float|boolean|String|var)\s+(\w+)\s*(?:=|;)"
        ):
            if len(re.findall(r"\b" + re.escape(m[1]) + r"\b", text)) == 1:
                warn(
                    "W001",
                    r,
                    f"Unused variable '{m[1]}'.",
                    "Read the value or remove the declaration.",
                )


def print_hints():
    for r, line in enumerate(lines, 1):
        if not re.search(r"\b(?:printf|println|print|cout)\b", line):
            continue
        avg = re.search(r"\b(total|sum)\s*/\s*(\d+)\b", line)
        if (
            "average" in line.lower()
            and avg
            and int(options.get("--count", "0")) > 0
            and int(avg[2]) != int(options["--count"])
        ):
            warn(
                "W008",
                r,
                "The average uses a different count.",
                f"Check whether you need {avg[1]} / {options['--count']}.",
            )
        if "fail" in line.lower() and re.search(r"\b\w+\s*\+\s*passed\b", line):
            warn(
                "W009",
                r,
                "The failed count adds the students who passed.",
                "Check whether you meant to subtract passed.",
            )


def python_code():
    import ast, difflib

    tree = ast.parse(original, filename)
    nodes = list(ast.walk(tree))
    print_hints()
    loads = {
        n.id for n in nodes if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load)
    }
    names = {
        n.id for n in nodes if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)
    }
    for n in nodes:
        if isinstance(n, ast.Assign):
            for target in n.targets:
                if (
                    isinstance(target, ast.Name)
                    and target.id not in loads
                    and not target.id.startswith("_")
                ):
                    warn(
                        "W001",
                        target.lineno,
                        f"Unused variable '{target.id}'.",
                        "Use it or remove the assignment if it has no side effects.",
                    )
        if (
            isinstance(n, ast.If)
            and isinstance(n.test, ast.Compare)
            and len(n.test.ops) == 1
        ):
            test = n.test
            op = test.ops[0]
            right = test.comparators[0]
            first = n.body[0]
            if (
                isinstance(op, ast.Gt)
                and isinstance(right, ast.Constant)
                and "--pass" in options
                and right.value == int(options["--pass"])
                and isinstance(first, ast.AugAssign)
                and getattr(first.target, "id", "") == "passed"
            ):
                warn(
                    "W007",
                    n.lineno,
                    "This excludes the passing mark.",
                    "Use >= if this score passes.",
                )
            if (
                isinstance(right, ast.Name)
                and isinstance(first, ast.Assign)
                and getattr(first.targets[0], "id", "") == right.id
                and isinstance(test.left, ast.Name)
                and getattr(first.value, "id", "") == test.left.id
            ):
                if (right.id in ("highest", "maximum") and isinstance(op, ast.Lt)) or (
                    right.id in ("lowest", "minimum") and isinstance(op, ast.Gt)
                ):
                    warn(
                        "W004",
                        n.lineno,
                        "Check the comparison for " + right.id + ".",
                        "Try the opposite comparison.",
                    )
        if (
            isinstance(n, ast.For)
            and isinstance(n.iter, ast.Call)
            and getattr(n.iter.func, "id", "") == "range"
        ):
            args = n.iter.args
            if len(args) in (1, 2) and all(
                isinstance(x, ast.Constant) and type(x.value) == int for x in args
            ):
                loop_hint(
                    n.lineno,
                    0 if len(args) == 1 else args[0].value,
                    args[-1].value,
                    False,
                )
        if (
            isinstance(n, ast.While)
            and isinstance(n.test, ast.Constant)
            and n.test.value
            and not any(
                isinstance(x, (ast.Return, ast.Break, ast.Raise)) for x in ast.walk(n)
            )
        ):
            warn(
                "W002",
                n.lineno,
                "This loop may run forever.",
                "Add a way to stop or set --timeout 5.",
            )
        if isinstance(n, (ast.For, ast.While, ast.AsyncFor)):
            for stmt in n.body:
                if (
                    isinstance(stmt, ast.Assign)
                    and isinstance(stmt.value, ast.Name)
                    and getattr(stmt.targets[0], "id", "")
                    in ("total", "sum", "accumulator")
                ):
                    warn(
                        "W003",
                        stmt.lineno,
                        "This replaces the running total.",
                        f"Try {stmt.targets[0].id} += {stmt.value.id}.",
                    )
    if audit or mode == "check":
        import builtins

        known = (
            names
            | set(dir(builtins))
            | {x.arg for x in nodes if isinstance(x, ast.arg)}
            | {
                x.name
                for x in nodes
                if isinstance(x, (ast.FunctionDef, ast.ClassDef, ast.AsyncFunctionDef))
            }
        )
        known.update(
            x.asname or x.name.split(".")[0] for x in nodes if isinstance(x, ast.alias)
        )
        for node in nodes:
            if isinstance(node, ast.Name) and node.id not in known:
                near = difflib.get_close_matches(node.id, names, n=1, cutoff=0.6)
                if near:
                    warn(
                        "W012",
                        node.lineno,
                        f"Check the name '{node.id}'.",
                        f"Did you mean '{near[0]}'?",
                    )
    if limit:
        # A private counter per syntax node, shared across visits to that loop.
        marker = "_fmb_loop_counts"
        while marker in original:
            marker += "_"
        insertion = 0
        if tree.body and ast.get_docstring(tree) is not None:
            insertion = 1
        while (
            insertion < len(tree.body)
            and getattr(tree.body[insertion], "module", None) == "__future__"
        ):
            insertion += 1
        loops = [n for n in nodes if isinstance(n, (ast.For, ast.While, ast.AsyncFor))]
        for i, n in enumerate(loops):
            guard = ast.parse(
                f"{marker}[{i}]+=1\nif {marker}[{i}]>{limit}: raise RuntimeError('FMB loop limit {limit} exceeded at line {n.lineno}')"
            )
            ast.increment_lineno(guard, n.lineno - 1)
            n.body[:0] = guard.body
        tree.body[insertion:insertion] = ast.parse(f"{marker}=[0]*{len(loops)}").body
    return compile(tree, str(source), "exec", dont_inherit=True, optimize=0)


def guarded_source():
    # Only instrument opt-in simple, braced loops. Never touch the input file.
    if not limit:
        return original
    edits = []
    marker = "FmbLoopBudget"
    while marker in original:
        marker += "X"
    for j, t in enumerate(spans):
        if t[0] not in (
            ("for", "while", "loop") if tool == "fmbr" else ("for", "while", "do")
        ):
            continue
        r = row_of(t.start())

        def unsupported():
            error(
                "Cannot apply the loop limit here",
                "Only simple braced loop headers are supported.",
                "Use braces around the body or use --timeout 5 without --loop-limit.",
                r,
            )

        k = j + 1
        if tool == "fmbr":
            depth = 0
            while k < len(spans):
                token = spans[k][0]
                if depth == 0 and token == "{":
                    break
                if depth == 0 and token in (";", "}"):
                    unsupported()
                depth += int(token in ("(", "[")) - int(token in (")", "]"))
                k += 1
        else:
            if t[0] == "do" or k == len(spans) or spans[k][0] != "(":
                unsupported()
            depth = 1
            k += 1
            while k < len(spans) and depth:
                depth += int(spans[k][0] == "(") - int(spans[k][0] == ")")
                k += 1
        if k >= len(spans) or spans[k][0] != "{":
            unsupported()
        num = len(edits)
        msg = f"FMB loop limit {limit} exceeded at line {r}"
        if tool == "fmbj":
            guard = f' if (++{marker}.counts[{num}]>{limit}L) throw new IllegalStateException("{msg}"); '
        elif tool == "fmbr":
            guard = f' {{ static {marker.upper()}:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0); if {marker.upper()}.fetch_add(1,std::sync::atomic::Ordering::Relaxed)>={limit}u64 {{ panic!("{msg}"); }} }} '
        else:
            guard = f' {{static thread_local unsigned long long {marker}=0; if (++{marker}>{limit}ULL) {{std::fprintf(stderr,"{msg}\\n");std::exit(101);}}}} '
        edits.append((spans[k].end(), guard))
    result = original
    for pos, guard in reversed(edits):
        result = result[:pos] + guard + result[pos:]
    if edits and tool == "fmbj":
        result += f"\nfinal class {marker} {{static final long[] counts=new long[{len(edits)}];}}\n"
    return result


def java_tool(name):
    import shutil

    if shutil.which(name):
        return [name]
    module = {
        "javac": "jdk.compiler/com.sun.tools.javac.Main",
        "javap": "jdk.jdeps/com.sun.tools.javap.Main",
    }[name]
    return ["java", "-m", module]


def compile_java(path, folder, artifact):
    classes = folder / "classes"
    classes.mkdir()
    # Reduce JIT work in the short-lived compiler JVM only.
    driver = java_tool("javac")
    flag = "-XX:TieredStopAtLevel=1"
    driver.insert(1, "-J" + flag if driver[0] == "javac" else flag)
    cmd = driver + [
        "-encoding",
        "UTF-8",
        "-proc:none",
        "-d",
        str(classes),
        "-Xlint:all" if audit else "-Xlint:unchecked",
    ]
    compile_cmd(cmd + [str(path)])
    if mode == "check":
        return
    files = sorted(classes.rglob("*.class"))
    candidates = [f for f in files if f.stem == source.stem] or [
        f for f in files if "$" not in f.name and f.stem != "module-info"
    ]
    if not candidates:
        error(
            "No Java class found",
            "Compilation created no runnable class.",
            "Define a class with a main method.",
        )
    main = (
        candidates[0].relative_to(classes).with_suffix("").as_posix().replace("/", ".")
    )
    if mode == "listing":
        listing = compile_cmd(
            java_tool("javap") + ["-classpath", str(classes), "-c", "-p", main]
        )
        artifact.write_text(listing)
        return
    import zipfile

    with zipfile.ZipFile(artifact, "w", zipfile.ZIP_DEFLATED) as jar:
        jar.writestr(
            "META-INF/MANIFEST.MF",
            f"Manifest-Version: 1.0\r\nMain-Class: {main}\r\n\r\n",
        )
        for f in files:
            jar.write(f, f.relative_to(classes).as_posix())


def compile_file(folder, artifact):
    if tool == "fmbp":
        code = python_code()
        if mode == "listing":
            with artifact.open("w") as out:
                import dis

                dis.dis(code, file=out)
        elif mode != "check":
            # Timestamp pyc header, followed by the current interpreter's code object.
            import importlib.util, struct

            stat = source.stat()
            header = importlib.util.MAGIC_NUMBER + struct.pack(
                "<III", 0, int(stat.st_mtime) & 0xFFFFFFFF, stat.st_size & 0xFFFFFFFF
            )
            artifact.write_bytes(header + marshal.dumps(code))
        return
    path = source
    transformed = guarded_source()
    if transformed != original:
        work = folder / "source"
        work.mkdir()
        path = work / source.name
        path.write_text(transformed)
    if tool == "fmbj":
        compile_java(path, folder, artifact)
    elif tool == "fmbr":
        crate = re.sub("[^a-zA-Z0-9_]", "_", source.stem)
        if not crate or crate[0].isdigit() or crate == "_":
            crate = "fmb_program"
        cmd = [
            "rustc",
            "--edition=2021",
            "--crate-name",
            crate,
            "--error-format=json",
            str(path),
            "-o",
            str(artifact),
        ]
        if safe:
            cmd += ["-F", "unsafe-code", "-C", "overflow-checks=yes"]
        if audit:
            cmd += [
                "-W",
                "unused",
                "-W",
                "future-incompatible",
                "-W",
                "rust-2021-compatibility",
            ]
        if mode in ("check", "listing"):
            cmd += ["--emit=metadata" if mode == "check" else "--emit=asm"]
        if mode == "prime":
            cmd.append("--emit=link,dep-info=" + str(folder / "inputs.d"))
        compile_cmd(cmd, rust=True)
    else:
        cmd = [
            "g++",
            "-pipe",
            "-std=c++17",
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-fdiagnostics-color=never",
            str(path),
        ]
        if audit:
            cmd += ["-Wshadow", "-Wconversion", "-Wformat=2"]
        if safe:
            cmd += [
                "-D_GLIBCXX_ASSERTIONS",
                "-fsanitize=address,undefined",
                "-fno-sanitize-recover=all",
                "-fno-omit-frame-pointer",
                "-g",
            ]
        if path != source:
            cmd += [
                "-iquote",
                str(source.parent),
                "-include",
                "cstdio",
                "-include",
                "cstdlib",
            ]
        if mode == "check":
            cmd += ["-fsyntax-only"]
        else:
            cmd += ["-o", str(artifact)]
            if mode == "listing":
                cmd += ["-S"]
        if mode == "prime":
            cmd += ["-MD", "-MF", str(folder / "inputs.d")]
        compile_cmd(cmd)


def runtime_diagnostic(logtext, code):
    import difflib

    row = 0
    col = 1
    msg = logtext.strip().splitlines()[-1] if logtext.strip() else ""
    if "FMB loop limit" in logtext:
        match = re.search(r"FMB loop limit (\d+) exceeded at line (\d+)", logtext)
        if match:
            error(
                "Loop limit reached",
                f"This loop ran more than {match[1]} times.",
                "Check the update and stopping condition or raise --loop-limit.",
                int(match[2]),
                status=101,
            )
    if tool == "fmbp":
        locations = re.findall(
            r'File "' + re.escape(str(source)) + r'", line (\d+)', logtext
        )
        if locations:
            row = int(locations[-1])
    elif tool == "fmbj":
        match = re.search(r"\(" + re.escape(source.name) + r":(\d+)\)", logtext)
        if match:
            row = int(match[1])
        msg = next(
            (x for x in logtext.splitlines() if "Exception" in x or "Error:" in x), msg
        )
    else:
        match = re.search(re.escape(source.name) + r":(\d+):(\d+)", logtext)
        if match:
            row, col = map(int, match.groups())
    lower = logtext.lower()
    for pattern, title, tip in [
        (
            "nameerror:",
            "Unknown name",
            "Check spelling and assign a value before using the name.",
        ),
        (
            "zerodivisionerror|divide by zero|division by zero|/ by zero",
            "Division by zero",
            "Check that the divisor is nonzero.",
        ),
        (
            "indexerror|indexoutofbounds|index out of bounds|buffer-overflow|out of range|__n < this->size",
            "Index outside the collection",
            "Check that the index is within the collection.",
        ),
        (
            "nullpointerexception",
            "Null reference",
            "Initialize the object before using it.",
        ),
        (
            "use-after-free|double-free",
            "Invalid memory access",
            "Check who owns the object and when it is released.",
        ),
        (
            "main method not found",
            "Missing Java entry point",
            "Add public static void main(String[] args) to the class matching the filename.",
        ),
        (
            "runtime error:|addresssanitizer|panicked at|exception in thread|traceback \\(most recent call last",
            "Program stopped",
            "Check the runtime trace and the values on this line.",
        ),
    ]:
        if re.search(pattern, lower):
            if title == "Unknown name":
                m = re.search(r"name '([^']+)' is not defined", msg)
                if m:
                    near = difflib.get_close_matches(
                        m[1],
                        re.findall(r"\b(\w+)\s*=(?!=)", original),
                        n=1,
                        cutoff=0.55,
                    )
                    if near:
                        tip = f"Did you mean '{near[0]}'?"
                        if row and row <= len(lines):
                            col = max(1, lines[row - 1].find(m[1]) + 1)
                            tip += preview(row, col, m[1], near[0])
            error(
                title,
                msg[:240] or "The runtime reported a problem.",
                tip,
                row,
                col,
                status=code,
            )


def execute(artifact):
    import subprocess as sp
    import threading
    import signal

    if tool == "fmbp":
        # Keep sibling imports, argv[0] and __file__ relative to the source.
        boot = """import sys,marshal
def launch():
    path,src=sys.argv[1:]
    with open(path,'rb') as f:
        f.read(16)
        code=marshal.load(f)
    sys.argv[:]=[src]
    sys.path[0]=src.rsplit('/',1)[0]
    import __main__
    ns=__main__.__dict__
    ns.clear()
    ns.update(__name__='__main__',__file__=src,__package__=None,__spec__=None,__builtins__=__import__('builtins'))
    exec(code,ns)
launch()"""
        cmd = (
            [sys.executable, "-B"]
            + (["-X", "dev"] if safe else [])
            + ["-c", boot, str(artifact), str(source)]
        )
    elif tool == "fmbj":
        cmd = (
            ["java"]
            + (["-ea", "-Xverify:all"] if safe else [])
            + ["-jar", str(artifact)]
        )
    else:
        cmd = [str(artifact)]
    # Forward prompts immediately while keeping bounded diagnostic context.
    recent = bytearray()
    env = os.environ.copy()
    if tool == "fmbcpp" and safe:
        env.setdefault("ASAN_OPTIONS", "detect_leaks=0")
    proc = sp.Popen(cmd, stderr=sp.PIPE, start_new_session=bool(seconds), env=env)

    def pump():
        while chunk := proc.stderr.read1(4096):
            sys.stderr.buffer.write(chunk)
            sys.stderr.buffer.flush()
            recent.extend(chunk)
            del recent[:-32768]

    reader = threading.Thread(target=pump, daemon=True)
    reader.start()
    try:
        status = proc.wait(timeout=seconds or None)
    except (sp.TimeoutExpired, KeyboardInterrupt) as exc:
        try:
            if seconds:
                os.killpg(proc.pid, signal.SIGKILL)
            else:
                proc.kill()
        except ProcessLookupError:
            pass
        proc.wait()
        reader.join(1)
        if isinstance(exc, KeyboardInterrupt):
            raise
        error(
            "Time limit reached",
            f"The program ran longer than {seconds} seconds.",
            "Check for an endless loop or input that never arrives.",
            status=124,
        )
    reader.join(1)
    code = status if status >= 0 else 128 - status
    if code:
        runtime_diagnostic(recent.decode(errors="replace"), code)
    return code


def main():
    global original, lines, spans, clean, starts
    if sys.version_info < (3, 10):
        error(
            "Python version too old",
            "The FMB adapter requires Python 3.10+.",
            "Install a newer Python 3.",
        )
    original = source.read_text(encoding="utf-8-sig")
    lines = original.splitlines()
    if mode == "runtime":
        runtime_diagnostic(
            sys.stdin.buffer.read().decode(errors="replace"), int(options["--status"])
        )
        return int(options["--status"])
    starts = [0] + [m.end() for m in re.finditer("\n", original)]
    if tool != "fmbp":
        matches = list(scanner.finditer(original))
        spans = [m for m in matches if m.lastgroup not in ("Space", "Comment")]
        clean = "".join(
            re.sub("[^\n]", " ", m[0]) if m.lastgroup in ("String", "Comment") else m[0]
            for m in matches
        )
    if mode == "tokens":
        show_tokens()
        return 0
    if mode == "prime":
        if tool == "fmbp":
            python_code()
            return 0
        folder = Path(dest)
        compile_file(folder, folder / "program")
        hints()
        if tool in ("fmbr", "fmbcpp"):
            import shlex

            try:
                dep = (folder / "inputs.d").read_text().replace(chr(92) + "\n", " ")
            except (OSError, UnicodeError):
                return 0
            # Only the first make rule lists dependencies. Conservatively
            # decline reuse for paths we cannot parse reliably.
            rule = dep.partition("\n")[0].partition(": ")[2]
            try:
                paths = shlex.split(rule)
            except ValueError:
                paths = []
            if paths and all(Path(x).is_file() for x in paths):
                (folder / "inputs").write_bytes(b"\0".join(map(os.fsencode, paths)))
        return 0
    import tempfile

    ext = {"fmbj": ".jar", "fmbp": ".pyc"}.get(tool, "")
    if mode == "listing":
        ext = ".dis.txt" if tool in ("fmbp", "fmbj") else ".s"
    path = Path(dest).absolute() if dest is not None else source.with_suffix(ext)
    save = dest is not None or mode in ("build", "listing")
    if save and os.path.lexists(path):
        error(
            "Output already exists",
            str(path),
            "Use -o and choose a new name. FMB keeps existing files.",
        )
    # Keep output on the destination filesystem for atomic no-clobber linking.
    with tempfile.TemporaryDirectory(
        prefix=".fmb-", dir=path.parent if save else None
    ) as tmp:
        folder = Path(tmp)
        artifact = folder / ("program" + ext)
        compile_file(folder, artifact)
        if tool != "fmbp":
            hints()
        if mode == "check":
            print(f"Checked {filename}. No compiler errors.")
            return 0
        if save:
            os.link(artifact, path)
            print(f"Built {path}", flush=True)
        if mode == "run":
            return execute(path if save else artifact)
    return 0


try:
    sys.exit(main())
except SyntaxError as exc:
    explain(exc.msg, exc.lineno or 0, exc.offset or 1)
except tokenize.TokenError as exc:
    error(
        exc.args[0],
        "Python could not finish reading a token.",
        "Check closing quotes and parentheses.",
        exc.args[1][0],
    )
except FileNotFoundError as exc:
    missing = exc.filename
    package = {"rustc": "rustc", "java": "default-jdk", "g++": "g++"}.get(missing)
    if package:
        error(
            "Toolchain missing",
            f"Cannot find {missing} in PATH.",
            f"Install {package} or add your existing installation to PATH.",
        )
    error("File or directory missing", str(exc), "Check input and output paths.")
except (OSError, ValueError, OverflowError, RecursionError) as exc:
    error(
        "Unable to process the program",
        str(exc),
        "Check paths, file encoding and source syntax.",
    )
except KeyboardInterrupt:
    sys.exit(130)
