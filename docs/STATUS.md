# Product implementation status

## Core campaign (initial implementation; CI pending)
- Finite-domain DSL: all-different, sums, less-than; no connectivity or general SAT compilation yet.
- Exact MRV search; separate Algorithm X Sudoku checker and row-prefix picture checker. Not incremental CDCL or proof logging.
- Seeded symmetry-preserving generation for number placement and picture grids; themed binary inputs via library. Number sampler is a randomized orbit of a base solution, not uniform sampling.
- Deduction-only traces: naked/hidden singles and picture-line overlap. No advanced human techniques or empirical calibration yet.
- Parallel batches, in-batch canonical deduplication, JSON, SVG, CLI.

## Remaining
- Incremental proof-producing SAT, proof checker, generalized independent verification, expanded rule language and fuzzing.
- Full canonical equivalence and persistent catalogue, quality/aesthetic rules and resource budgets.
- Additional catalogue genres, calibrated difficulty and advanced techniques.
- Vector PDF, ZIP packs, book interiors, daily feed, web player, site, checkout, privacy-preserving calibration.
- 10,000-puzzle qualification run, benchmark, visual/print testing, release, commercial deployment.
