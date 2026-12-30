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

#[test]
fn file_and_inline_ignores_are_independent() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git(root, &["init", "-q"]);
    let src = root.join("src");
    fs::create_dir(&src).unwrap();
    for side in ["before", "after"] {
        let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/warning");
        let code = fs::read_to_string(files.join(format!("new_none/{side}.py"))).unwrap();
        let code = code.replace(
            "if not raw.isdigit():",
            "if not raw.isdigit():  # noqa: WSH102",
        );
        let rules = fs::read_to_string(files.join(format!("diverging_filter/{side}.py"))).unwrap();
        fs::write(src.join("settings.py"), code).unwrap();
        fs::write(src.join("rules.py"), rules).unwrap();
        git(root, &["add", "."]);
        git(root, &["commit", "-qm", "fixture"]);
    }
    let check = |extra: &[&str], expected| {
        let out = Command::new(env!("CARGO_BIN_EXE_wanna-share"))
            .args(["--base", "HEAD~1", "--json", "--fail-on-change"])
            .args(extra)
            .current_dir(&src)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(expected), "{out:?}");
        serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout).unwrap()
    };
    assert_eq!(check(&[], 1).len(), 1);
    assert_eq!(check(&["--no-inline-ignores"], 1).len(), 2);
    fs::write(
        root.join("pyproject.toml"),
        "[tool.wanna-share.lint.per-file-ignores]\n'src/*.py'=['WSH101']",
    )
    .unwrap();
    assert!(check(&[], 0).is_empty());
    assert_eq!(check(&["--no-inline-ignores"], 1)[0]["code"], "WSH102");
    fs::write(root.join("other.toml"), "exclude=['src']").unwrap();
    assert!(check(&["--config", "../other.toml", "--no-inline-ignores"], 0).is_empty());
    assert!(check(&["--isolated", "--ignore", "WSH"], 0).is_empty());
}

#[test]
fn unchanged_file_is_still_a_peer() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    git(dir, &["init", "-q"]);
    for side in ["before", "after"] {
        let source = fs::read_to_string(format!("tests/fixtures/warning/boundary/{side}.py"))
            .unwrap()
            .replace("\r\n", "\n");
        let (first, second) = source.split_once("\n\n\n").unwrap();
        fs::write(dir.join("search.py"), first).unwrap();
        fs::write(dir.join("export.py"), second).unwrap();
        git(dir, &["add", "."]);
        git(dir, &["commit", "-qm", "fixture"]);
    }
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_wanna-share"))
            .args(["--base", "HEAD~1"])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap()
    };
    let output = run(&[]);
    assert!(output.status.success());
    let message = String::from_utf8(output.stdout).unwrap();
    println!("{message}");
    assert!(message.contains("Peer export.py:2 published"));
    assert_eq!(run(&["--strict"]).status.code(), Some(1));
}
