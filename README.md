# wanna-share

Did a change leave another Python decision behind? This Rust CLI compares
two commits and points to the other filter or caller worth testing.

## A score of five

Both functions used to include packages with a score of five. Only the
shortlist changed.

```diff
 # search.py
 def shortlist(packages, candidates):
-    return [p for p in packages if p.score >= 5]
+    return [p for p in packages if p.score > 5]

 # export.py
 def published(packages):
     return {item.name for item in packages if item.score >= 5}
```

Running `wanna-share --base HEAD~1` prints

```text
WSH101
  Base search.py:2 shortlist  p.score >= 5
  Head search.py:2 shortlist  p.score > 5
  Peer export.py:2 published  item.score >= 5
  These filters previously matched. Test an item accepted by only one filter. Keep independent policies separate and update both only if they share the rule.
```

Should export still include that package? If yes, document the distinction
in a test. If both operations implement the same policy, update both.

**WSH102** checks the other direction. A [lookup](tests/fixtures/warning/new_none/after.py)
now returns `None` for malformed input. An unchanged caller silently uses
`10` where it used to raise `ValueError`. Test missing and malformed inputs separately.

## Run locally

Install from a checkout with Rust available or download a platform wheel
from [PR artifacts](https://github.com/ColinKennedy/wanna-share/actions/workflows/ci.yml).
After the [first release](documentation/designs/releases.md), use
`python -m pip install wanna-share`.

```sh
python -m pip install .
wanna-share --base origin/main --head HEAD
wanna-share --base HEAD~1 --json --strict
```

Fetch both commits. The head defaults to HEAD. Findings are advisory by
default. `--strict` (also `--fail-on-change`) exits 1 on findings. Analysis
errors exit 2. JSON is an array and can contain untrusted source text.

- [Matching rules and examples](documentation/designs/analysis.md)
- [Configuration and inline ignores](documentation/designs/configuration.md)
- [GitHub and GitLab review workflows](documentation/adoption/README.md)
- [Comparison with existing tools](documentation/evaluation.md)
