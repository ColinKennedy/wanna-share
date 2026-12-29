# Review wanna-share findings in CI

Require a passing check before merging. When a finding is intentional, leave
a review comment explaining the changed behavior and the test that covers it.
Apply the exact label `wanna-share:safe` to acknowledge **all** findings for
the comparison. Use a [code-specific ignore](../designs/configuration.md) if
only one finding should be suppressed.

## Choose one policy

| Policy | GitHub Actions | GitLab CI | After a push or rebase |
| --- | --- | --- | --- |
| **Fresh acknowledgment (safest)** | [github.yml](github.yml) | [gitlab.yml](gitlab.yml) | Remove an existing label, review the new comparison and explicitly reapply it if safe. |
| **Standing acknowledgment (less friction)** | [github-standing.yml](github-standing.yml) | [gitlab-standing.yml](gitlab-standing.yml) | A label left on the request accepts findings on later commits too. |

Prefer fresh acknowledgment for public libraries. A standing label is easier
during repeated rebases, but trades away safety. For example, a reviewer
accepts a filter change. A later commit makes invalid input trigger a default.
The standing label accepts both changes even if nobody reviewed the fallback.

Both policies run the scanner. Exit 0 passes. Only exit 1 from
`wanna-share --fail-on-change` is eligible for acknowledgment. Installation,
Git, parsing and API errors fail the job. A label does not establish that the
code is correct. The check trusts anyone who can apply labels. Protect CI
configuration, review changes to ignore settings and retain your normal
approval requirements. A completed check cannot revoke itself when labels
change on the server.

## Install the check

1. Create the `wanna-share:safe` label and decide who may apply it. Choose
   **one** template for your host. The examples pin a binary wheel. Verify
   that your chosen version has been [released by this project](../designs/releases.md)
   before enabling it. Before the first release, replace the install step
   with installation of a trusted wheel from the project's CI artifacts.
2. **GitHub** — copy the selected file to `.github/workflows/wanna-share.yml`.
   Require **Review shared Python decisions** in your branch rules. It uses
   `pull_request` with read-only permissions and checks out the source SHA.
   Do not use `pull_request_target` to run code from a PR.
3. **GitLab** — paste the job into the root `.gitlab-ci.yml`. Enable
   [merge request pipelines](https://docs.gitlab.com/ci/pipelines/merge_request_pipelines/)
   in any existing workflow rules and include a `test` stage. Require successful
   pipelines for merges. The examples use a Linux container, full Git history
   and the [job token](https://docs.gitlab.com/ci/jobs/ci_job_token/) to read
   the MR. For forks, run in the target project only after reviewing the
   source and CI changes. The standing example requires the target remote.
4. Try an intentional finding in a test request. Check that a failed scan
   stays failed with the label, then try another commit after acknowledgment.

## Fresh acknowledgment

**GitHub.** Review the failed run, add the label and select **Re-run failed
jobs** on that run. Adding the label alone does not start a new run in this
variant. The check compares the labels from the
[original event payload](https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#github-context)
with the live PR. A [rerun](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs)
must still have the original base and head SHAs. It passes on findings only
when the label was absent then and is present now.

If a new run starts with a carried-over label, remove it. Removal triggers a
fresh check. Review that run before adding the label back and rerunning.
If the destination moved, update the branch or reopen the PR to obtain a
new comparison. Unlabeling any label triggers the check.

**GitLab.** Review the failed job, apply the label and **retry that job**.
When the MR pipeline is created, `rules:variables` records whether the
[MR labels](https://docs.gitlab.com/ci/variables/predefined_variables/)
already include the acknowledgment. A [job retry](https://docs.gitlab.com/ci/jobs/#retry-jobs)
retains this value. The job queries the live MR and verifies its diff base,
source SHA and label. The diff base is the common ancestor used for the MR
diff. It can differ from the current destination tip.

If the label was already present at pipeline creation, remove it and **start
a new MR pipeline while it is absent**. Reapplying it and retrying the old
job cannot change the saved value. Review the new pipeline's findings before
reapplying the label and retrying the new job.

## Standing acknowledgment

Both templates compare the current source and destination tips directly.
This can include changes unique to the destination since the branches
diverged. A job for an outdated source SHA refuses to act for the new one.
Use the latest pipeline. A destination-only push may not trigger a PR or MR
pipeline, so rerun if the destination advances before merging.

GitHub checks on label changes as well as PR updates. On GitLab add the
label and retry the job. The current label alone is enough to accept
findings, regardless of when it was applied. Remove it and rerun to restore
normal enforcement.
