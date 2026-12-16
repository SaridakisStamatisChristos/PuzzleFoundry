"""Persistent verified candidate inventory. The Rust delivery ledger remains authoritative."""
import argparse,hashlib,json,sqlite3,subprocess
from pathlib import Path
try:
    from .fulfillment import PREMIUM,premium_commands,Rejected
except ImportError:
    from fulfillment import PREMIUM,premium_commands,Rejected

def run(exe,*args):
    return subprocess.run([str(exe),*map(str,args)],check=True,capture_output=True,text=True,timeout=1800).stdout

class Inventory:
    def __init__(self,root,exe):
        self.root=Path(root).resolve(); self.root.mkdir(parents=True,exist_ok=True)
        self.exe=Path(exe).resolve();self.db=self.root/"inventory.sqlite3"
        with sqlite3.connect(self.db) as c:
            c.execute("CREATE TABLE IF NOT EXISTS puzzles(key TEXT PRIMARY KEY,preset TEXT NOT NULL,digest TEXT NOT NULL,record BLOB NOT NULL)")
            c.execute("CREATE INDEX IF NOT EXISTS inventory_preset ON puzzles(preset,key)")
    def ingest(self,preset,folder):
        if preset not in PREMIUM:raise Rejected("inventory requires premium preset")
        kind=premium_commands(preset,0,1,"unused")[1]
        rows=[]
        for p in sorted(Path(folder).glob("*.json")):
            data=p.read_bytes()
            if len(data)>16*1024*1024:raise Rejected("record exceeds limit")
            raw=json.loads(data);key=raw["canonical"]
            if kind=="physical" and raw["puzzle"]["name"]!=preset[8:]+"-premium":raise Rejected("inventory family mismatch")
            # Verify the exact bytes that will be stored, not a mutable source file.
            import tempfile
            with tempfile.TemporaryDirectory() as d:
                tmp=Path(d)/"record.json";tmp.write_bytes(data);run(self.exe,"verify-"+kind,tmp)
            rows.append((key,preset,hashlib.sha256(data).hexdigest(),data))
        if not rows:raise Rejected("empty inventory input")
        with sqlite3.connect(self.db,timeout=30) as c:
            before=c.total_changes
            c.executemany("INSERT OR IGNORE INTO puzzles VALUES(?,?,?,?)",rows)
            return c.total_changes-before
    def stats(self,delivery_root=None):
        keys=self.delivered(delivery_root)
        result={p:{"total":0,"available":0,"delivered":0} for p in sorted(PREMIUM)}
        with sqlite3.connect(self.db) as c:
            for k,p in c.execute("SELECT key,preset FROM puzzles"):
                row=result[p];row["total"]+=1;row["delivered" if k in keys else "available"]+=1
        return result
    def delivered(self,root):
        if root is None:return set()
        # This is an optimization only. The authoritative reservation and
        # verification still happen under the Rust ledger lock.
        root=Path(root);keys=set()
        if not root.exists():return keys
        for p in root.iterdir():
            if p.name.startswith("."):continue
            manifest=p/("reservation.json" if p.name.startswith("purchase--") else "manifest.json")
            data=json.loads(manifest.read_text())
            for key in data["keys"]:
                keys.add(key)
                if key.startswith("picture:"):keys.add(key.replace("picture:","nonogram-v1:",1))
        return keys
    def stage(self,preset,count,folder,attempt=0,delivery_root=None):
        if preset not in PREMIUM or not 1<=count<=100:raise Rejected("invalid inventory request")
        known=self.delivered(delivery_root)
        with sqlite3.connect(self.db,timeout=30) as c:
            rows=[]
            for key,digest,data in c.execute("SELECT key,digest,record FROM puzzles WHERE preset=? ORDER BY key",(preset,)):
                if key in known:continue
                if hashlib.sha256(data).hexdigest()!=digest:raise Rejected("inventory integrity failure")
                rows.append(data)
                if len(rows)>=count:break
        if len(rows)!=count:return False
        folder=Path(folder);folder.mkdir()
        for i,data in enumerate(rows,1):(folder/f"{i:05}.json").write_bytes(data)
        return True
if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("root",type=Path);p.add_argument("exe",type=Path)
    p.add_argument("--delivery-root",type=Path)
    sub=p.add_subparsers(dest="cmd",required=True)
    s=sub.add_parser("import");s.add_argument("preset",choices=sorted(PREMIUM));s.add_argument("folder",type=Path)
    s=sub.add_parser("fill");s.add_argument("preset",choices=sorted(PREMIUM));s.add_argument("seed",type=int);s.add_argument("count",type=int)
    sub.add_parser("stats")
    a=p.parse_args();i=Inventory(a.root,a.exe)
    if a.cmd=="stats": print(json.dumps(i.stats(a.delivery_root),indent=2))
    elif a.cmd=="import": print(i.ingest(a.preset,a.folder))
    else:
        import tempfile
        if not 1<=a.count<=100:p.error("count outside 1..100")
        with tempfile.TemporaryDirectory() as d:
            folder=Path(d)/"records";run(i.exe,*premium_commands(a.preset,a.seed,a.count,folder)[0]);print(i.ingest(a.preset,folder))
