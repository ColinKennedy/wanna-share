mod config;
mod git;
mod scan;

use clap::Parser;
use serde::Serialize;
use std::{collections::BTreeMap, process::ExitCode};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(flatten)]
    options: config::Options,
    /// Earlier Git revision.
    #[arg(long)]
    base: String,
    /// Later Git revision.
    #[arg(long, default_value = "HEAD")]
    head: String,
    /// Write the complete list of findings as JSON.
    #[arg(long)]
    json: bool,
    /// Exit 1 on suggestions. Errors always exit 2.
    #[arg(long)]
    fail_on_change: bool,
}

#[derive(Clone, Serialize)]
struct Site {
    path: String,
    function: String,
    line: usize,
    expression: String,
    #[serde(skip)]
    ignored: config::Ignored,
}

#[derive(Serialize)]
struct Finding {
    code: &'static str,
    before: Site,
    after: Site,
    peer: Site,
    advice: &'static str,
}

type Key = (String, String);
#[derive(Default)]
struct Snapshot {
    filters: BTreeMap<Key, (String, Site)>,
    guards: BTreeMap<Key, Vec<Site>>,
    defaults: BTreeMap<Key, Vec<Site>>,
}

fn review(base: &Snapshot, head: &Snapshot) -> Vec<Finding> {
    let mut results = Vec::new();
    let mut stable = BTreeMap::<&str, Vec<&Site>>::new();
    for (key, (shape, _)) in &base.filters {
        if let Some((new, site)) = head.filters.get(key)
            && new == shape
            && !site.ignored.contains("WSH101")
        {
            stable.entry(shape).or_default().push(site);
        }
    }
    for (key, (shape, before)) in &base.filters {
        let Some((new, after)) = head.filters.get(key) else {
            continue;
        };
        if shape == new || after.ignored.contains("WSH101") {
            continue;
        }
        for &peer in stable.get(shape.as_str()).into_iter().flatten() {
            results.push(Finding{code:"WSH101",before:before.clone(),after:after.clone(),peer:peer.clone(),
                advice:"These filters previously matched. Test an item accepted by only one filter. Keep independent policies separate and update both only if they share the rule."});
        }
    }
    for (key, guards) in &base.guards {
        let Some(new) = head.guards.get(key) else {
            continue;
        };
        if guards.is_empty() || new.len() != guards.len() + 1 {
            continue;
        }
        let added: Vec<_> = new
            .iter()
            .filter(|s| !guards.iter().any(|g| g.expression == s.expression))
            .collect();
        if added.len() != 1
            || added[0].ignored.contains("WSH102")
            || !guards
                .iter()
                .all(|s| new.iter().any(|g| g.expression == s.expression))
        {
            continue;
        }
        let Some(old_callers) = base.defaults.get(key) else {
            continue;
        };
        for peer in head.defaults.get(key).into_iter().flatten() {
            if !peer.ignored.contains("WSH102")
                && old_callers
                    .iter()
                    .any(|s| s.function == peer.function && s.expression == peer.expression)
            {
                results.push(Finding{code:"WSH102",before:guards[0].clone(),after:added[0].clone(),peer:peer.clone(),
                    advice:"Another guard now returns None. Check whether this caller should take its None branch for the new case. Test the earlier and additional conditions separately."});
            }
        }
    }
    results
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    let mut config = config::Config::new(cli.options)?;
    let root = config::root()?;
    let results = review(
        &git::snapshot(&cli.base, &root, &mut config, true)?,
        &git::snapshot(&cli.head, &root, &mut config, false)?,
    );
    if cli.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&results).map_err(|e| e.to_string())?
        );
    } else {
        for result in &results {
            println!("{}", result.code);
            for (label, site) in [
                ("Base", &result.before),
                ("Head", &result.after),
                ("Peer", &result.peer),
            ] {
                println!(
                    "  {label} {}:{} {}  {}",
                    site.path.escape_debug(),
                    site.line,
                    site.function,
                    site.expression.escape_debug()
                );
            }
            println!("  {}", result.advice);
        }
    }
    Ok(ExitCode::from(u8::from(
        cli.fail_on_change && !results.is_empty(),
    )))
}

fn main() -> ExitCode {
    run(Cli::parse()).unwrap_or_else(|e| {
        eprintln!("wanna-share: {e}");
        ExitCode::from(2)
    })
}
