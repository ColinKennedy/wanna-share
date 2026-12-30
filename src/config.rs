//! Resolve local review policy once per directory, before reading Python blobs.
use clap::Args;
use globset::{GlobBuilder, GlobMatcher};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashMap},
    fs, io,
    path::{Path, PathBuf},
    rc::Rc,
};

const TOOL: &str = "wanna-share";
const CODES: &[&str] = &["WSH101", "WSH102"];

#[derive(Args)]
pub struct Options {
    /// Use one pyproject.toml or standalone settings file for all inputs.
    #[arg(long, global = true, conflicts_with = "isolated")]
    config: Option<PathBuf>,
    /// Skip configuration discovery.
    #[arg(long, global = true)]
    isolated: bool,
    /// Also ignore these codes or prefixes (comma-separated).
    #[arg(long, global = true, value_delimiter = ',')]
    ignore: Vec<String>,
    /// Also skip files or directories matching this glob. Repeatable.
    #[arg(long, global = true)]
    exclude: Vec<String>,
    /// Report findings even when suppressed in the Python source.
    #[arg(long, global = true)]
    pub no_inline_ignores: bool,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
struct Settings {
    exclude: Vec<String>,
    extend_exclude: Vec<String>,
    lint: Lint,
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
struct Lint {
    select: Option<Vec<String>>,
    ignore: Vec<String>,
    per_file_ignores: BTreeMap<String, Vec<String>>,
    extend_per_file_ignores: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Copy, Default)]
pub struct Ignored(u64);

impl Ignored {
    const ALL: Self = Self((1 << CODES.len()) - 1);

    pub fn all(self) -> bool {
        self.0 == Self::ALL.0
    }
    pub fn contains(self, code: &str) -> bool {
        let index = CODES
            .iter()
            .position(|c| *c == code)
            .expect("registered rule");
        self.0 & (1 << index) != 0
    }
    pub fn add(&mut self, other: Self) {
        self.0 |= other.0;
    }
    pub fn prefix(selector: &str) -> Self {
        let mut result = Self::default();
        for (i, code) in CODES.iter().enumerate() {
            if selector == "ALL" || (!selector.is_empty() && code.starts_with(selector)) {
                result.0 |= 1 << i;
            }
        }
        result
    }
    fn parse(selectors: &[String]) -> Result<Self, String> {
        let mut result = Self::default();
        for selector in selectors {
            let mask = Self::prefix(selector);
            if mask.0 == 0 {
                return Err(format!("unknown {TOOL} rule or category {selector:?}"));
            }
            result.add(mask);
        }
        Ok(result)
    }
}

struct Pattern {
    glob: GlobMatcher,
    basename: bool,
    ignored: Ignored,
}

impl Pattern {
    fn new(pattern: &str, ignored: Ignored) -> Result<Self, String> {
        let normalized = pattern.replace('\\', "/");
        let value = normalized.trim_end_matches('/');
        if value.is_empty() {
            return Err("empty file pattern".to_owned());
        }
        let glob = GlobBuilder::new(value.trim_start_matches("./"))
            .literal_separator(true)
            .case_insensitive(cfg!(windows))
            .build()
            .map_err(|e| e.to_string())?
            .compile_matcher();
        Ok(Self {
            glob,
            basename: !value.contains('/'),
            ignored,
        })
    }

    fn matches(&self, path: &Path) -> bool {
        path.ancestors().any(|part| {
            if self.basename {
                part.file_name()
                    .is_some_and(|name| self.glob.is_match(name))
            } else {
                self.glob.is_match(part)
            }
        })
    }
}

#[derive(Default)]
struct Policy {
    root: PathBuf,
    ignored: Ignored,
    patterns: Vec<Pattern>,
}

impl Policy {
    fn compile(root: &Path, settings: Settings) -> Result<Self, String> {
        let mut ignored = Ignored::parse(&settings.lint.ignore)?;
        if let Some(select) = settings.lint.select {
            ignored.add(Ignored(Ignored::ALL.0 & !Ignored::parse(&select)?.0));
        }
        let mut patterns = Vec::new();
        for pattern in settings.exclude.into_iter().chain(settings.extend_exclude) {
            patterns.push(Pattern::new(&pattern, Ignored::ALL)?);
        }
        for (pattern, codes) in settings
            .lint
            .per_file_ignores
            .into_iter()
            .chain(settings.lint.extend_per_file_ignores)
        {
            patterns.push(Pattern::new(&pattern, Ignored::parse(&codes)?)?);
        }
        Ok(Self {
            root: root.to_owned(),
            ignored,
            patterns,
        })
    }

    fn read(file: &Path, explicit: bool) -> Result<Option<Self>, String> {
        let text = match fs::read_to_string(file) {
            Err(e) if !explicit && e.kind() == io::ErrorKind::NotFound => return Ok(None),
            other => other.map_err(|e| e.to_string())?,
        };
        let doc: toml::Table = toml::from_str(&text).map_err(|e| e.to_string())?;
        let table = match doc.get("tool").and_then(|tool| tool.get(TOOL)) {
            Some(table) => table.clone(),
            None if !explicit => return Ok(None),
            None if doc.contains_key("tool") || file.ends_with("pyproject.toml") => {
                return Err(format!("missing [tool.{TOOL}]"));
            }
            None => toml::Value::Table(doc),
        };
        let settings: Settings = table
            .try_into()
            .map_err(|e: toml::de::Error| e.to_string())?;
        Self::compile(file.parent().unwrap(), settings).map(Some)
    }

    fn for_path(&self, path: &Path) -> Ignored {
        let relative = path.strip_prefix(&self.root).unwrap_or(path);
        let mut result = self.ignored;
        for pattern in &self.patterns {
            if pattern.matches(relative) {
                result.add(pattern.ignored)
            }
        }
        result
    }
}

pub struct Config {
    cli: Policy,
    fixed: Option<Rc<Policy>>,
    directories: HashMap<PathBuf, Rc<Policy>>,
    pub no_inline_ignores: bool,
}

impl Config {
    pub fn new(options: Options) -> Result<Self, String> {
        let cwd = fs::canonicalize(".").map_err(|e| e.to_string())?;
        let fixed = if let Some(path) = options.config {
            let path = cwd
                .join(&path)
                .canonicalize()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            Some(Rc::new(
                Policy::read(&path, true)
                    .map_err(|e| format!("{}: {e}", path.display()))?
                    .unwrap(),
            ))
        } else if options.isolated {
            Some(Rc::default())
        } else {
            None
        };
        let cli = Policy::compile(
            &cwd,
            Settings {
                exclude: options.exclude,
                lint: Lint {
                    ignore: options.ignore,
                    ..Lint::default()
                },
                ..Settings::default()
            },
        )?;
        Ok(Self {
            cli,
            fixed,
            directories: HashMap::new(),
            no_inline_ignores: options.no_inline_ignores,
        })
    }

    fn discover(&mut self, dir: &Path) -> Result<Rc<Policy>, String> {
        if let Some(policy) = &self.fixed {
            return Ok(policy.clone());
        }
        if let Some(policy) = self.directories.get(dir) {
            return Ok(policy.clone());
        }
        let path = dir.join("pyproject.toml");
        let policy = if let Some(settings) =
            Policy::read(&path, false).map_err(|e| format!("{}: {e}", path.display()))?
        {
            Rc::new(settings)
        } else if let Some(parent) = dir.parent()
            && !dir.join(".git").exists()
        {
            self.discover(parent)?
        } else {
            Rc::default()
        };
        self.directories.insert(dir.to_owned(), policy.clone());
        Ok(policy)
    }

    pub fn ignored(&mut self, path: &Path) -> Result<Ignored, String> {
        let policy = self.discover(path.parent().ok_or("expected a file path")?)?;
        let mut result = policy.for_path(path);
        result.add(self.cli.for_path(path));
        Ok(result)
    }
}

/// Find the checkout root even when invoked inside a subdirectory.
/// A bare repository has no working files, so use its directory instead.
pub fn root() -> Result<PathBuf, String> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return fs::canonicalize(".").map_err(|e| e.to_string());
    }
    let path = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    fs::canonicalize(path.trim_end_matches(['\r', '\n'])).map_err(|e| e.to_string())
}

pub struct Suppressions {
    file: Ignored,
    lines: HashMap<usize, Ignored>,
}

impl Suppressions {
    pub fn read(
        file: Ignored,
        disabled: bool,
        source: &str,
        tokens: &[ruff_python_ast::token::Token],
    ) -> Self {
        use ruff_text_size::Ranged;
        let mut result = Self {
            file,
            lines: HashMap::new(),
        };
        if disabled || !source.contains('#') {
            return result;
        }
        let mut cursor = 0;
        let mut line = 1;
        for token in tokens.iter().filter(|t| t.kind().is_comment()) {
            let offset = usize::from(token.start());
            let preceding = &source[cursor..offset];
            line += preceding.bytes().filter(|c| *c == b'\n').count();
            cursor = offset;
            let Some(mask) = directive(&source[token.range()]) else {
                continue;
            };
            let standalone = preceding.rsplit('\n').next().unwrap().trim().is_empty();
            result
                .lines
                .entry(line + usize::from(standalone))
                .or_default()
                .add(mask);
        }
        result
    }
    pub fn at(&self, line: usize) -> Ignored {
        let mut ignored = self.file;
        if let Some(mask) = self.lines.get(&line) {
            ignored.add(*mask)
        }
        ignored
    }
}

fn directive(comment: &str) -> Option<Ignored> {
    let lower = comment.strip_prefix('#')?.trim().to_ascii_lowercase();
    let text = lower.split('#').next()?.trim();
    let codes = if let Some(rest) = text.strip_prefix("noqa") {
        if rest.is_empty() {
            return Some(Ignored::ALL);
        }
        rest.trim().strip_prefix(':')?
    } else {
        let rest = text
            .strip_prefix(TOOL)?
            .trim()
            .strip_prefix(':')?
            .trim()
            .strip_prefix("ignore")?
            .trim();
        if rest.is_empty() {
            return Some(Ignored::ALL);
        }
        rest.strip_prefix('[')?.strip_suffix(']')?
    };
    let mut ignored = Ignored::default();
    for code in codes.split(',') {
        ignored.add(Ignored::prefix(&code.trim().to_ascii_uppercase()));
    }
    Some(ignored)
}
