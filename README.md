# wanna-share

Review Python filters that used to match and new paths to None in a shared
function. This Rust CLI compares committed trees without importing Python.

Install from Git with Rust available, or download the wheel for your platform
from [CI](https://github.com/ColinKennedy/wanna-share/actions/workflows/ci.yml).
After the [first PyPI release](documentation/designs/releases.md), install
with `python -m pip install wanna-share`.

```sh
python -m pip install "git+https://github.com/ColinKennedy/wanna-share.git"
wanna-share --base origin/main --head HEAD
wanna-share --base HEAD~1 --json --fail-on-change
```

The head defaults to HEAD. Fetch both commits in CI. By default the command
exits 0 on success. Use `--fail-on-change` for exit 1 on findings. Errors exit
2. JSON is an array. Treat source snippets as untrusted data.

Read the [matching rules](documentation/designs/analysis.md) and
[tool comparison](documentation/evaluation.md) before acting on suggestions.

[Configure file and rule ignores](documentation/designs/configuration.md)
in `pyproject.toml`, or suppress one finding with `# wanna-share: ignore[WSH101]`.
