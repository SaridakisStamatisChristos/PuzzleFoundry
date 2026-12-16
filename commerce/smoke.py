import sys,tempfile,zipfile,io,json,hashlib,subprocess
from pathlib import Path
from fulfillment import Ledger,work
from test_fulfillment import FakeStripe,P,SID,event
exe=Path(sys.argv[1]).resolve()
def run(*a,check=True): return subprocess.run([str(exe),*map(str,a)],check=check,capture_output=True,text=True)
with tempfile.TemporaryDirectory() as d:
    root=Path(d)
    ledger=Ledger(root/"commerce",root/"shared")
    # Pre-deliver the worker's first candidate through the Rust daily route.
    seed=int.from_bytes(hashlib.sha256(f"commerce-v1:{SID}:0".encode()).digest()[:8],"big")
    run("generate","number",seed,1,1,root/"first")
    first=root/"first"/"00001.json"
    run("feed",ledger.delivery_root,"daily","2026-12-16",first)
    firstkey=json.loads(first.read_text())["canonical"]
    ledger.ingest(event(),FakeStripe(),P)
    assert work(ledger,exe)=="ready"
    assert work(ledger,exe)=="idle"
    data=ledger.download(ledger.issue_token(SID))
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        assert len(z.namelist())==5 and z.testzip() is None
        purchased=json.loads(z.read("00001.json"))
        assert purchased["canonical"]!=firstkey
        # The Rust feed CLI expects a seed on base input records.
        purchased["seed"]=0
        path=root/"purchased.json";path.write_text(json.dumps(purchased))
        duplicate=run("feed",ledger.delivery_root,"other","2026-12-17",path,check=False)
        assert duplicate.returncode and "puzzle already delivered" in duplicate.stderr
    # Simulate lost SQL publication after reservation; regenerate from it.
    with ledger.connect() as c:
        c.execute("DELETE FROM keys WHERE sid=?",(SID,))
        c.execute("UPDATE orders SET status='pending',digest=NULL,size=NULL WHERE sid=?",(SID,))
    assert work(ledger,exe)=="ready"
    assert ledger.download(ledger.issue_token(SID))==data
    print("Mock purchase, cross-channel deduplication and reservation recovery passed")
