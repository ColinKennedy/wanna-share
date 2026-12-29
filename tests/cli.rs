use std::{fs, path::Path, process::Command};
fn git(dir: &Path, args: &[&str]) {
    let result = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

fn compare(case: &str) -> Vec<serde_json::Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(case);
    let code = match case.split_once('/').unwrap().0 {
        "good" => 0,
        "warning" => 1,
        "error" => 2,
        _ => panic!("unknown fixture group {case}"),
    };
    let first = fs::read_to_string(path.join("before.py")).unwrap();
    let second = fs::read_to_string(path.join("after.py")).unwrap();
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    git(dir, &["init", "-q"]);
    for text in [first, second] {
        fs::write(dir.join("code.py"), text).unwrap();
        git(dir, &["add", "."]);
        git(dir, &["commit", "--allow-empty", "-qm", "fixture"]);
    }
    let result = Command::new(env!("CARGO_BIN_EXE_wanna-share"))
        .args(["--base", "HEAD~1", "--json", "--fail-on-change"])
        .current_dir(dir)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(code), "{result:?}");
    if code == 2 {
        assert!(result.stdout.is_empty());
        return Vec::new();
    }
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn different_loop_names_same_predicate() {
    let results = compare("warning/diverging_filter");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["code"], "WSH101");
    assert_eq!(results[0]["peer"]["function"], "count");
}

#[test]
fn new_none_return() {
    let results = compare("warning/new_none");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["code"], "WSH102");
    assert_eq!(results[0]["peer"]["line"], 12);
}

#[test]
fn synchronized_change() {
    assert!(compare("good/synchronized").is_empty());
}

#[test]
fn separate_inputs() {
    assert!(compare("good/separate_inputs").is_empty());
}

#[test]
fn invalid_input() {
    compare("error/invalid_syntax");
}
