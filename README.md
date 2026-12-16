# PuzzleFoundry

CPU-first mathematical puzzle production. The first core supports classic number placement and binary picture grids, deterministic generation, two exact solution counters per genre, deduction-only grading, JSON, and vector SVG.

## Build and run

Requires Rust 1.85+.

```sh
cargo test --workspace
cargo run -p puzzlefoundry -- generate number 42 10 4 number-pack
cargo run -p puzzlefoundry -- generate picture 42 10 4 picture-pack
cargo run -p puzzlefoundry -- verify number-pack/00001.json
cargo run -p puzzlefoundry -- grade number-pack/00001.json
cargo run -p puzzlefoundry -- render number-pack/00001.json puzzle.svg
```

Output directories must not exist. Each accepted puzzle has a JSON record, puzzle SVG and solution SVG. Seeds and canonical keys are included. No GPU or external service is needed at runtime.

## Evidence contract

Uniqueness uses finite-domain enumeration and independent Algorithm X for number placement, and line propagation/search plus row-prefix enumeration for pictures. Both must count exactly one and agree on the witness. The JSON certificate is a replayable verification record, not a proof log. Grading currently uses singles and line overlap; difficulty thresholds are uncalibrated. Canonicalization covers dihedral symmetries and digit relabeling, not full Sudoku equivalence or persistent cross-customer deduplication.

See [implementation status](docs/STATUS.md) for what remains.

## Local publishing
```sh
cargo run -p puzzlefoundry -- pdf number-pack/00001.json puzzle.pdf
cargo run -p puzzlefoundry -- book number-pack "Number puzzles" 6x9 book.pdf
cargo run -p puzzlefoundry -- pack number-pack number.zip
cargo run -p puzzlefoundry -- feed deliveries customer-a 2026-12-16 number-pack/00001.json
```

Vector PDF uses standard Helvetica, with no external renderer; font embedding, print-vendor validation and cover templates are not yet provided. Feed delivery is local, with a persistent manifest registry under a shared root; scheduling and remote transport are not included. A stale lock or staging directory after a crash requires operator inspection. The number sampler uses randomized MRV search rather than a single base-grid orbit; it is not uniform.

## Checkable uniqueness proofs
```sh
cargo run -p puzzlefoundry -- prove number-pack/00001.json uniqueness.json
cargo run -p puzzlefoundry -- check-proof number-pack/00001.json uniqueness.json
```
See [proof semantics and limits](docs/PROOFS.md).

Number grading now records assignments and candidate eliminations from singles, locked candidates, naked pairs/triples and X-Wing. Five heuristic score bands are not a measured solve-time model.

## Custom rule puzzles and initial variant presets
```sh
cargo run -p puzzlefoundry -- generate-variant diagonal 7 diagonal.json
cargo run -p puzzlefoundry -- verify-custom diagonal.json
cargo run -p puzzlefoundry -- generate-custom examples/ordered-cage.rules 2 1 7 0 custom.json
cargo run -p puzzlefoundry -- verify-custom custom.json
```
Presets: `diagonal`, `thermometer`, `killer`, `jigsaw` (4x4). The JSON path includes a checked RUP proof and rule-indexed deduction trace. Custom variants are not yet integrated with the built-in publishing formats.

ZIP packs and local feed records now embed checked uniqueness proofs; book interiors also require proof success before output. Verify a published JSON with `cargo run -p puzzlefoundry -- check-published FILE`. Raw generation remains a draft stage.

Allowed-tuple DSL syntax: `table 0 1 2 : 1,1,2 1,2,3 2,1,3`. Additional initial presets: `arrow`, `cage-arithmetic`, `cross-sum`, `star-placement`. These clue-assisted models are not yet full conventional puzzle layouts.

Custom variants can be published as coordinate grids with complete rule sheets:
```sh
cargo run -p puzzlefoundry -- generate-variant-batch arrow 42 10 arrow-pack
cargo run -p puzzlefoundry -- render-custom arrow-pack/00001.json arrow.svg
cargo run -p puzzlefoundry -- pack-custom arrow-pack arrow.zip
cargo run -p puzzlefoundry -- book-custom arrow-pack "Arrow puzzles" 6x9 arrow.pdf
```
The generic renderer is intentionally not a claim of genre-specific print design. It checks the proof and CLI also replays the deduction trace and independent count.

Classic Sudoku canonical keys are now versioned `number-v2` and cover band/stack permutations, rows/columns within each, transpose and digit relabeling. Historical local feed records are re-keyed from their puzzle payload during duplicate checks. General rule-isomorphism detection remains outstanding.

## Offline player
Serve the repository with `python -m http.server 8000` and open `http://localhost:8000/player/`. Import generated JSON or try the built-in samples. No external API or automatic analytics. See [player documentation](player/README.md).

Larger presets: diagonal-9, thermometer-9, killer-9, arrow-9, jigsaw-9, cage-arithmetic-6, cross-sum-6, star-placement-8. Existing small variants remain available. CDCL is now the default for publishing proofs, retaining the independent RUP checker and reference DPLL library.

## Corpus qualification
`cargo run --release -p puzzlefoundry -- qualify number 1000000 1000 2 evidence` generates, recounts, grades and checks uniqueness proofs for a shard. The 10,000-puzzle workflow aggregates five shards per initial genre and rejects global duplicates. See `.github/workflows/qualification.yml`.

Graph connectivity DSL: `connected 2 0 1 2 : 0-1 1-2` requires the nonempty set of cells with value 2 to induce a connected subgraph on the listed undirected links (maximum 64 vertices). Other values are inactive. The 10,000-puzzle corpus passed at checkpoint `80b387e` ([evidence](https://github.com/SaridakisStamatisChristos/PuzzleFoundry/actions/runs/49798409311)).

Graph presets: `loop-3`, `knight-path`, `king-path` use the edge-selection format (1 absent, 2 present) with explicit edge-to-vertex rule sheets. They require a single connected loop or Hamiltonian path, not disconnected subtours.

Initial fleet and bridge presets: `ships-4` (one domino and two singleton ships on 4x4 board), `bridges-8` (eight islands, bridge counts, crossing exclusion and connectivity). Both use explicit rule-sheet encodings and may retain givens; native graphical editions remain future work.

Conventional clue-only presets: `kakuro-4` (black clue cells and distinct-digit runs) and `star-battle-5` (connected regions, one star per row/column/region, no touching). Neither inserts answer givens in playable cells. Bounded sampling can fall back to a known valid fixture; batch uniqueness remains mandatory.

Full catalogue qualification: `python3 scripts/qualify_catalogue.py target/release/puzzlefoundry catalogue --count 3 --seed 7` after release build. This covers all 25 configurations, proof replay, archives, books and independent browser validation; no claim of cross-genre isomorphism detection.

## Storefront and delivery
A static catalogue is available in `site/` (serve repository root, then open /site/). Checkout is disabled by default; merchant-provided hosted links are optional. See [storefront setup](site/README.md) and [daily delivery](docs/DELIVERY.md). No live payment or fulfillment integration is configured.

Larger clue-only configurations: `kakuro-7` (connected 7x7 staircase) and `star-battle-8` (8x8, one star per region/row/column). Both require checked uniqueness without answer givens. The latter initially uses singleton regions and is not a two-star competition format. The extended catalogue gate now covers 27 configurations.

## Premium physical puzzles
See [physical puzzle campaign](docs/PHYSICAL.md).

## Premium Sudoku

See [Premium Sudoku](docs/SUDOKU.md).

## Premium Nonograms

See [Premium Nonograms](docs/NONOGRAM.md).

## Premium Killer Sudoku

See [Killer Sudoku](docs/KILLER.md). Medium and hard qualification pending.
