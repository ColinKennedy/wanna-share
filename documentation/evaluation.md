# Small comparison on Windows

Use the [diverging filter](../tests/fixtures/warning/diverging_filter) and
[new None return](../tests/fixtures/warning/new_none) examples. Commit the
two before.py files as rules.py and settings.py respectively. Replace them
with their corresponding after.py files and commit again. The first edit adds an archive condition only in search. The other gives
lookup an additional None guard while read still defaults on None.

| Tested tool | Command | Observed result |
| --- | --- | --- |
| [ICCheck 0.10.0](https://github.com/salab/iccheck) | `iccheck -f HEAD~1 -t HEAD --log-level info --fail-code 3` | Three chunks in two files, no inconsistent changes. Same result with --micro. |
| [CodeClone 2.0.3](https://github.com/orenlab/codeclone) | `codeclone --min-loc 1 --min-stmt 1 --changed-only --diff-against HEAD~1 .` | Zero function clones and zero block clones. Set PYTHONUTF8=1 on Windows. |
| [Towel 2.0.1](https://pypi.org/project/code-towel/) | `towel preview .` | Failed importing the Unix resource module on Windows. No detection result. |
| wanna-share | `wanna-share --base HEAD~1` | WSH101 at rules.py line 2, peer line 6. WSH102 at settings.py line 4, peer line 12. |

These are two targeted fixtures. They establish gaps in the tested
configurations only. [CrossHair](https://crosshair.readthedocs.io/en/latest/contracts.html)
checks explicit contracts. No contract was supplied or evaluated here.


## Synthetic throughput

Three Windows release runs of 0.1.0 comparing two committed trees with
--json took 3.36, 3.28 and 3.42 seconds. Each tree has 1,000 Python files
of about 1,000 lines each. Each file contains 200 simple functions calling
read and parse. The head adds a bare early return in the first function.
There are no matching rule candidates. This measures scanning both trees
on a local disk. It does not exercise many matching filters or estimate
the cost of producing a large report.
