//! Read blobs from the two commits without checking out or importing either tree.
use crate::Snapshot;
use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Command, Stdio},
};

fn git(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    String::from_utf8(output.stdout).map_err(|e| format!("expected UTF-8 from git: {e}"))
}

fn resolve(revision: &str) -> Result<String, String> {
    let id = git(&[
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{revision}^{{commit}}"),
    ])
    .map_err(|e| format!("cannot resolve {revision:?}: {e}"))?;
    Ok(id.trim().to_owned())
}

// One request at a time keeps the pipe bounded and avoids a Git process per blob.
fn read_blob(input: &mut impl Write, output: &mut impl BufRead, id: &str) -> io::Result<String> {
    writeln!(input, "{id}")?;
    input.flush()?;
    let mut header = String::new();
    output.read_line(&mut header)?;
    let size = header
        .trim_end()
        .strip_prefix(&format!("{id} blob "))
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or_else(|| io::Error::other(format!("unexpected git cat-file header: {header:?}")))?;
    let mut bytes = vec![0; size];
    output.read_exact(&mut bytes)?;
    let mut end = [0];
    output.read_exact(&mut end)?;
    if end[0] != b'\n' {
        return Err(io::Error::other("invalid git blob delimiter"));
    }
    String::from_utf8(bytes).map_err(io::Error::other)
}

pub fn snapshot(
    rev: &str,
    root: &std::path::Path,
    config: &mut crate::config::Config,
    base: bool,
) -> Result<Snapshot, String> {
    let tree = git(&["ls-tree", "-rz", "--full-tree", &resolve(rev)?])?;
    let mut child = Command::new("git")
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut input = child.stdin.take().expect("piped");
    let mut output = BufReader::new(child.stdout.take().expect("piped"));
    let mut snapshot = Snapshot::default();
    let result = tree
        .split_terminator('\0')
        .try_for_each(|entry| -> Result<(), String> {
            let (info, path) = entry.split_once('\t').ok_or("invalid tree entry")?;
            if !info.starts_with("100") || !path.ends_with(".py") {
                return Ok(());
            }
            let ignored = config.ignored(&root.join(path))?;
            if ignored.all() {
                return Ok(());
            }
            let id = info.split_whitespace().nth(2).ok_or("missing blob id")?;
            let text =
                read_blob(&mut input, &mut output, id).map_err(|e| format!("{rev}:{path}: {e}"))?;
            crate::scan::file(
                path,
                &text,
                &mut snapshot,
                ignored,
                base || config.no_inline_ignores,
            )
            .map_err(|e| format!("{rev}:{path}: {e}"))
        });
    drop(input);
    drop(output);
    let status = child.wait().map_err(|e| e.to_string())?;
    result?;
    if !status.success() {
        return Err(format!("git cat-file: {status}"));
    }
    Ok(snapshot)
}
