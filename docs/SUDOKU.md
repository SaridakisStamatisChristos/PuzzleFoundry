# Premium classic Sudoku
The original seeded generator retains its original clue-removal acceptance and legacy difficulty labels. Premium generation uses a separately exposed exact technique tier: beginner = naked singles only; easy = hidden singles; medium = locked candidates or subsets; hard = fish or wings; expert = bounded binary alternating implication chains. These labels describe the strongest deduction used by this deterministic solver, not a proof of minimum possible technique or human time. Chains are signed candidate paths of at most 16 implications, replayed against the current candidate state. No recursive trial or solution lookahead is used by the grader. Generation may use search to construct and certify boards.
```sh
cargo build --release -p puzzlefoundry
target/release/puzzlefoundry sudoku-premium hard 7000000 20 4096 hard-puzzles
target/release/puzzlefoundry verify-sudoku hard-puzzles/00001.json
target/release/puzzlefoundry pack hard-puzzles hard.zip
target/release/puzzlefoundry book hard-puzzles "Hard Sudoku" 6x9 hard.pdf
```
All accepted premium records contain independent MRV/Algorithm X uniqueness evidence, checked RUP proof, complete deduction trace, exact standard canonical key, rotational clue symmetry, nonempty row/column/box clue coverage, redundancy counts (single clues and rotational pairs), technique histogram and longest chain. Redundancy is reported rather than claiming absolute clue minimality. The bounded sampler returns an explicit failure if the requested tier/count cannot be reached; no fallback to another tier. The premium qualification workflow targets 20 puzzles per tier and checks cross-tier canonical uniqueness and publication output. No human calibration or competitive comparison claim.
