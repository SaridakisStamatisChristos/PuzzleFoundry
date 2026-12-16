# Product implementation status

## Core campaign (initial implementation; CI pending)
- Finite-domain DSL: all-different, sums, less-than; no general connectivity rule yet; CNF compilation implemented below.
- Exact MRV search; separate Algorithm X Sudoku checker and row-prefix picture checker. Separate CNF proof backend implemented below; not incremental CDCL.
- Seeded symmetry-preserving generation for number placement and picture grids; themed binary inputs via library. Number sampler uses randomized MRV backtracking, not uniform sampling.
- Deduction-only traces: picture-line overlap and expanded number techniques below; no empirical calibration.
- Parallel batches, in-batch canonical deduplication, JSON, SVG, CLI.

## Remaining
- Incremental first-UIP CDCL, expanded rule language and fuzzing, broader proof qualification.
- Full canonical equivalence and persistent catalogue, quality/aesthetic rules and resource budgets.
- Additional catalogue genres, calibrated difficulty and advanced techniques.
- Print-vendor PDF/font qualification and cover templates, remote feed scheduler/transport, web player, site, checkout, privacy-preserving calibration.
- 10,000-puzzle qualification run, benchmark, visual/print testing, release, commercial deployment.

## Publishing campaign (implemented; CI pending)
- Vector PDF 1.4 output, 6x9 and letter interiors with instructions/answers, deterministic stored ZIP packs.
- Persistent shared-root delivery registry, local file drops and duplicate rejection across customers; no remote transport or calendar scheduler.
- PDF fonts are standard Helvetica, not embedded. No KDP acceptance claim.

## Proof campaign (CI pending)
- CNF compiler for existing finite-domain rules and picture grids; bounded proof-producing DPLL and independent RUP checker; proof export/replay for both built-in genres.
- Still missing: incremental first-UIP CDCL, external DRAT/LRAT compatibility, connectivity rules, compiler fuzzing and qualification.

## Human grading expansion (CI pending)
- Persistent candidate masks, naked and hidden singles, pointing/claiming locked candidates, naked pairs/triples and row/column X-Wing.
- Trace records assignments and eliminations separately, with supporting cells. Five heuristic difficulty levels; chains, coloring, uniqueness techniques and empirical calibration remain outstanding.

## Rule-defined catalogue expansion (CI pending)
- Custom finite-domain puzzle interchange, randomized model sampling, clue removal with no-guess constraint trace, exact finite-domain count and independently checked CNF uniqueness proof.
- Four initial 4x4 presets: diagonal, thermometer (two-cell increasing segments), killer (horizontal two-cell sum cages), connected jigsaw regions. Separate JSON CLI; not yet integrated with SVG/PDF/book/feed/player, nor a full 9x9 variant catalogue.
- General rule canonical key sorts rules and indices but does not detect isomorphism. Custom deduction traces are not calibrated human difficulty grades.

## Publication proof gate (CI pending)
- Packs, book interiors and local feed delivery require valid RUP proofs in addition to deduction grading. Pack/feed JSON embeds the proof; book generation checks but does not embed it in PDF. Raw generation and standalone SVG/PDF remain draft outputs with dual enumeration only.

## Qualification repair
- Previous run 49785827159 compiled but failed custom preset tests with an unsatisfiable jigsaw region map. Independent Python enumeration of all 576 order-4 Latin squares found 0 solutions for the old map and 144 for the replacement connected map. Regression tests retain both exact counts; the replacement requires CI qualification.

## Incremental SAT campaign (CI pending)
- Added append-only first-UIP CDCL reference backend, nonchronological backtracking, retained RUP learning, independent proof validation, exhaustive 3-variable full-clause differential tests and incremental brute-force comparisons. Existing production proof path remains DPLL pending qualification. Watched literals, retractable assumptions, restarts and performance work remain.

## Extensional rules and additional variants (CI pending)
- Bounded allowed-tuple tables in DSL, exact domain propagation, CNF compilation and normalized rule keys. Enables arrow sums, mixed arithmetic cages and local exclusion constraints.
- Added arrow (4x4), cage-arithmetic (4x4), rectangular cross-sum (4x4 with domain 1..9) and one-star-per-row/column placement (5x5). These are initial rule-defined clue-assisted variants, not full conventional Kakuro or region-based Star Battle layouts. All currently use custom JSON proof/trace output.

## Custom publishing integration (CI pending)
- Custom batch generation, exact proof and trace replay at publication boundary, generic coordinate grid and complete rule-sheet SVG/PDF, ZIP packs and book interiors with solutions. Generic rule sheets are faithful but do not yet provide native graphical cage/arrow/region notation, calibrated difficulty, remote feeds or full cross-genre deduplication.

## Watched-literal CDCL (CI pending)
- Two watched literals, queued propagation, explicit assertion after first-UIP backjump, randomized brute-force differential tests and optional CLI proof path. Production DPLL is retained until qualification. Full-clause branch selection, no temporary assumptions or restarts yet.

## Sudoku canonicalization v2 (CI pending)
- Exact lexicographic canonical form under all 3,359,232 standard positional symmetries and arbitrary digit relabeling, with safe prefix pruning. Exhaustive unpruned comparison and transformed-grid fixtures added. Feed migration recomputes prior keys from historical payloads and accepts legacy incoming canonical records. Custom-rule general isomorphism still not covered.

## Offline player (CI pending)
- Dependency-free browser player for both built-in and all rule-defined JSON formats. Independent completed-board constraint validation, clue-preserving edits, undo/reset, optional witness hints, keyboard navigation and manual anonymous timing export. Local static hosting; no automatic telemetry, proof verification in browser, deployment, paid storefront or browser E2E qualification yet.

## Full-size variants and CDCL promotion (CI pending)
- Previous checkpoint fa153579 passed all three platforms (run 49788207508). Promote watched CDCL to publication proof generation; independent RUP checking unchanged, reference DPLL remains available.
- Added five 9x9 number variants (diagonal, thermometer, killer, arrow, jigsaw), 6x6 cage arithmetic and rectangular cross-sum, 8x8 star placement. Preserve smaller presets. Larger variants retain digit givens and sound deduction gates; cross-sum/star formats remain simplified rather than conventional blocked/region formats. Full-size batch throughput and advanced difficulty qualification not yet established.

## Graphical notation (CI pending)
- Shared SVG/PDF vector overlays for connected region partitions, diagonals, sum cages, recognized two-cell arithmetic cages, nonoverlapping thermometers and path arrows. Overlays derive from actual constraints, not solely genre names; unsupported/overlapping patterns retain complete explicit rule sheets. Native blocked cross-sum and star-symbol/region presentation still missing. No external print acceptance claim.

## Corpus qualification workflow (execution pending)
- Ten deterministic non-overlapping seed shards: 5,000 number puzzles + 5,000 picture puzzles. Each accepted puzzle is independently recounted, graded, proof-produced and RUP-checked; evidence rows and completion summary are archived. Global aggregate rejects missing shards, incorrect counts, invalid seed intervals and repeated canonical keys. This verifies initial two genres only; no throughput claim or 10,000-puzzle result until the workflow finishes. Evidence rows summarize verification, not full proof payloads; reproduce from seeds to replay.

## Corpus proof repair (qualification pending)
- Run 49797059349: all five picture shards succeeded; all five number shards failed at CDCL proof budget exhaustion; aggregate skipped. No accepted corpus claim.
- Root-level literals removed from learned clauses, with independent RUP verification and explicit width/count diagnostics. Sudoku publication now uses existing human deduction traces only as untrusted proof hints: derive each via RUP or a lifted checked CDCL refutation, then independently replay the complete proof against the original blocked CNF. No proof/count/work limits increased; no puzzles dropped or seed changes. Qualification reports exact failing seed and regression tests cover 40 cases from the original shard seed ranges. Full identical 10,000-puzzle workflow retriggered.

## Corpus qualification succeeded
- Exact checkpoint 80b387e6415230f69cf852ee3e9c8c624b8cf6df, workflow 49798409311: ten shards and aggregate succeeded, 10,000 canonical distinct puzzles (5,000 each). Number heuristic difficulty distribution: medium 3840, hard 1106, expert 52, fiendish 2; picture medium 5000. Per 1000 puzzle shard: number 9.694–13.230 s, picture 3.059–8.370 s (reported runner wall times, no hardware-normalized benchmark claim).

## Graph connectivity (CI pending)
- Nonempty induced connectivity of cells carrying a specified value, arbitrary undirected graph up to 64 vertices. Exact BFS acceptance, possible-component and mandatory-articulation propagation, independent bounded layered-reachability CNF, canonical rule encoding, browser validation and explicit rule sheet. Exhaustive small graph and proof tests added.

## Edge-selection graph presets (CI pending)
- Single 8-edge loop on a 3x3 lattice, fixed-endpoint Hamiltonian knight path on a 4x3 board and king path on a 3x3 board. Edge variables, exact degree and induced line-graph connectivity, seeded path sampling, clue removal and independent checked SAT proof. Explicit edge-to-vertex mapping in published rule sheets; generic browser editor and PDF/SVG grid, not a conventional graphical edge editor yet. Three new initial puzzle types (13 total); no commercial-size graph corpus qualification yet.

## Graph compilation repair
- Run 49799209507 failed before tests on all platforms with Rust E0689 (ambiguous numeric type in graph layout abs_diff). Explicit usize dimensions/endpoints fix the reported error. Existing graph tests and proof gates retained.

## Fleet and bridge presets (CI pending)
- Ships: 4x4 occupancy board, fleet of one domino and two singleton ships, no diagonal contact, exact occupied adjacency count, row/column clues. Bridges: eight perimeter islands, zero-to-two bridges per link, two potentially crossing interior links with exclusion, exact island degrees and connected active links. Both use explicit auxiliary variables, exact finite-domain count and independently replayed SAT proof. These are small clue-assisted rule-sheet puzzles, not yet conventional graphical editions. Added two initial genre types (15 total). Tests use seeds 7 and 42; new CI pending.

## Graph diagrams (CI pending)
- SVG and PDF include a native vertex-and-link diagram for exactly recognized loop and path rules. Solid selected edges, dashed excluded edges and omitted unknown edges; solution diagrams draw selected edges only. Original edge-variable grid/rule sheets remain complete. Rendering test ensures puzzle diagrams do not reveal hidden witness edges. Ships/bridges still use rule-sheet editions; graph-native interactive player not yet implemented.

- Run 49806464907 found a second E0689 in fleet diagonal-contact construction; ranges now explicitly usize. No gate removed.

## Conventional clue-only formats (CI pending)
- Previous checkpoint 7285dfc passed Linux, Windows and macOS (runs 49806767833, 49806756545).
- Added conventional blocked 4x4 Kakuro (six runs, exact distinct-sum tuples, no white-cell givens), and 5x5 one-star-per-row/column/connected-region Star Battle (no givens, king-neighbor exclusion). Bounded randomized generation with known feasible fallback; exact enumeration, trace replay and independent guided RUP verification mandatory. Not a large-format catalogue or uniform sampler. Small layout recognition verifies exact models, not only names.

## Native clue-only publishing (CI pending)
- Recognized Kakuro and Star Battle rules now produce single-page vector SVG/PDF editions (black split clue cells and irregular regions/star glyphs); no answer values in puzzle views. All other models retain explicit rule sheets. Render smoke and no-hidden-digit tests added. Native browser editing not yet specialized.

## Full catalogue qualification workflow (execution pending)
- 25 configurations (2 base + 23 custom), three accepted puzzles per configuration, 75 total. Checks distinct canonical keys within each configuration, independent Rust counts/proofs and deduction gates, checked published JSON through both Rust and independent browser validators, SVG XML, ZIP CRC and PDF header/trailer, and book production. Fail closed if any configuration cannot deliver the requested count. This is a separate catalogue gate, not a 75-puzzle replacement for the already completed 10,000-puzzle run. PDF checks are structural, not visual or print-vendor approval.

## Catalogue qualified
- e6eb4ca: 25 configurations, 75 puzzles, full catalogue run 49809330637 succeeded.
## Native browser player (CI pending)
- Exact rule recognition for loop/knight/king, clue-only Kakuro and Star Battle. Native black clue cells, region boundaries/star marks and graph visualization with editable link list; generic model editor retained as fallback. Witness data only used for explicit hints. Node recognition regression tests and catalogue-native recognition gate. Browser DOM automation still outstanding.

## Mixed daily feed scheduling (CI pending)
- Base/custom local publishing shares one deduplication ledger with legacy-key checking, proof replay and atomic per-customer delivery. UTC-date scheduler validates existing delivery manifests/proofs and retries canonical duplicate candidates using deterministic seeds. Added mixed ledger and twice-run CI smoke. No network dispatch or payment actions; private root and operator-managed schedule required. Cross-genre isomorphism detection remains outside this ledger's key semantics.

## Static storefront (CI pending)
- Local static catalogue with free player entry, four proposed product categories and strict operator-provided Stripe-hosted URL validation. No checkout enabled, no deployed site, no payment verification or fulfillment service. Tests reject malformed and lookalike domains. Commercial operation remains unqualified and requires actual merchant configuration and secure fulfillment.

## Isolated public storefront edition (qualification pending)
- Existing storefront checkpoint 440e0f6 preserved (Linux/Windows jobs succeeded, macOS cancelled). Added proof-gated sample generation, downloadable SVG/PDF/ZIP assets, checksum manifest, explicit static public-file allowlist and CI artifact build. Five free sample presets, no private delivery inputs, no payment or hosting actions. Live checkout, verified fulfillment, commercial terms and actual deployment still require merchant setup.

## Test-mode commerce boundary (CI pending)
- Public storefront qualification 49816415922 passed. Added signed raw-body webhook verification, independent Stripe test-session/line-item lookup, fixed-price allowlist, durable idempotent SQLite order queue, proof-gated private ZIP worker and expiring hashed bearer-token access with integrity checks and operator revocation. Mock paid-order-to-download smoke workflow. No live Stripe mode, subscriptions, automatic customer authentication/email, or unified daily/commercial ledger; no deployment. Manual refunds/dispute reconciliation remains necessary.

## Offline calibration pipeline (CI pending)
- Canonical IDs now in base published ZIP JSON; player optionally exports v2 hashed puzzle ID and random attempt identifier. Verified reference index, strict record filtering, per-puzzle medians, preset/size/score-scheme stratification, monotone curves and disjoint puzzle holdout MAE versus a constant baseline. Insufficient-data gates and fixture-only labels. No genuine human observations yet, no production regrading; empirical calibration remains unestablished.

## Larger clue-only formats (CI pending)
- Added connected staircase Kakuro-7 (16 white cells, 12 runs) and 8x8 one-star-per-row/column/region Star Battle, no white-cell/board answer givens. Seeded bounded sampling with independently prototyped clue-only fixtures; 8x8 initial generator favors singleton regions and is not advanced two-star format. Shared exact-model SVG/PDF and offline browser layouts generalized; daily feed and commerce preset registries extended. Catalogue workflow now covers 27 configurations and 81 puzzles. Existing 25-configuration evidence retained.

## Native fleet and bridge publishing (CI pending)
- Shared exact rule constructors/recognizers for ships-4 and bridges-8; generator semantics preserved. Single-page native vector diagrams display fleet row/column counts, known ship/water cells and auxiliary border clues; bridge islands, degree labels, known multiplicities and active-only clues. Unknown witness values remain hidden. Native browser still uses generic rule editor for these two presets. Added SVG/PDF smoke gates and instruction wrapping; visual vendor approval not claimed.

## Native fleet and bridge browser editor (CI pending)
- Exact model recognition, native 4x4 ship cells and margins, island-degree graph and editable bridge-count links. Auxiliary variables derived deterministically from visible player inputs, with fixed auxiliary clues preserved and explicit in rules/link labels. Full independent browser rule validator remains authoritative. Cross-language smoke tests reconstruct hidden variables from checked witness and reject incomplete input. Larger-layout checkpoint 650bc24 passed catalogue (27 configs, 81 puzzles), regular matrix, storefront and commerce; no interactive DOM automation claim.

## Unified paid/daily deduplication (CI pending)
- One Rust filesystem reservation ledger and exclusive lock across daily and one-time purchases; proof-gated immutable purchased records, shared canonical key set, deterministic recovery after interrupted SQL publication, database-to-root binding, fail-closed legacy migration boundary. End-to-end mock test covers both cross-channel collision directions and reservation recovery. Scope is same local shared root, exact existing canonical equivalences; public samples/books and arbitrary isomorphic custom models remain outside this guarantee.

## One-time entitlement claim boundary (CI pending)
- Operator-authorized hashed one-time claims, atomic exchange for expiring private download tokens, concurrent replay tests, expiration/revocation/pruning, bounded loopback HTTP handlers, no URL secrets or redirect-following claim client, actual loopback claim/download test. Still requires external authenticated customer identity and trusted delivery of claim codes; no live payment or production public deployment.

## Release qualification with real headless browser (execution pending)
- Shared paid/daily reservation workflow 49822911487 passed; latest entitlement workflow 49823175147 passed. Added a dedicated release workflow joining Rust workspace tests, all 27 catalogue configurations, storefront build, mock commerce, calibration tests and actual Chromium DOM interaction across nine presets. Exercises import, undo, hint, reset, keyboard completion, independent check, private timing export, ZIP download, desktop/mobile screenshots and no external network requests. Playwright 1.66.0 is a pinned test-only dependency, not shipped in the public runtime; npm lockfile not yet checked in. Automated timings explicitly marked fixtures. CI is not live payment qualification, visual human approval, or empirical human calibration.
