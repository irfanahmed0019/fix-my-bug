use std::{fs, process::Command};
const FMB: &str = env!("CARGO_BIN_EXE_fmb");
#[test]
fn compare_with_gcc() {
    let dir = std::env::temp_dir().join(format!("fmb-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for (i, body) in [
        "printf(\"Hello world! %% %d\\n\", 3+4*5);",
        "int x=5;while(x>0){if(x%2)printf(\"%d\",x);else printf(\"even\");x--;}",
        "int x=0;for(int i=0;i<4;i++){for(int j=0;j<i;j++)x=x+j;}return x;",
        "int x=8;{int x=3;printf(\"%d\",x);}return x;",
        "int z=0;return (z && 12/z) || (4 || 4/z);",
        "printf(\"%d %d %d %d %d\",-13/4,-13%4,8>=7,3!=3,!(1<2));",
        "/*test*/ int age;age=20;// comment\nif(age==20)return 42;return 1;",
    ]
    .iter()
    .enumerate()
    {
        let src = dir.join("a.c");
        fs::write(&src, format!("#include <stdio.h>\nint main(){{{body}}}")).unwrap();
        let mut results = vec![];
        for tool in [FMB, "gcc"] {
            let dest = dir.join(if tool == FMB {
                format!("a{i}")
            } else {
                format!("b{i}")
            });
            assert!(Command::new(tool)
                .arg(&src)
                .arg("-o")
                .arg(&dest)
                .status()
                .unwrap()
                .success());
            let r = Command::new(dest).output().unwrap();
            assert!(r.status.code().is_some());
            results.push((r.status, r.stdout));
        }
        assert_eq!(results[0], results[1], "{body}");
    }
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn errors() {
    let file = std::env::temp_dir().join(format!("bad-{}.c", std::process::id()));
    for (body, msg) in [
        ("int a=1", "Missing ';'"),
        ("return b;", "Unknown name"),
        ("int a;int a;", "already exists"),
        ("printf(\"oops);", "Unclosed string"),
        ("/*", "Unclosed comment"),
        ("int a=;", "Missing expression"),
        ("printf(\"%s\");", "Use %d"),
        ("{int i;}return i;", "Unknown name"),
    ] {
        fs::write(&file, format!("int main(){{{body}}}")).unwrap();
        let r = Command::new(FMB)
            .arg("--check")
            .arg(&file)
            .output()
            .unwrap();
        assert!(!r.status.success());
        assert!(String::from_utf8_lossy(&r.stderr).contains(msg));
    }
    fs::remove_file(file).unwrap();
}
#[test]
fn protect_input() {
    let f = "examples/demo.c";
    let old = fs::read(f).unwrap();
    assert!(!Command::new(FMB)
        .args([f, "-o", f])
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(old, fs::read(f).unwrap());
}

#[test]
fn repeat_run_and_check_diagnostics() {
    for _ in 0..2 {
        let result = Command::new(FMB)
            .args(["--run", "examples/demo.c"])
            .output()
            .unwrap();
        assert!(result.status.success());
        assert!(result.stdout.ends_with(b"6! = 720\n"));
    }
    let result = Command::new(FMB)
        .args(["--check", "examples/broken.c"])
        .output()
        .unwrap();
    let error = String::from_utf8(result.stderr).unwrap();
    for field in [
        "Module",
        "Message",
        "Explanation",
        "Suggestion",
        "broken.c:2:17",
    ] {
        assert!(error.contains(field));
    }
}

#[test]
fn default_runs_and_build_only_saves() {
    let dir = std::env::temp_dir().join(format!("fmb-default-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::copy("examples/demo.c", dir.join("demo.c")).unwrap();
    for _ in 0..2 {
        let result = Command::new(FMB)
            .current_dir(&dir)
            .arg("demo.c")
            .output()
            .unwrap();
        assert!(result.status.success());
        assert!(result.stdout.ends_with(b"6! = 720\n"));
        assert!(!dir.join("demo").exists());
    }
    let result = Command::new(FMB)
        .current_dir(&dir)
        .args(["--build", "demo.c"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(!String::from_utf8_lossy(&result.stdout).contains("720"));
    assert!(dir.join("demo").is_file());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn suggest_filename_without_execution() {
    let result = Command::new(FMB).arg("dmo.c").output().unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    let text = String::from_utf8(result.stderr).unwrap();
    assert!(text.contains("Did you mean 'examples/demo.c'?"));
    assert!(!text.contains('\x1b'));
}
