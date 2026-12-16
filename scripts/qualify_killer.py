import json,sys,zipfile,xml.etree.ElementTree as ET
from pathlib import Path
from collections import Counter
def check(root,tier,count):
    records=sorted(root.glob("[0-9][0-9][0-9][0-9][0-9].json"))
    assert len(records)==count
    report=json.loads((root/"report.json").read_text())
    assert report["tier"]==tier and report["accepted"]==count
    keys=set();methods=Counter()
    with zipfile.ZipFile(root/"puzzles.zip") as z:
        assert len(z.namelist())==6*count and z.testzip() is None
        for path in records:
            e=json.loads(path.read_text());c=e["cages"];q=e["quality"];sol=e["proof"]["solution"]
            assert e["puzzle"]["givens"]==[0]*81 and q["tier"]==tier
            assert sorted(i for cage in c for i in cage["cells"])==list(range(81))
            assert all(2<=len(cage["cells"])<=4 and len(set(sol[i] for i in cage["cells"]))==len(cage["cells"]) and sum(sol[i] for i in cage["cells"])==cage["target"] for cage in c)
            assert sum(cage["target"] for cage in c)==405
            assert q["bent_cages"]>0 and q["cross_box_cages"]>0
            assert e["proof"]["rup"]["clauses"][-1]==[] and e["trace"]["solved"]
            assert e["canonical"] not in keys;keys.add(e["canonical"]);methods.update(q["techniques"])
            assert json.loads(z.read(path.name))==e
            svg=ET.fromstring(z.read(path.stem+".svg"))
            assert sum(el.attrib.get("class")=="cage-sum" for el in svg.iter())==len(c)
            assert not any(el.attrib.get("class")=="digit" for el in svg.iter())
            solsvg=ET.fromstring(z.read(path.stem+"-solution.svg"))
            assert sum(el.attrib.get("class")=="digit" for el in solsvg.iter())==81
            assert z.read(path.stem+".pdf").startswith(b"%PDF-1.4")
            assert "deduction guide" in z.read(path.stem+"-guide.md").decode()
    assert (root/"book.pdf").read_bytes().startswith(b"%PDF-1.4")
    print(tier,report,"methods",dict(methods),flush=True)
    return keys
if sys.argv[1]=="aggregate":
    root=Path(sys.argv[2]);count=int(sys.argv[3]);keys=set()
    for tier in ("easy","medium","hard"):
        k=check(root/f"killer-{tier}",tier,count);assert not keys.intersection(k),"cross-tier duplicate";keys.update(k)
    print("Verified premium Killer Sudoku catalogue:",len(keys),"distinct puzzles")
else:check(Path(sys.argv[1]),sys.argv[2],int(sys.argv[3]))
