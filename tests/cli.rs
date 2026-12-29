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

fn compare(first: &str, second: &str, code: i32) -> Vec<serde_json::Value> {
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

const OLD: &str = include_str!("fixtures/old/rules.py");
const NEW: &str = include_str!("fixtures/new/rules.py");
#[test]
fn different_loop_names_same_predicate() {
    let results = compare(OLD, NEW, 1);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["code"], "WSH101");
    assert_eq!(results[0]["peer"]["function"], "count");
}
#[test]
fn new_none_return() {
    let results = compare(
        include_str!("fixtures/old/settings.py"),
        include_str!("fixtures/new/settings.py"),
        1,
    );
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["code"], "WSH102");
    assert_eq!(results[0]["peer"]["line"], 12);
}
#[test]
fn synchronized_change() {
    assert!(
        compare(
            OLD,
            &NEW.replace("item.deprecated", "item.deprecated and not item.archived"),
            0
        )
        .is_empty()
    );
}
#[test]
fn separate_inputs() {
    assert!(compare(&OLD.replace("item in packages", "item in projects"), NEW, 0).is_empty());
}
#[test]
fn invalid_input() {
    compare(OLD, "def (", 2);
}
