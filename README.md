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
