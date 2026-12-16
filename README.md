# PuzzleFoundry

Offline-first, CPU-capable mathematical puzzle production and publishing. PuzzleFoundry v1.0 brings together proof-gated premium generation, a local production workstation, a static storefront, shared commercial inventory and print-edition production.

## Quick start

Requires Rust 1.85+ and Python 3.10+.

```sh
cargo test --workspace
cargo build --release -p puzzlefoundry
python workstation/server.py target/release/puzzlefoundry private/workstation
```

On Windows use `target/release/puzzlefoundry.exe`. The workstation opens in a local browser. See [workstation instructions](docs/WORKSTATION.md). Full print editions require the local dependencies described in [PRINT.md](docs/PRINT.md).

## Premium catalogue

Twelve production configurations: classic Sudoku, Nonogram, Killer Sudoku, Kakuro, Cross Sums, arithmetic cages, Star Battle, Battleships, Bridges, Slitherlink, Knight Path and King Path. Existing base and custom presets are preserved.

```sh
target/release/puzzlefoundry sudoku-premium medium 7000000 5 4096 sudoku
target/release/puzzlefoundry verify-sudoku sudoku/00001.json
target/release/puzzlefoundry pack-sudoku sudoku sudoku.zip
target/release/puzzlefoundry book-sudoku sudoku "Sudoku collection" 6x9 sudoku.pdf
```

See [Sudoku](docs/SUDOKU.md), [Nonograms](docs/NONOGRAM.md), [Killer Sudoku](docs/KILLER.md), and [physical puzzles](docs/PHYSICAL.md). All exports require successful proof/verification gates. Difficulty classifications describe implemented deduction techniques, not empirically calibrated human solve times. Canonicalization rejects duplicates within supported equivalence classes, not arbitrary graph isomorphisms.

## Production tools

- [Print editions](docs/PRINT.md): mixed-family books, cover design, embedded fonts, preflight and manifests.
- [Commercial inventory and delivery](docs/INDUSTRIAL-COMMERCE.md): proof-checked stock, test-mode purchases, scheduled local deliveries, shared canonical ledger.
- [Proof semantics and limits](docs/PROOFS.md).
- [Offline player](player/README.md).
- [Release qualification](docs/RELEASE.md).

Build a verified static storefront with:

```sh
python scripts/build_public_site.py target/release/puzzlefoundry public-edition
python -m http.server 8000 --directory public-edition
```

Open http://localhost:8000/site/. Checkout is disabled by default; live payments, recurring billing and public hosting are not included. Do not serve private workspaces publicly.

## Release evidence

The integrated release workflow runs all dedicated industrial gates, premium tier qualifications, legacy catalogue regression tests and Linux/Windows builds at one commit. A successful commit-bound verdict is required before publication. Earlier qualification evidence is historical and does not substitute for this verdict. macOS remains separately tested by standard CI. Actual print vendor approval and empirical human difficulty calibration are outside automated qualification.
