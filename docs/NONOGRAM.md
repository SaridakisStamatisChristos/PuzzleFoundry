# Premium Nonograms
The legacy picture-grid workflow is unchanged. The separate premium engine accepts 5–50 cells per side, uses DFA forward/backward exact support in O(line length × DFA states), and independently checks a full forced-cell proof using run-placement DAG supports. A complete valid forced grid proves uniqueness. At sizes up to 12×12 the existing SAT compiler and checked RUP proof provide an additional independent certificate; larger premium boards use the independent deduction proof, not a SAT/RUP proof. No unbounded recursive search in the grading engine; hard/expert tiers use explicit bounded conditional closures (at most two assumption levels), i.e. human-style lookahead, and are not claimed to be assumption-free.
 
Five technique tiers: beginner = at most two line sweeps, easy = three/four, medium = more than four, hard = failed literal within two complete row/column sweeps, expert = longer failed-literal propagation, common consequences of both alternatives, or an explicit two-pivot refutation, plus a stall under the restricted hard solver. Sweeps and technique labels are algorithmic, not calibrated human difficulty. No false fallback if a target is too rare.
 
Twelve seed-varied analytic silhouettes (animal, vehicle, building, landscape and geometric motifs), bounded boundary variation, density, connectedness, isolated-pixel and silhouette-agreement gates. These are geometric proxies, not measured human recognition. No API, model, GPU or external art assets.
 
```sh
cargo build --release -p puzzlefoundry
target/release/puzzlefoundry nonogram-premium mixed 15 15 any 8100000 5 512 puzzles
target/release/puzzlefoundry verify-nonogram puzzles/00001.json
target/release/puzzlefoundry pack-nonogram puzzles edition.zip
target/release/puzzlefoundry book-nonogram puzzles "Hidden pictures" large edition.pdf
```
 
Use premium-specific publication commands: the legacy pack/feed/commerce proof format is deliberately separate. Packs contain JSON, SVG, PDF, solution artwork and Markdown guides. The puzzle SVG/PDF does not reveal the motif name; JSON contains the witness for optional browser hints. The offline player supports premium boards up to 50×50. Large-print trim is 12×14 inches, not certified for any print vendor. Public storefront, daily feed, commercial integration and real-world calibration are not yet integrated with this premium format. Qualification artifacts document sizes and tier yield.

The initial expert search rejected all 8,192 candidates under the consensus-only definition. The revised hierarchy distinguishes short conditional deductions from deeper propagation and retains an independently verified lower-level stall requirement. No tier is silently downgraded.

## Expert generator recovery
Both original 8,192-candidate expert campaigns returned zero. An independent native C++ enumeration of two million randomized pictures using exact enumerated line masks, two-sweep failed-literal deductions and full conditional closure identified two structurally admissible deeper-logic seeds; local neighborhood search found further variants. The 10x10 mixed expert sampler now intentionally allocates part of its search to these two explicitly stored abstract motifs, including interior pixel mutation, and part to the original procedural motifs. This is a hybrid curated-seed generator, not evidence that arbitrary animal/vehicle silhouettes can be made expert. The lower-tier stall, full proof replay, small-board SAT/RUP and art gates are unchanged. Expert batches additionally require a minimum Hamming distance of three pixels under all D4 orientations. Generalization to expert recognizable silhouettes at every size remains unqualified.
