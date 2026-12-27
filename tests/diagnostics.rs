use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

fn run(body: &str, limit: u32, expected: i32) -> String {
    static ID: AtomicUsize = AtomicUsize::new(0);
    let file = std::env::temp_dir().join(format!(
        "fmb-{}-{}.c",
        std::process::id(),
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&file, format!("int main(void){{\n{body}\n}}")).unwrap();
    let output = Command::new("timeout")
        .arg("4")
        .arg(env!("CARGO_BIN_EXE_fmb"))
        .args(["--run", "--loop-limit", &limit.to_string()])
        .arg(&file)
        .output()
        .unwrap();
    fs::remove_file(file).unwrap();
    let log = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{log}");
    log
}

#[test]
fn unused_and_shadowed() {
    let log = run("int n=1; {int n=2;n=3;} return n;", 10, 1);
    assert_eq!(log.matches("W001").count(), 1);
    assert!(log.contains("Unused variable 'n'"));
}

#[test]
fn warning_and_panic() {
    for body in [
        "while(1){}",
        "for(;;){}",
        "int i=0;while(i<4){int i=1;i++;}",
    ] {
        let log = run(body, 5, 101);
        assert!(log.contains("W002") && log.contains("Loop exceeded 5 iterations"));
    }
}

#[test]
fn precise_limits() {
    assert!(run("int i=0;while(i<5)i++;return i;", 5, 5).is_empty());
    assert!(run("int i=0;while(i<6)i++;return i;", 5, 101).contains("panic"));
    assert!(run("int i=0;while(i<6)i++;return i;", 0, 6).is_empty());
    assert!(run("int i=9;while(i<4){}return i;", 2, 9).contains("W002"));
}

#[test]
fn nested_control_flow() {
    let body="int n=0;for(int i=0;i<3;i++){if(i==1)continue;for(int j=0;j<3;j++){if(j==2)break;n++;}} return n;";
    assert!(run(body, 3, 4).is_empty());
    assert!(run("while(1){break;}return 0;", 1, 0).is_empty());
    assert!(run("continue;", 1, 1).contains("outside a loop"));
}

#[test]
fn arithmetic() {
    for body in ["return 7%0;", "printf(\"%d %d\",1,2+(6/0));"] {
        assert!(run(body, 10, 101).contains("by zero"));
    }
    assert!(run("return (-2147483647-1)/-1;", 10, 101).contains("overflow"));
    assert!(run("return 0 && (5/0);", 10, 0).is_empty());
}

#[test]
fn spelling() {
    assert!(run("int x=1;if(x=1)return x;", 5, 1).contains("Use =="));
    assert!(run("int total=12;return totla;", 5, 1).contains("Did you mean 'total'?"));
}

#[test]
fn preview_preserves_context() {
    let log = run(r#"int total=5; printf("totla %d",totla); // totla"#, 5, 1);
    assert!(log.contains(r#"printf("totla %d",total); // totla"#));
    assert!(log.contains("^^^^^"));
    assert!(run("int total=5;return totla;", 5, 1).contains("return total;"));
    assert!(run(r#"prrintf("hello");"#, 5, 1).contains(r#"printf("hello");"#));
    assert!(!run("int cart=1;int cast=2;return cat;", 5, 1).contains("Did you mean"));
}

#[test]
fn compact_warnings() {
    let log = run("int total=1; return 0;", 5, 0);
    assert_eq!(log.lines().count(), 2);
    assert!(log.contains("'_total'"));
    assert!(run("int _total=1; return 0;", 5, 0).is_empty());
    assert_eq!(run("while(1){}", 5, 101).lines().count(), 4);
}
