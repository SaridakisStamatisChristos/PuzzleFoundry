"""Offline descriptive calibration; never converts fixtures into empirical data."""
import argparse
import collections
import hashlib
import json
import re
import statistics
import subprocess
from pathlib import Path
HASH=re.compile(r"[0-9a-f]{64}\Z")
UUID=re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\Z")
FIELDS={"schema","genre","width","height","seconds","hints","puzzle_hash","attempt_id"}

def read(path):
    if path.stat().st_size>16*1024*1024: raise ValueError("record too large")
    return json.loads(path.read_text(encoding="utf-8"))
def write(path,value):
    with path.open("x",encoding="utf-8") as f: json.dump(value,f,indent=2,sort_keys=True);f.write("\n")
def command(exe,*args):
    return subprocess.run([str(exe),*map(str,args)],check=True,capture_output=True,text=True).stdout.strip()

def index(exe,paths):
    records={}
    for path in sorted(paths):
        raw=read(path);p=raw["puzzle"]
        if p.get("genre") in {"number_placement","picture_grid"}:
            command(exe,"check-published",path)
            key=command(exe,"canonical",path)
            if raw.get("canonical")!=key: raise ValueError("reference requires current canonical key")
            genre="number" if p["genre"]=="number_placement" else "picture"
            h,w=(9,9) if genre=="number" else (len(p["clues"]["rows"]),len(p["clues"]["cols"]))
            scheme="heuristic-grade-v1";score=raw["grade"]["score"]
            preset=genre
        else:
            command(exe,"verify-custom",path)
            key=raw["canonical"];genre="custom";w,h=p["width"],p["height"];preset=p["name"]
            scheme="candidate-removals-v1";score=sum(len(s["removed"]) for s in raw["trace"])
        digest=hashlib.sha256(key.encode()).hexdigest()
        value={"genre":genre,"preset":preset,"width":w,"height":h,"scheme":scheme,"score":score}
        if digest in records and records[digest]!=value: raise ValueError("conflicting canonical reference")
        records[digest]=value
    if not records: raise ValueError("no reference records")
    return {"schema":"puzzlefoundry-calibration-reference-v1","records":records}

def observations(ref,paths):
    accepted={};rejected=collections.Counter();conflicts=set()
    for path in sorted(paths):
        try:
            row=read(path)
            if not isinstance(row,dict) or set(row)!=FIELDS or row["schema"]!="puzzlefoundry-local-timing-v2": raise ValueError("schema")
            if not isinstance(row["attempt_id"],str) or not UUID.fullmatch(row["attempt_id"]) or not isinstance(row["puzzle_hash"],str) or not HASH.fullmatch(row["puzzle_hash"]): raise ValueError("identifier")
            if any(type(row[k]) is not int for k in ("width","height","seconds","hints")) or not 1<=row["seconds"]<=86400 or not 0<=row["hints"]<=256: raise ValueError("range")
            r=ref.get(row["puzzle_hash"])
            if r is None or any(row[k]!=r[k] for k in ("genre","width","height")): raise ValueError("reference")
            if row["hints"]: raise ValueError("hint-assisted")
            aid=row["attempt_id"]
            if aid in conflicts: rejected["conflicting attempt"]+=1;continue
            if aid in accepted:
                if accepted[aid]!=row:
                    del accepted[aid];conflicts.add(aid);rejected["conflicting attempt"]+=2
                else: rejected["duplicate export"]+=1
                continue
            accepted[aid]=row
        except (ValueError,TypeError,KeyError,OSError) as exc: rejected[str(exc) if str(exc) in {"schema","identifier","range","reference","hint-assisted"} else "invalid file"]+=1
    return list(accepted.values()),dict(rejected)

def pava(points):
    # Weighted least-squares isotonic regression of per-puzzle median times.
    blocks=[]
    for score,values in sorted(points.items()):
        blocks.append([score,score,sum(values),len(values)])
        while len(blocks)>1 and blocks[-2][2]/blocks[-2][3]>blocks[-1][2]/blocks[-1][3]:
            a,b=blocks[-2:];blocks[-2:]=[[a[0],b[1],a[2]+b[2],a[3]+b[3]]]
    return [{"low":a,"high":b,"seconds":round(s/n,3),"puzzles":n} for a,b,s,n in blocks]

def predict(curve,score):
    for b in curve:
        if score<=b["high"]: return b["seconds"]
    return curve[-1]["seconds"]

def fit(ref,rows,rejected,provenance):
    grouped=collections.defaultdict(lambda:collections.defaultdict(list))
    for row in rows:
        digest=row["puzzle_hash"];r=ref[digest]
        key=(r["preset"],r["width"],r["height"],r["scheme"])
        grouped[key][digest].append(row["seconds"])
    output=[]
    for key,by_id in sorted(grouped.items()):
        preset,w,h,scheme=key
        ids=sorted(by_id,key=lambda d:hashlib.sha256(("holdout-v1:"+d).encode()).digest())
        n=len(ids);total=sum(map(len,by_id.values()));scores={ref[d]["score"] for d in ids}
        group={"preset":preset,"width":w,"height":h,"scheme":scheme,"observations":total,"distinct_puzzles":n,"distinct_scores":len(scores),"status":"insufficient_data"}
        if n>=20 and total>=40 and len(scores)>=4:
            ntest=max(5,n//5);test,train=ids[:ntest],ids[ntest:]
            points=collections.defaultdict(list)
            for d in train: points[ref[d]["score"]].append(statistics.median(by_id[d]))
            if len(points)>=3:
                curve=pava(points)
                errors=[abs(predict(curve,ref[d]["score"])-statistics.median(by_id[d])) for d in test]
                baseline=statistics.median([statistics.median(by_id[d]) for d in train])
                baseline_errors=[abs(baseline-statistics.median(by_id[d])) for d in test]
                group.update(status="exploratory" if provenance=="observed" else "fixture_only",curve=curve,train_puzzles=len(train),holdout_puzzles=len(test),holdout_mae_seconds=round(statistics.mean(errors),3),constant_baseline_mae_seconds=round(statistics.mean(baseline_errors),3))
        output.append(group)
    return {"schema":"puzzlefoundry-calibration-v1","provenance":provenance,"accepted_observations":len(rows),"rejected":rejected,"groups":output,"limitations":["Self-reported completed attempts only, not verified human identity.","Elapsed time includes pauses; repeated players cannot be identified.","No causal or population-wide difficulty claim. No automatic production grade changes."]}

if __name__=="__main__":
    p=argparse.ArgumentParser()
    sub=p.add_subparsers(dest="command",required=True)
    i=sub.add_parser("index");i.add_argument("executable",type=Path);i.add_argument("records",type=Path);i.add_argument("output",type=Path)
    f=sub.add_parser("fit");f.add_argument("reference",type=Path);f.add_argument("timings",type=Path);f.add_argument("output",type=Path);f.add_argument("--provenance",choices=["observed","fixture"],required=True)
    a=p.parse_args()
    if a.command=="index": write(a.output,index(a.executable.resolve(),a.records.glob("*.json")))
    else:
        raw=read(a.reference)
        if raw.get("schema")!="puzzlefoundry-calibration-reference-v1": p.error("invalid reference")
        ref=raw["records"];rows,rejected=observations(ref,a.timings.glob("*.json"))
        write(a.output,fit(ref,rows,rejected,a.provenance))
