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
    #[arg(long, visible_alias = "strict")]
    fail_on_change: bool,
}

#[derive(Clone, Serialize)]
struct Site {
    path: String,
    function: String,
    line: usize,
    expression: String,
    #[serde(skip)]
    identity: u64,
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

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct Filter {
    iterable: String,
    predicate: String,
}

type Key = (String, String);
#[derive(Default)]
struct Snapshot {
    filters: BTreeMap<Key, (Filter, Site)>,
    guards: BTreeMap<Key, Vec<Site>>,
    defaults: BTreeMap<Key, Vec<Site>>,
}

const FILTER_ADVICE: &str = "These filters previously matched. Test an item accepted by only one filter. Keep independent policies separate and update both only if they share the rule.";
const CALLER_ADVICE: &str = "Another guard now returns None. Check which branch this caller takes for the new case. Test the earlier and additional conditions separately.";

fn review(base: &Snapshot, head: &Snapshot) -> Vec<Finding> {
    let mut results = Vec::new();
    // Index by the previous rule, then by the rule each member now uses.
    let mut groups = BTreeMap::<&Filter, BTreeMap<&Filter, Vec<(&Site, &Site)>>>::new();
    for (key, (old, before)) in &base.filters {
        if let Some((new, after)) = head.filters.get(key)
            && old.iterable == new.iterable
            && !after.ignored.contains("WSH101")
        {
            groups
                .entry(old)
                .or_default()
                .entry(new)
                .or_default()
                .push((before, after));
        }
    }
    for (old, variants) in groups {
        for (&shape, members) in &variants {
            if shape == old {
                continue;
            }
            for (&other, peers) in &variants {
                if other != old && other <= shape {
                    continue;
                }
                for &(before, after) in members {
                    for &(_, peer) in peers {
                        results.push(Finding {
                            code: "WSH101",
                            before: before.clone(),
                            after: after.clone(),
                            peer: peer.clone(),
                            advice: FILTER_ADVICE,
                        });
                    }
                }
            }
        }
    }
    for (key, guards) in &base.guards {
        let (Some(new), Some(old_callers), Some(callers)) = (
            head.guards.get(key),
            base.defaults.get(key),
            head.defaults.get(key),
        ) else {
            continue;
        };
        if new.len() <= guards.len() {
            continue;
        }
        // Preserve all prior guards in order. Replacements need different evidence.
        let mut remaining = guards.iter().peekable();
        let mut added = Vec::new();
        for guard in new {
            if remaining
                .next_if(|g| g.identity == guard.identity)
                .is_none()
            {
                added.push(guard);
            }
        }
        if remaining.next().is_some() {
            continue;
        }
        for after in added {
            if after.ignored.contains("WSH102")
                || guards.iter().any(|g| g.identity == after.identity)
            {
                continue;
            }
            for peer in callers {
                if !peer.ignored.contains("WSH102")
                    && old_callers
                        .iter()
                        .any(|s| s.function == peer.function && s.identity == peer.identity)
                {
                    results.push(Finding {
                        code: "WSH102",
                        before: guards[0].clone(),
                        after: after.clone(),
                        peer: peer.clone(),
                        advice: CALLER_ADVICE,
                    });
                }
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

#[cfg(test)]
mod fixtures;
