# Configure wanna-share

Use the nearest ancestor `pyproject.toml` containing `[tool.wanna-share]`
for each file. Search stops at the checkout root. Both versions use the
configuration on disk, so local policy edits take effect before committing.
Paths are relative to the file defining them.

```toml
[tool.wanna-share]
exclude = ["generated", "third_party/vendor"]

[tool.wanna-share.lint]
select = ["ALL"]
ignore = []

[tool.wanna-share.lint.per-file-ignores]
"src/compat.py" = ["WSH101"]
"tests/**/*.py" = ["WSH102"]
"legacy" = ["WSH"]
```

- `WSH101` selects a rule. `WSH` selects the current category. Numeric
  prefixes such as `WSH10` also work. `ALL` covers every rule.
- `select` defaults to all rules. `ignore` removes rules globally. Every
  matching per-file entry contributes ignores. Ignores win. Unknown selectors
  in configuration are errors.
- A bare name matches a file or directory at any depth. A directory includes
  its descendants. Use `*` within one component and `**` across directories.
  `extend-exclude` and `lint.extend-per-file-ignores` add patterns.
- Excluded files and files with all rules disabled skip analysis. Partial
  suppression leaves other rules and Python syntax checks active. Filtered
  findings do not appear in text or JSON and cannot trigger exit 1.

A suppression on either the changed site or the peer removes that pair. Put the comment on the line containing the filter or guard expression.

## One line

On the reported line in the newer version, use `# noqa: WSH101` or
`# wanna-share: ignore[WSH101]`. Either also works as a standalone
comment immediately above the line. Separate multiple selectors with commas.
A bare `# noqa` or `# wanna-share: ignore` suppresses all rules on that line.
Prefer tool-specific comments when a general noqa would silence other linters.
The parser recognizes Python comments, including trailing comments, and
ignores directive-like text in strings.

## One invocation

`--config PATH` uses one pyproject or a standalone TOML file with top-level
settings and a `[lint]` table. `--isolated` disables discovery. Use only one.
`--ignore WSH101,WSH102` and repeated `--exclude GLOB` add ignores and
exclusions. CLI paths are relative to the working directory.
`--no-inline-ignores` shows findings suppressed by comments.
