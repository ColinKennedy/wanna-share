# Python packages

Cargo.toml supplies the version for the CLI and Maturin. Binary wheels
install the Rust executable directly. Building from source requires Rust.
CI runs on pull requests. A Linux job checks formatting, denies Clippy
warnings and tests the version script. Separate jobs run tests on Linux and
Windows. Package jobs verify installation on Linux, macOS and Windows.

## Versions

`Cargo.toml` holds the version. Each pull request needs one that is newer than
the branch it merges into.

- CI raises the minor version by committing to the pull request branch. Run
  `git pull` before your next push.
- GitHub holds the checks for that commit until you select **Approve workflows
  to run** on the pull request. To skip this, add a `VERSION_BUMP_TOKEN` secret:
  a fine-grained token for this repository with **Contents: Read and write**.
- To release a patch or major version, set it yourself. CI keeps any newer
  version.
- The **Version bumped** check fails if the version is not newer.

CI cannot push to forks, and cannot bump a branch that is behind a newer
version. Update the branch first, or bump it yourself:

```shell
git fetch --tags origin
python scripts/version.py bump origin/master
```

## What happens after a merge

The `release.yml` workflow runs once on master. It finds every version that has
no tag. For each one it builds wheels and an sdist, checks that the installed
CLI reports that version, creates the tag and GitHub Release, and uploads to
PyPI.

If a run fails, re-run its failed jobs. You can also start the workflow by hand
to release anything that still has no tag.

## PyPI setup

The trusted publisher for wanna-share names owner ColinKennedy, repository
wanna-share, workflow release.yml and environment pypi. The GitHub environment must
allow deployments from master. No PyPI token is stored in GitHub.
