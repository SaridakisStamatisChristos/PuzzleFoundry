"""Cross-tier qualification: exact requested tiers, unique keys, complete packs."""
import json,sys,zipfile
from pathlib import Path
TIERS=("beginner","easy","medium","hard","expert")
RANK={name:i for i,group in enumerate([("naked-single",),("hidden-single",),("locked-candidate","naked-pair","naked-triple","naked-quad","hidden-pair","hidden-triple","hidden-quad"),("x-wing","swordfish","jellyfish","xy-wing","xyz-wing"),("alternating-chain",)]) for name in group}
def check(tier,root,count):
    records=sorted(root.glob("[0-9][0-9][0-9][0-9][0-9].json"))
    assert len(records)==count
    report=json.loads((root/"report.json").read_text())
    assert report["tier"]==tier and report["accepted"]==count
    keys=set()
    for path in records:
        raw=json.loads(path.read_text());q=raw["quality"];g=raw["puzzle"]["givens"];trace=raw["grade"]["trace"]
        assert q["tier"]==tier and max(RANK[s["technique"]] for s in trace)==TIERS.index(tier)
        assert len(g)==81 and q["clues"]==sum(v!=0 for v in g)
        assert q["lower_tier_stalls"] and q["rotational_symmetry"] and all(bool(g[i])==bool(g[80-i]) for i in range(81))
        assert all(min(q[k])>=1 for k in ("row_counts","column_counts","box_counts"))
        assert raw["certificate"]["count"]==1 and raw["proof"]["rup"]["clauses"][-1]==[]
        assert raw["canonical"] not in keys;keys.add(raw["canonical"])
    with zipfile.ZipFile(root/"puzzles.zip") as z:
        assert len(z.namelist())==6*count and z.testzip() is None
        for record in records:
            assert json.loads(z.read(record.name))==json.loads(record.read_text())
            assert "## Deduction guide" in z.read(record.stem+"-guide.md").decode()
            assert ("Difficulty: "+tier).encode() in z.read(record.stem+".pdf")
    assert (root/"book.pdf").read_bytes().startswith(b"%PDF-1.4")
    print(tier,json.dumps(report),flush=True)
    return keys
if __name__=="__main__":
    tier,root,count=sys.argv[1:];root=Path(root);count=int(count)
    if tier=="aggregate":
        keys=set()
        for t in TIERS:
            k=check(t,root/("sudoku-"+t),count)
            # Standard equivalence can change orientation-dependent grading;
            # never claim a cross-tier duplicate-free catalogue if it occurs.
            assert not keys.intersection(k),"cross-tier duplicate"
            keys.update(k)
        print("Verified premium Sudoku catalogue:",len(keys),"distinct puzzles")
    else:check(tier,root,count)
