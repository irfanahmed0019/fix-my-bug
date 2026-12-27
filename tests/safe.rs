use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
const FMB: &str = env!("CARGO_BIN_EXE_fmb");

fn check(body: &str, status: i32, expected: &str) {
    static ID: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "safe-{}-{}",
        std::process::id(),
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("test.c");
    fs::write(&file, format!("int main(void){{\n{body}\n}}")).unwrap();
    let result = Command::new(FMB).arg("--safe").arg(&file).output().unwrap();
    let log = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(status), "{body}: {log}");
    assert!(log.contains(expected), "{body}: {log}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn moves() {
    for (body, code) in [
        ("int *q=p;return *p;", "O001"),
        ("int *q=p;free(p);", "O001"),
        ("{int *q=p;}", "O002"),
        ("const int *v=p;int *q=p;", "B002"),
        ("free(p);const int *v=p;", "M006"),
        ("int *q=p;free(q);return *q;", "M006"),
        ("int *q=p;int *z=q;*p=2;", "O001"),
    ] {
        check(&format!("int *p=malloc(sizeof(int));{body}"), 1, code);
    }
}
#[test]
fn exclusivity() {
    for (body, code) in [
        ("const int *v=p;*v=1;", "B001"),
        ("const int *v=p;free(p);", "B002"),
        ("const int *v=p;free(v);", "B005"),
        ("int *v=&*p;return *p;", "B002"),
        ("int *v=&*p;int *w=&*p;", "B002"),
        ("const int *v=p;int *w=&*p;", "B002"),
        ("const int *v=p;int *w=v;", "B003"),
        ("int *v=&*p;const int *w=p;", "B002"),
    ] {
        check(&format!("int *p=calloc(2,sizeof(int));{body}"), 1, code);
    }
}
#[test]
fn scopes() {
    check("int x=4;{int *v=&x;*v=9;}return x;", 9, "");
    check("int x=4;const int *v=&x;{int x=9;x++;}return *v;", 4, "");
    check("int x=4;const int *v;v=&x;x++;", 1, "B002");
    check("const int *v;{int x=5;v=&x;}", 1, "L001");
    check("const int *v;return *v;", 1, "L002");
    check("int x=4;{const int *v=&x;int a=*v;}x++;return x;", 5, "");
    check("int x=4;const int *unused=&x;", 0, "W011");
}
#[test]
fn modes() {
    let result = Command::new(FMB)
        .args(["--safe", "examples/safe.c"])
        .output()
        .unwrap();
    assert_eq!(result.stdout, b"Before: 80\nAfter: 90\n");
    assert!(result.stderr.is_empty());
    for args in [
        vec!["--safe", "--gcc", "examples/safe.c"],
        vec!["--check", "examples/moved.c"],
    ] {
        assert!(!Command::new(FMB)
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    }
}
