import json,sys,zipfile,xml.etree.ElementTree as ET
from pathlib import Path
from collections import Counter
def check(root,n,tier,count):
    records=sorted(root.glob("[0-9][0-9][0-9][0-9][0-9].json"))
    assert len(records)==count
    report=json.loads((root/"report.json").read_text())
    assert report["accepted"]==count
    keys=set();themes=Counter();tiers=Counter();expert=[]
    with zipfile.ZipFile(root/"puzzles.zip") as z:
        assert len(z.namelist())==6*count and z.testzip() is None
        for path in records:
            e=json.loads(path.read_text());q=e["quality"];p=e["puzzle"]["clues"];proof=e["proof"]
            assert len(p["rows"])==len(p["cols"])==n
            assert proof["solved"] and len(proof["solution"])==n*n
            assert e["proof_format"]=="independent-run-deduction-v1"
            assert ("sat_proof" in e)==(n<=12)
            assert tier=="any" or q["tier"]==tier
            assert q["template_agreement_per_mille"]>=880 and q["components"]<=3
            assert e["canonical"] not in keys;keys.add(e["canonical"])
            if tier=="expert":
                bits=proof["solution"]
                for other in expert:
                    distances=[]
                    for transpose in (False,True):
                        for fy in (False,True):
                            for fx in (False,True):
                                distance=0
                                for r in range(n):
                                    for c in range(n):
                                        y=n-1-r if fy else r;x=n-1-c if fx else c
                                        if transpose:y,x=x,y
                                        distance+=bits[r*n+c]!=other[y*n+x]
                                distances.append(distance)
                    assert min(distances)>=3,"near-duplicate expert artwork"
                expert.append(bits)
            themes[e["art"]["theme"]]+=1;tiers[q["tier"]]+=1
            assert json.loads(z.read(path.name))==e
            assert "## Deduction guide" in z.read(path.stem+"-guide.md").decode()
            svg=ET.fromstring(z.read(path.stem+".svg"))
            assert not any(el.attrib.get("class")=="filled" for el in svg.iter())
            sol=ET.fromstring(z.read(path.stem+"-solution.svg"))
            assert sum(el.attrib.get("class")=="filled" for el in sol.iter())==q["filled"]
            assert z.read(path.stem+".pdf").startswith(b"%PDF-1.4")
    assert (root/"book.pdf").read_bytes().startswith(b"%PDF-1.4")
    print(n,tier,report,"themes",dict(themes),"tiers",dict(tiers),flush=True)
    return keys
if sys.argv[1]=="aggregate":
    root=Path(sys.argv[2]);keys=set()
    for n,t,c in [(5,"any",4),(10,"beginner",5),(10,"easy",5),(10,"medium",5),(10,"hard",5),(10,"expert",3),(15,"any",5),(25,"any",5),(50,"any",3)]:
        k=check(root/f"nonogram-{n}-{t}",n,t,c)
        assert not keys.intersection(k),"cross-edition canonical duplicate"
        keys.update(k)
    print("Verified premium Nonogram catalogue:",len(keys),"distinct puzzles")
else:
    check(Path(sys.argv[1]),int(sys.argv[2]),sys.argv[3],int(sys.argv[4]))
