use super::*;
use std::fs;

#[test]
fn every_python_pair_matches_its_outcome() {
    for group in ["good", "warning", "error"] {
        for entry in fs::read_dir(format!("tests/fixtures/{group}")).unwrap() {
            let dir = entry.unwrap().path();
            let case = dir.file_name().unwrap().to_str().unwrap();
            let parse = |side: &str| {
                let mut tree = Snapshot::default();
                let source = fs::read_to_string(dir.join(format!("{side}.py"))).unwrap();
                scan::file(
                    "code.py",
                    &source,
                    &mut tree,
                    config::Ignored::default(),
                    false,
                )?;
                Ok::<_, String>(tree)
            };
            let pair = (parse("before"), parse("after"));
            if group == "error" {
                assert!(pair.0.is_err() ^ pair.1.is_err(), "{case}");
                continue;
            }
            let results = review(&pair.0.unwrap(), &pair.1.unwrap());
            let expected = match (group, case) {
                ("good", _) => vec![],
                (_, "boundary" | "both_diverge" | "state" | "diverging_filter") => vec!["WSH101"],
                (_, "new_none" | "reversed_none" | "unchanged_caller_only") => vec!["WSH102"],
                (_, "multiple_paths") => vec!["WSH102"; 4],
                _ => panic!("set expected findings for {case}"),
            };
            assert_eq!(
                results.iter().map(|r| r.code).collect::<Vec<_>>(),
                expected,
                "{case}"
            );
            if case == "unchanged_caller_only" {
                assert_eq!(results[0].peer.function, "valid");
            }
        }
    }
}
