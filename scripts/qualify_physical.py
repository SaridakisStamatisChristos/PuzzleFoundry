import json,sys,zipfile,xml.etree.ElementTree as ET
from pathlib import Path
FAMILIES="kakuro cross-sums arithmetic star-battle battleships bridges slitherlink knight-path king-path".split()
def check(root,family,count):
    records=sorted(root.glob("[0-9][0-9][0-9][0-9][0-9].json"))
    report=json.loads((root/"report.json").read_text())
    assert len(records)==count and report["accepted"]==count and report["family"]==family
    keys=set()
    with zipfile.ZipFile(root/"puzzles.zip") as z:
        assert len(z.namelist())==6*count and z.testzip() is None
        for path in records:
            e=json.loads(path.read_text())
            assert e["schema"]=="puzzlefoundry-physical-v1"
            assert e["puzzle"]["name"]==family+"-premium"
            assert e["trace"]["solution"]==e["proof"]["solution"] and e["proof"]["rup"]["clauses"][-1]==[]
            assert e["quality"]["deduction_steps"]>0
            assert e["canonical"] not in keys;keys.add(e["canonical"])
            assert json.loads(z.read(path.name))==e
            for suffix in ("","-solution"):
                ET.fromstring(z.read(path.stem+suffix+".svg"))
                assert z.read(path.stem+suffix+".pdf").startswith(b"%PDF-1.4")
            assert "Deduction guide" in z.read(path.stem+"-guide.md").decode()
    assert (root/"book.pdf").read_bytes().startswith(b"%PDF-1.4")
    print(family,report,flush=True)
    return keys
if sys.argv[1]=="aggregate":
    root=Path(sys.argv[2]);count=int(sys.argv[3]);keys=set()
    for f in FAMILIES:
        k=check(root/f"physical-{f}",f,count);assert not keys.intersection(k);keys.update(k)
    print("Qualified",len(keys),"distinct exact records")
else:check(Path(sys.argv[1]),sys.argv[2],int(sys.argv[3]))
