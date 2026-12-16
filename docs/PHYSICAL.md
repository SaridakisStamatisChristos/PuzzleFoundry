# Premium physical puzzle campaign

Nine configurations: 9x9 Kakuro, 11x11 cross-sums (the same rules, a different size), 6x6 arithmetic, 10x10 two-star Star Battle, 10x10 Battleships (full conventional fleet), procedural bridges (12-18 islands), 5x5 numbered Slitherlink, and 5x5 knight/king paths. Existing release untouched.

Generation uses seed-dependent witnesses, physical clue construction, local constraint propagation, and bounded single-assumption contradiction deductions. For network and fleet puzzles the finite-domain formula is a relaxation: its unique solution, established by independent finite-domain counting and SAT/RUP replay, must satisfy the full conventional topology/fleet rules. This is sound but incomplete and may reject many valid candidates. All visible explicit clues are preserved in diagrams. No singleton star regions; arithmetic cages may include visible one-cell targets.

Commands:
```sh
cargo build --release -p puzzlefoundry
target/release/puzzlefoundry physical-premium arithmetic 11100000 5 4096 puzzles
target/release/puzzlefoundry verify-physical puzzles/00001.json
target/release/puzzlefoundry pack-physical puzzles edition.zip
target/release/puzzlefoundry book-physical puzzles "Logic puzzles" edition.pdf
```

Difficulty labels are heuristic, not independently calibrated. Canonical keys reject board rotations/reflections, normalize cage/region identifiers and path reversal, and treat Kakuro/cross-sums as the same rules. General graph isomorphism and digit relabeling are not claimed. Qualification requires five independently verified and published records per family. No claim of successful qualification before actual workflow evidence. Dedicated premium exports do not yet integrate commercial feeds. 

Initial qualification passed seven configurations. Random uniformly sampled cross-sum witnesses yielded too few unique puzzles; the repaired sampler uses extreme sums (random distinct digits biased toward 1 or 9), retaining the original uniqueness and deduction requirements.

Use optional trailing `easy`, `medium` or `hard` in `physical-premium FAMILY SEED COUNT BUDGET NEW_DIR [TIER]` for bounded tier targeting; unavailable targets fail explicitly. This is not a guarantee of all tiers for each family. Deduction guides use actual cell coordinates or graph-edge endpoints. The final aggregate also runs an offline Chromium scenario for each of the nine native views, recording screenshots and synthetic timing data.
