# Python packages

Cargo.toml supplies the version for the CLI and Maturin. Binary wheels
install the Rust executable directly. Building from source requires Rust.
CI runs on pull requests only. A Linux job checks formatting and denies
Clippy warnings. Separate jobs run tests on Linux and Windows. Package
jobs verify installation on Linux, macOS and Windows.

Before the first release, register a [pending PyPI trusted publisher](https://pypi.org/manage/account/publishing/)
for wanna-share with owner ColinKennedy, repository wanna-share, workflow
release.yml and environment pypi. Restrict the GitHub environment to
release tags. Only the publishing job receives an OIDC token.

To release, update Cargo.toml and Cargo.lock together in a pull request.
After review and passing checks, merge the PR and publish a GitHub Release
with a matching vMAJOR.MINOR.PATCH tag on the reviewed commit. The release
workflow rebuilds the distributions, verifies that the installed CLI version
matches the tag and publishes the tested packages. A tag push alone does
not trigger publication.
