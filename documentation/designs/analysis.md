# Comparing decisions

Both rules use uniquely named module-level functions at the same path and
name across revisions. Git supplies regular tracked UTF-8 .py files through
one cat-file batch process per revision. Ruff parses one file at a time.
Unchanged files can hold the missing companion edit, so both complete trees
are scanned. Invalid syntax or encoding aborts the comparison. Runtime and
I/O grow with the two trees. A widely repeated filter can produce many pairs.

## WSH101

For functions with exactly one comprehension filter, compare the iterable
name and the structure of attribute tests joined with and, or and not.
Replace only the simple loop variable with a placeholder. Require at least
one attribute. Ignore calls, comparisons and ambiguous forms. For each
changed filter, report any matching base peer whose normalized filter stays
unchanged, including peers in other files.

For example, search adds a test for archived packages and count still uses
the previous condition. Check an archived, enabled, current package against
both. Shared spelling alone cannot establish that the rules belong together.

## WSH102

Look for one additional direct if guard returning explicit None while earlier
such guards remain. Show an earlier guard, the additional guard and a caller
with the same None test in both revisions. The caller must assign the direct
call to a name and immediately test that name with is None in the same module.
Reviews should check what the caller does with the new input.

Guard identities use source spelling. Renames, imported calls, methods and
indirect flows can be missed. Shadowed names and unreachable guards can
produce misleading matches. Neither rule establishes intent or reachability.
