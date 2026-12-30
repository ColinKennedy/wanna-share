# Large repository evaluation

Measure wall time and peak memory on fresh repositories. Index facts by
Git blob ID, reusing unchanged files between snapshots. Keep file paths in
the lookup so identical blobs retain all callers. Compare the complete
report against a full scan before enabling reuse. Include independently
evolving rules and changed defaults in a blind review.
