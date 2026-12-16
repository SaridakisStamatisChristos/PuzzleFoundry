# Product implementation status

## Core campaign (initial implementation; CI pending)
- Finite-domain DSL: all-different, sums, less-than; no connectivity or general SAT compilation yet.
- Exact MRV search; separate Algorithm X Sudoku checker and row-prefix picture checker. Not incremental CDCL or proof logging.
- Seeded symmetry-preserving generation for number placement and picture grids; themed binary inputs via library. Number sampler uses randomized MRV backtracking, not uniform sampling.
- Deduction-only traces: naked/hidden singles and picture-line overlap. No advanced human techniques or empirical calibration yet.
- Parallel batches, in-batch canonical deduplication, JSON, SVG, CLI.

## Remaining
- Incremental proof-producing SAT, proof checker, generalized independent verification, expanded rule language and fuzzing.
- Full canonical equivalence and persistent catalogue, quality/aesthetic rules and resource budgets.
- Additional catalogue genres, calibrated difficulty and advanced techniques.
- Print-vendor PDF/font qualification and cover templates, remote feed scheduler/transport, web player, site, checkout, privacy-preserving calibration.
- 10,000-puzzle qualification run, benchmark, visual/print testing, release, commercial deployment.

## Publishing campaign (implemented; CI pending)
- Vector PDF 1.4 output, 6x9 and letter interiors with instructions/answers, deterministic stored ZIP packs.
- Persistent shared-root delivery registry, local file drops and duplicate rejection across customers; no remote transport or calendar scheduler.
- PDF fonts are standard Helvetica, not embedded. No KDP acceptance claim.

## Proof campaign (CI pending)
- CNF compiler for existing finite-domain rules and picture grids; bounded proof-producing DPLL and independent RUP checker; opt-in proof export/replay for both built-in genres.
- Still missing: incremental first-UIP CDCL, external DRAT/LRAT compatibility, automatic proof requirement for production exports, connectivity rules, compiler fuzzing and qualification.

## Human grading expansion (CI pending)
- Persistent candidate masks, naked and hidden singles, pointing/claiming locked candidates, naked pairs/triples and row/column X-Wing.
- Trace records assignments and eliminations separately, with supporting cells. Five heuristic difficulty levels; chains, coloring, uniqueness techniques and empirical calibration remain outstanding.
