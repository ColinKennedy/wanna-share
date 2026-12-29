Whenever writing a new feature, look at documentation/ first. Run the checks in .github/workflows/ci.yml.
Run cargo fmt --all -- --check and cargo clippy --locked --workspace --all-targets --all-features -- -D warnings before pushing.
Open a pull request for review. Do not push changes directly to master.
