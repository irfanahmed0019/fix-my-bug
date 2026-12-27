// End-to-end matrix. Each test runs the actual command in its own workspace.
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
struct Case {
    binary: &'static str,
    lower: &'static str,
    source: &'static str,
    broken: &'static str,
    kind: &'static str,
}
const CASES: [Case; 5] = [
    Case {
        binary: env!("CARGO_BIN_EXE_Fmbc"),
        lower: env!("CARGO_BIN_EXE_fmbc"),
        source: "demo.c",
        broken: "typo.c",
        kind: "native",
    },
    Case {
        binary: env!("CARGO_BIN_EXE_Fmbp"),
        lower: env!("CARGO_BIN_EXE_fmbp"),
        source: "demo.py",
        broken: "errors/typo.py",
        kind: "pyc",
    },
    Case {
        binary: env!("CARGO_BIN_EXE_Fmbr"),
        lower: env!("CARGO_BIN_EXE_fmbr"),
        source: "demo.rs",
        broken: "errors/typo.rs",
        kind: "native",
    },
    Case {
        binary: env!("CARGO_BIN_EXE_Fmbj"),
        lower: env!("CARGO_BIN_EXE_fmbj"),
        source: "Demo.java",
        broken: "errors/Typo.java",
        kind: "jar",
    },
    Case {
        binary: env!("CARGO_BIN_EXE_Fmbcpp"),
        lower: env!("CARGO_BIN_EXE_fmbcpp"),
        source: "demo.cpp",
        broken: "errors/typo.cpp",
        kind: "native",
    },
];
fn run(cmd: &str, path: &Path, args: &[&str]) -> Output {
    Command::new(cmd)
        .args(args)
        .arg(path)
        .env("NO_COLOR", "1")
        .output()
        .unwrap()
}
fn success(result: Output) -> String {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
struct Area(PathBuf);
impl Area {
    fn new(label: &str) -> Self {
        let p = std::env::temp_dir().join(format!("FMB {label} {}", std::process::id()));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Area {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn aliases_check_and_tokens() {
    for case in &CASES {
        let src = Path::new("examples").join(case.source);
        let text = success(run(case.binary, &src, &["--safe", "--audit", "--check"]));
        assert!(!text.contains("720"));
        assert!(success(run(case.lower, &src, &["--tokens"])).contains("EndOfFile"));
        assert!(success(run(case.binary, &src, &["--safe"])).ends_with("6! = 720\n"));
    }
}
#[test]
fn typo_reports_and_guards() {
    for case in &CASES {
        let bad = Path::new("examples").join(case.broken);
        let out = run(case.binary, &bad, &[]);
        let msg = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success());
        for part in ["FMB ERROR", "Explanation", "Suggestion", "total", "^"] {
            assert!(msg.contains(part), "{msg}");
        }
        let src = Path::new("examples").join(case.source);
        let out = run(case.lower, &src, &["--loop-limit", "4", "--timeout", "8"]);
        assert_eq!(
            out.status.code(),
            Some(101),
            "{} {}",
            case.source,
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.stdout, b"1! = 1\n2! = 2\n3! = 6\n4! = 24\n");
    }
}
#[test]
fn build_replay_and_listing() {
    let dir = Area::new("outputs");
    for case in &CASES {
        let src = dir.0.join(case.source);
        fs::copy(Path::new("examples").join(case.source), &src).unwrap();
        let copy = fs::read(&src).unwrap();
        let output = dir.0.join(format!("{} app.{}", case.source, case.kind));
        let name = output.to_str().unwrap();
        let text = success(run(case.binary, &src, &["--build", "-o", name]));
        assert!(!text.contains("6! = 720"));
        let mut command = match case.kind {
            "pyc" => {
                let mut c = Command::new("python3");
                c.arg(&output);
                c
            }
            "jar" => {
                let mut c = Command::new("java");
                c.arg("-jar").arg(&output);
                c
            }
            _ => Command::new(&output),
        };
        assert!(success(command.output().unwrap()).ends_with("6! = 720\n"));
        assert!(!run(case.binary, &src, &["-o", name]).status.success());
        let list = format!("{name}.txt");
        success(run(case.binary, &src, &["-S", "-o", &list]));
        assert!(fs::read_to_string(list).unwrap().len() > 40);
        assert_eq!(copy, fs::read(src).unwrap());
    }
}
#[test]
fn input_validation_and_timeout() {
    let dir = Area::new("check");
    let src = dir.0.join("no run.py");
    let sentinel = dir.0.join("marker");
    fs::write(
        &src,
        format!("open('{0}','w').close()\n", sentinel.display()),
    )
    .unwrap();
    success(run(CASES[1].binary, &src, &["--check"]));
    assert!(!sentinel.exists());
    assert!(!run(CASES[2].binary, &src, &[]).status.success());
    fs::write(&src, "while True:\n    pass\n").unwrap();
    let out = run(env!("CARGO_BIN_EXE_fmb"), &src, &["--timeout", "1"]);
    assert_eq!(out.status.code(), Some(124));
    fs::write(&src, "if True\n    print(1)\n").unwrap();
    let out = run(CASES[1].binary, &src, &["--check"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("if True:"));
}

#[test]
fn rule_hints_for_the_same_exercise() {
    let dir = Area::new("hints");
    let examples=[
        ("count.c","int main(){int passed=0;for(int i=0;i<4;i++){if(i>40)passed++;}return passed;}"),
        ("count.py","passed=0\nfor i in range(4):\n    if i>40:\n        passed+=1\nprint(passed)"),
        ("count.rs","fn main(){let mut passed=0;for i in 0..4 {if i>40 {passed+=1;}} println!(\"{}\",passed);}"),
        ("Count.java","class Count{public static void main(String[] args){int passed=0;for(int i=0;i<4;i++){if(i>40)passed++;}}}"),
        ("count.cpp","int main(){int passed=0;for(int i=0;i<4;i++){if(i>40)passed++;}return passed;}")
    ];
    for (name, source) in examples {
        let file = dir.0.join(name);
        fs::write(&file, source).unwrap();
        let output = run(
            env!("CARGO_BIN_EXE_fmb"),
            &file,
            &["--count", "5", "--pass-mark", "40", "--check"],
        );
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success() && log.contains("W006") && log.contains("W007"),
            "{name}: {log}"
        );
    }
}

#[test]
fn language_specific_safety() {
    let dir = Area::new("safe adapters");
    for (name, src, signal) in [
        (
            "unsafe_demo.rs",
            "fn main(){unsafe { println!(\"hello\"); }}",
            "unsafe",
        ),
        (
            "Check.java",
            "class Check {public static void main(String[] args){assert false;}}",
            "AssertionError",
        ),
        ("division.py", "print(1/0)", "Division by zero"),
        (
            "overflow.cpp",
            "#include <climits>\nint main(){volatile int a=INT_MAX; return a+1;}",
            "overflow",
        ),
    ] {
        let file = dir.0.join(name);
        fs::write(&file, src).unwrap();
        let result = run(env!("CARGO_BIN_EXE_fmb"), &file, &["--safe"]);
        let text = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success() && text.contains(signal),
            "{name}: {text}"
        );
    }
}
