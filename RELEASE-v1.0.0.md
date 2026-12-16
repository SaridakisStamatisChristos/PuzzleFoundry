# PuzzleFoundry v1.0.0 — Industrial Edition

The complete offline-first, CPU-capable puzzle production and publishing suite.

## Release highlights

- Twelve premium puzzle configurations, with independently checked uniqueness and deduction evidence.
- 10,000 distinct premium puzzles passed the integrated industrial corpus qualification.
- Local production workstation: graphical generation, previews, persistent library, inventory, book design and export.
- Commercial production: verified stock, test-mode purchases, scheduled local deliveries, shared canonical deduplication and recovery.
- Paperback publishing: mixed-family books, solution appendices, embedded fonts, configurable trim sizes, full-wrap covers, preflight and manifests.
- Legacy puzzle catalogue and offline player preserved.

## Qualification

All ten integrated qualification groups passed on [23aa74d](https://github.com/SaridakisStamatisChristos/PuzzleFoundry/commit/23aa74d5afcf62afe985bc16a55f1b89f5473948). The [release merge](https://github.com/SaridakisStamatisChristos/PuzzleFoundry/commit/5240c2ce8d3559dc75e4df07c42f04cb83b2d551) preserved the qualified source tree exactly. [Full CI evidence](https://github.com/SaridakisStamatisChristos/PuzzleFoundry/actions/runs/49904683552).

Linux and Windows are required platforms. macOS remains separately tested by standard CI. Live payments, recurring billing, distributed deployment, human difficulty calibration and actual print-vendor approval are outside this release's qualification scope.

## Start

Build with Rust 1.85+ and launch the workstation with Python 3.10+:

```sh
cargo build --release -p puzzlefoundry
python workstation/server.py target/release/puzzlefoundry private/workstation
```

On Windows use puzzlefoundry.exe. See README and docs/PRINT.md for optional print dependencies.
