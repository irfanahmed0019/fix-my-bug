use std::process::Command;

fn run(args: &[&str]) -> (String, String) {
    let result = Command::new(env!("CARGO_BIN_EXE_fmb"))
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result);
    (
        String::from_utf8(result.stdout).unwrap(),
        String::from_utf8(result.stderr).unwrap(),
    )
}

#[test]
fn student_rules() {
    let (_, plain) = run(&["--check", "examples/logic.c"]);
    assert_eq!(plain.matches("warning[").count(), 5);
    let (_, log) = run(&[
        "--audit",
        "--check",
        "--count",
        "5",
        "--pass-mark",
        "40",
        "examples/logic.c",
    ]);
    for n in 3..=9 {
        assert!(log.contains(&format!("W00{n}")));
    }
    let (output, log) = run(&["--count", "5", "--pass-mark", "40", "examples/fixed.c"]);
    assert!(log.is_empty(), "{log}");
    assert_eq!(
        output,
        "Total: 250\nAverage: 50\nPassed: 4\nFailed: 1\nHighest: 70\nLowest: 30\n"
    );
}

#[test]
fn gcc_mode() {
    let (output, _) = run(&["--gcc", "examples/compat.c"]);
    assert_eq!(output, "5.0\n");
    let (output, _) = run(&["--gcc", "--check", "examples/compat.c"]);
    assert!(output.is_empty());
    for args in [
        ["--gcc", "--check", "examples/broken.c"],
        ["--gcc", "--tokens", "examples/compat.c"],
    ] {
        assert!(!Command::new(env!("CARGO_BIN_EXE_fmb"))
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    }
}
