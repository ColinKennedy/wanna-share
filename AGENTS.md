Whenever writing a new feature, look at documentation/ first. Run the checks in .github/workflows/ci.yml.
Run cargo fmt --all -- --check and cargo clippy --locked --workspace --all-targets --all-features -- -D warnings before pushing.
Open a pull request for review. Do not push changes directly to master.

Place each Python comparison in `tests/fixtures/<outcome>/<case>/` with
`before.py` and `after.py`. Use `good` for no findings, `warning` for advisory
findings and `error` for inputs that prevent analysis.
