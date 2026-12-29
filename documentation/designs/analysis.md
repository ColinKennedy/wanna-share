# Comparing decisions

Both rules pair uniquely named module-level functions by path and name.
Git supplies complete tracked UTF-8 Python files through one cat-file batch
process per revision. Ruff parses each module without importing it.
An untouched file can contain a peer, so both trees are scanned. Invalid
syntax or encoding in a selected file stops analysis.

## WSH101 · Filters diverge

Group functions with a single comprehension filter by their original
iterable name and predicate. Normalize only the simple iteration variable.
Keep the order of attribute tests, boolean operations and negation. Single
comparisons can use a string, number, boolean or None on the right.
The predicate must include an attribute. Calls and ambiguous filters are skipped.

Partition each group by its new predicate. Report each pair spanning
different partitions once. If one member kept the old rule it appears as
the peer. If both changed, either member can serve as the peer. Changing
the iterable breaks the historical match. Identical names across files
can still refer to different collections.

## WSH102 · A new route to None

A helper retains all earlier top-level guards returning None in order and
adds a distinct one. A guard body contains just a bare return or return None.
For each additional guard, show one earlier example and each unchanged
caller that explicitly distinguishes None. Check both inputs before
changing any default.

The caller tests a direct same-module call or a name assigned that call
immediately beforehand. Typed assignments, either operand order and both
`is None` and `is not None` count. Structural hashes of the assignment and
whole if statement include arguments, fallback code and else branches.
Formatting and comments do not affect them. A parameter shadowing the
helper disqualifies the call. Other rebinding, decorators and unreachable
paths can still mislead. Imported functions, methods, exception handlers
and indirect data flow are outside the rule.

## Fixture decisions

The [fixture suite](../../tests/fixtures) checks each before/after pair.
A warning requests review. A good pair means there is insufficient evidence
to intervene. An error means the comparison could not complete.

| Outcome | Change | Reason |
| --- | --- | --- |
| Warning WSH101 | [Threshold tightens](../../tests/fixtures/warning/boundary) | An item on the boundary gets different decisions. |
| Warning WSH101 | [Both change differently](../../tests/fixtures/warning/both_diverge) | Editing both filters still leaves inconsistent thresholds. |
| Good | [Coordinated edit](../../tests/fixtures/good/coordinated_boundary) | Both accept the same inputs. |
| Good | [Different collection](../../tests/fixtures/good/different_source) | The old pairing no longer has the same evidence. |
| Warning WSH102 | [Two guards and two callers](../../tests/fixtures/warning/multiple_paths) | Four combinations need coverage. |
| Warning WSH102 | [One caller adjusts](../../tests/fixtures/warning/unchanged_caller_only) | Only the unchanged caller remains a candidate. |
| Good | [New fallback](../../tests/fixtures/good/changed_fallback) or [different argument](../../tests/fixtures/good/changed_argument) | The caller decision changed too. |
| Good | [Replaced guard](../../tests/fixtures/good/replaced_guard) | The old path may have disappeared. |
| Error | Invalid syntax in [base](../../tests/fixtures/error/invalid_base) or [head](../../tests/fixtures/error/invalid_syntax) | Returning no findings would hide a failed parse. |

Runtime grows with both trees and output can grow quadratically for a
widely repeated filter that splits into several groups. See the [synthetic benchmark](../evaluation.md) and the
[large-repository evaluation plan](../plans/scale.md).
