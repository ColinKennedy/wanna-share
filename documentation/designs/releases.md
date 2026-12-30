# Python packages

Cargo.toml supplies the version for the CLI and Maturin. Binary wheels
install the Rust executable directly. Building from source requires Rust.
CI runs on pull requests. A Linux job checks formatting and denies Clippy
warnings. Separate jobs run tests on Linux and Windows. Package jobs verify
installation on Linux, macOS and Windows. The version job fails unless the
Cargo.toml version is newer than every released `v*.*.*` tag, so each pull
request updates Cargo.toml and Cargo.lock together.

Every merge to master releases the written version. The release workflow
creates the matching tag, then starts itself on that tag because the pypi
environment only accepts release tags. The tagged run rebuilds the
distributions, verifies that the installed CLI version matches the tag,
publishes to PyPI and creates the GitHub Release. Only the publishing job
receives an OIDC token.

PyPI needs a [trusted publisher](https://pypi.org/manage/account/publishing/)
for wanna-share with owner ColinKennedy, repository wanna-share, workflow
release.yml and environment pypi. Before the first release, register it as a
pending publisher.

If publishing fails, fix the cause and re-run the failed jobs of the tagged
run.
