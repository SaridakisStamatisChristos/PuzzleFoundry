# v1.0 integrated release qualification

The authoritative gate is .github/workflows/v1-integrated-release.yml. It calls the existing reusable workflows from the same commit, including:

- 100 corpus shards of 100 puzzles (10,000 distinct verified premium records).
- Premium Sudoku, Nonogram, Killer Sudoku and physical format/tier qualifications.
- The legacy 27-preset catalogue, calibration fixture tests and browser regressions.
- All twelve commercial configurations, concurrent reservation checks and storefront tests.
- Three paperback editions, embedded-font and ink-bound preflight.
- Real-browser workstation generation, inventory, preview, export and mixed-family print edition.
- Linux and Windows Rust build and test matrix.

The final verdict runs even when a gate fails. All ten required job groups must succeed; the artifact v1-release-verdict binds the decision to the exact Git SHA. A skipped or cancelled job is not a pass. Standard CI still independently exercises macOS; per the operator's prior instruction macOS runner stalls do not block this qualification, and macOS support must not be claimed for an untested revision.

Version 1.0.0 is a release candidate until this workflow succeeds and a release is explicitly published. No automatic merge, tag, release, live payment or deployment is performed. The corpus uses representative tiers, supplemented by the separate tier gates. No human calibration or vendor certification is implied. Local filesystem/operator recovery limitations remain documented.
