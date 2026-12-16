# Premium Killer Sudoku
True 9x9 cage-only puzzles, no given digits and no singleton cages. A seeded complete Sudoku witness is partitioned into orthogonally connected cages of 2–4 distinct digits. Every accepted puzzle has a complete non-guessing deduction trace, an exact finite-domain count of one and independently verified blocked CNF RUP proof against the original Sudoku/cage constraints. Cage tables enumerate all distinct sum combinations, not just the sampled witness. Canonicalization rejects D4 rotations/reflections and digit complements. Derived 45-rule innies and outies are recomputed from the cage partition and not trusted as original proof axioms. Outie deductions use sum bounds without incorrectly imposing distinctness on unrelated cells. Hard adds naked subsets of size 2–4. Three targeted tiers require the lower solver to stall; human difficulty remains uncalibrated.
 
```sh
cargo build --release -p puzzlefoundry
target/release/puzzlefoundry killer-premium easy 9100000 5 4096 puzzles
target/release/puzzlefoundry verify-killer puzzles/00001.json
target/release/puzzlefoundry pack-killer puzzles edition.zip
target/release/puzzlefoundry book-killer puzzles "Killer Sudoku" 6x9 edition.pdf
```
Native cage diagrams, offline player and step-by-step elimination guides preserve the original proof-bearing JSON. Existing generic variant, feed and commerce formats are unchanged. No live commercial deployment or empirical human calibration claim. Initial qualification targets five puzzles per tier.

Initial easy qualification passed; medium/hard encountered CDCL clause widths above the unchanged 128-literal proof bound. Conflict analysis now minimizes propagated literals by their reason DAG before checking that bound; every learned clause still undergoes independent RUP replay. Proof resource exhaustion rejects the candidate with no verdict rather than accepting or aborting the batch. The solver's original exhaustive and randomized differential tests remain in the regular CI gate.
