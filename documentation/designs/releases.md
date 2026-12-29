# Python packages

Cargo.toml supplies the version for the CLI and Maturin. Binary wheels
install the Rust executable directly. Building from source requires Rust.
Every branch push and PR checks formatting, denies Clippy warnings, runs
tests and verifies installation on Linux, macOS and Windows.

Before the first release, register a [pending PyPI trusted publisher](https://pypi.org/manage/account/publishing/)
for wanna-share with owner ColinKennedy, repository wanna-share, workflow
release.yml and environment pypi. Restrict the GitHub environment to
release tags. Only the publishing job receives an OIDC token.

To release, update Cargo.toml and Cargo.lock together and push a matching
vMAJOR.MINOR.PATCH tag on a reviewed commit. The release workflow reruns
CI and checks the tag against the installed version before publishing the
tested wheels and source archive. Ordinary pushes leave artifacts on GitHub.
