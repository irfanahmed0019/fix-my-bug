use std::{fs, process::Command};
const FMB: &str = env!("CARGO_BIN_EXE_fmb");

#[test]
fn ownership_errors() {
    let file = std::env::temp_dir().join(format!("ownership-{}.c", std::process::id()));
    for (body, code) in [
        ("int *other=p;", "M001"),
        ("int x=1;free(x);", "M002"),
        ("{free(p);}", "M003"),
        ("free(p);free(p);", "M004"),
        ("free(p);return p[0];", "M006"),
        ("free(p);*p=2;", "M006"),
        ("return p;", "M007"),
    ] {
        fs::write(
            &file,
            format!("int main(){{int *p=calloc(3,sizeof(int));{body}}}"),
        )
        .unwrap();
        let out = Command::new(FMB)
            .arg("--check")
            .arg(&file)
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && log.contains(code), "{log}");
    }
    fs::remove_file(file).unwrap();
}

#[test]
fn actual_heap_cleanup() {
    let dir = std::env::temp_dir().join(format!("heap-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("trace.c"),
        r#"
#include <stdlib.h>
#include <stdio.h>
void *__real_calloc(size_t,size_t);
void __real_free(void *);
void *__wrap_calloc(size_t n,size_t size){
    if(n==999)return NULL;
    void *p=__real_calloc(n,size);
    if(p)puts("allocated");
    return p;
}
void __wrap_free(void *p){if(p)puts("freed");__real_free(p);}
"#,
    )
    .unwrap();
    for (body, count, exit) in [
        ("int *p=malloc(sizeof(int));int *b=p;int *c=b;*c=9;return *c;",1,9),
        ("int *p=malloc(sizeof(int));int *b=p;free(b);",1,0),
        ("for(int i=0;i<4;i++){int *a=calloc(3,sizeof(int));int *b=a;const int *v=b;if(i<2)continue;break;}",3,0),
        ("int *p=calloc(2,sizeof(int));int *b=p;const int *v=b;return v[2];",1,101),
        ("{int *p=malloc(sizeof(int)); *p=42;return *p;}", 1, 42),
        ("int *p=calloc(2,sizeof(int));free(p);", 1, 0),
        (
            "int *p=calloc(2,sizeof(int));p[1]=9;p[0]=p[1]+1;return *p;",
            1,
            10,
        ),
        (
            "int *p=malloc(sizeof(int));{int *p=calloc(3,sizeof(int));p[2]=9;}return *p;",
            2,
            0,
        ),
        (
            "for(int i=0;i<6;i++){int *p=malloc(sizeof(int));if(i<3)continue;break;}",
            4,
            0,
        ),
        ("int *p=calloc(2,sizeof(int));return 1+p[-1];", 1, 101),
        ("int *p=calloc(2,sizeof(int));p[2]=1;", 1, 101),
        ("int *p=calloc(0,sizeof(int));", 0, 101),
        (
            "int *p=malloc(sizeof(int));int *q=calloc(999,sizeof(int));",
            1,
            101,
        ),
        ("int *p=malloc(sizeof(int));*p=2+(5/0);", 1, 101),
        ("int *p=calloc(1,sizeof(int));while(1){}", 1, 101),
    ] {
        fs::write(dir.join("input.c"), format!("int main(){{{body}}}")).unwrap();
        let out = Command::new(FMB)
            .current_dir(&dir)
            .args(["--safe","--loop-limit", "10", "-S", "input.c"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{body} {:?}", out.stderr);
        assert!(Command::new("gcc")
            .current_dir(&dir)
            .args([
                "input.s",
                "trace.c",
                "-Wl,--wrap=calloc,--wrap=free",
                "-o",
                "run"
            ])
            .status()
            .unwrap()
            .success());
        let out = Command::new(dir.join("run")).output().unwrap();
        assert_eq!(out.status.code(), Some(exit), "{body}");
        let trace = String::from_utf8(out.stdout).unwrap();
        assert_eq!(trace.matches("allocated").count(), count, "{body}");
        assert_eq!(trace.matches("freed").count(), count, "{body}");
        fs::remove_file(dir.join("input.s")).unwrap();
    }
    fs::remove_dir_all(dir).unwrap();
}
