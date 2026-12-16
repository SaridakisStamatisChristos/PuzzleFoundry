"""Deterministic industrial corpus shards; fail closed on every rejected proof."""
import argparse,json,subprocess,time,hashlib,resource
from pathlib import Path
FAMILIES=["sudoku","nonogram","killer","kakuro","cross-sums","arithmetic","star-battle","battleships","bridges","slitherlink","knight-path","king-path"]
def run(exe,*args):
    return subprocess.run([str(exe),*map(str,args)],check=True,capture_output=True,text=True,timeout=5400).stdout
def shard(exe,index,root):
    family=FAMILIES[index%12]; count=100; seed=100000000+index*1000000
    kind=family if family in FAMILIES[:3] else "physical"
    root.mkdir(); folder=root/"records"; start=time.monotonic()
    if kind=="sudoku": args=("sudoku-premium","medium",seed,count,100000,folder)
    elif kind=="nonogram": args=("nonogram-premium","mixed",15,15,"any",seed,count,100000,folder)
    elif kind=="killer": args=("killer-premium","easy",seed,count,100000,folder)
    else: args=("physical-premium",family,seed,count,100000,folder)
    report=json.loads(run(exe,*args)); keys=[]
    for p in sorted(folder.glob("*.json")):
        run(exe,"verify-"+kind,p)
        subprocess.run(["node","scripts/verify_player_record.mjs",str(p)],check=True,capture_output=True,timeout=60)
        keys.append(json.loads(p.read_text())["canonical"])
    if len(keys)!=count or len(set(keys))!=count or report["accepted"]!=count: raise ValueError("invalid shard")
    (root/"summary.json").write_text(json.dumps(dict(index=index,family=family,seed=seed,keys=keys,report=report,seconds=time.monotonic()-start,peak_child_rss_kib=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)))
def aggregate(root):
    seen=set(); families={}; indices=set()
    for p in sorted(root.glob("*/summary.json")):
        s=json.loads(p.read_text()); i=s["index"]; keys=s["keys"]
        if not 0<=i<100 or i in indices or s["family"]!=FAMILIES[i%12] or len(keys)!=100 or len(set(keys))!=100 or seen.intersection(keys): raise ValueError("invalid or duplicate shard")
        indices.add(i); seen.update(keys); families[s["family"]]=families.get(s["family"],0)+len(keys)
    if indices!=set(range(100)) or len(seen)!=10000: raise ValueError("incomplete corpus")
    print(json.dumps(dict(total=len(seen),families=families,canonical_digest=hashlib.sha256("\n".join(sorted(seen)).encode()).hexdigest()),indent=2))
if __name__=="__main__":
    p=argparse.ArgumentParser(); p.add_argument("mode",choices=["shard","aggregate"]); p.add_argument("root",type=Path); p.add_argument("--exe",type=Path); p.add_argument("--index",type=int); a=p.parse_args()
    if a.mode=="shard": shard(a.exe.resolve(),a.index,a.root)
    else: aggregate(a.root)
