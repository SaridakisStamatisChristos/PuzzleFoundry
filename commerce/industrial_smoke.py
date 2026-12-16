"""Real Rust commercial integration, no network or live payments."""
import concurrent.futures,hashlib,io,json,sqlite3,subprocess,sys,tempfile,zipfile
from pathlib import Path
from fulfillment import Ledger,PREMIUM,work,validate_products,premium_commands,Rejected
from inventory import Inventory
from test_fulfillment import FakeStripe
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"scripts"))
from daily_feed import schedule

def check(ok,message):
    if not ok:raise RuntimeError(message)
def run(exe,*args,ok=True):
    p=subprocess.run([str(exe),*map(str,args)],capture_output=True,text=True,timeout=1800)
    if ok and p.returncode:raise RuntimeError(p.stderr)
    return p
def order(ledger,preset,i):
    sid=f"cs_test_industrial_{i:03}"
    price=f"price_industrial_{i:03}"
    products=validate_products({price:dict(preset=preset,count=1,amount=500,currency="eur")})
    stripe=FakeStripe();stripe.s["id"]=sid;stripe.l["data"][0]["price"]["id"]=price
    event={"type":"checkout.session.completed","livemode":False,"data":{"object":{"id":sid}}}
    check(ledger.ingest(event,stripe,products)=="accepted","order ingest")
    check(ledger.ingest(event,stripe,products)=="accepted","order replay")
    return sid
def verify_archive(ledger,sid,root,exe,kind):
    data=ledger.download(ledger.redeem_claim(ledger.issue_claim(sid)))
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        check(len(z.namelist())==6 and z.testzip() is None,"archive integrity")
        p=root/(sid+".json");p.write_bytes(z.read("00001.json"))
        run(exe,"verify-"+kind,p)
        key=json.loads(p.read_bytes())["canonical"]
        check(z.read("00001.pdf").startswith(b"%PDF-1.4"),"PDF header")
        check(z.read("00001-guide.md"),"missing guide")
    return data,key,p
def exercise(exe,evidence):
    with tempfile.TemporaryDirectory() as d:
        root=Path(d);ledger=Ledger(root/"orders",root/"shared");inventory=Inventory(root/"inventory",exe)
        cfg=[];results=[];all_keys=set()
        for i,preset in enumerate(sorted(PREMIUM)):
            folder=root/("candidates-"+preset)
            args,kind=premium_commands(preset,10000000+i*1000000,2,folder)
            run(exe,*args)
            check(inventory.ingest(preset,folder)==2,"initial inventory import")
            check(inventory.ingest(preset,folder)==0,"duplicate inventory import")
            cfg.append(dict(customer=f"daily-{i:02}",preset=preset))
            sid=order(ledger,preset,i)
            check(work(ledger,exe,inventory)=="ready","inventory fulfillment")
            data,key,path=verify_archive(ledger,sid,root,exe,kind)
            check(key not in all_keys,"purchase duplicate")
            all_keys.add(key)
            check(inventory.stats(ledger.delivery_root)[preset]["available"]==1,"inventory available")
            p=run(exe,"feed-premium",ledger.delivery_root,"duplicate","2026-12-17",path,ok=False)
            check(p.returncode and "puzzle already delivered" in p.stderr,"purchase-to-daily deduplication")
            # Recover a committed Rust reservation after loss of SQL publication.
            with ledger.connect() as c:
                c.execute("DELETE FROM keys WHERE sid=?",(sid,))
                c.execute("UPDATE orders SET status='pending',digest=NULL,size=NULL WHERE sid=?",(sid,))
            check(work(ledger,exe,inventory)=="ready","reservation recovery")
            check(ledger.download(ledger.issue_token(sid))==data,"byte-identical recovery")
            results.append(dict(preset=preset,purchase=True,recovery=True,sha256=hashlib.sha256(data).hexdigest()))
            print("PURCHASE PASS",preset,flush=True)
        config=root/"customers.json";config.write_text(json.dumps(cfg))
        schedule(exe,ledger.delivery_root,config,"2026-12-18",inventory)
        schedule(exe,ledger.delivery_root,config,"2026-12-18",inventory)
        for i,c in enumerate(cfg):
            path=ledger.delivery_root/(c["customer"]+"--2026-12-18")/"puzzle.json"
            key=json.loads(path.read_bytes())["canonical"]
            check(key not in all_keys,"daily duplicate");all_keys.add(key)
            check(inventory.stats(ledger.delivery_root)[c["preset"]]["available"]==0,"inventory exhaustion")
            rid=hashlib.sha256(("duplicate-"+c["customer"]).encode()).hexdigest()
            folder=root/("duplicate-"+c["customer"]);folder.mkdir();(folder/"00001.json").write_bytes(path.read_bytes())
            p=run(exe,"reserve-purchase",ledger.delivery_root,rid,folder,ok=False)
            check(p.returncode and "puzzle already delivered" in p.stderr,"daily-to-purchase deduplication")
            results[i]["daily"]=True
        # Two independent customers racing for exactly one verified candidate.
        folder=root/"race";run(exe,*premium_commands("premium-nonogram",91000000,1,folder)[0])
        def reserve(i):
            rid=hashlib.sha256(f"race-{i}".encode()).hexdigest()
            import time
            for _ in range(60):
                p=run(exe,"reserve-purchase",ledger.delivery_root,rid,folder,ok=False)
                if "feed locked" not in p.stderr:return p
                time.sleep(.2)
            raise RuntimeError("contention timeout")
        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
            race=list(pool.map(reserve,range(2)))
        check(sum(p.returncode==0 for p in race)==1,"concurrent duplicate reservation accepted")
        check(any("puzzle already delivered" in p.stderr for p in race),"concurrent duplicate not rejected")
        # Tampering in inventory is rejected before use.
        with sqlite3.connect(inventory.db) as c:
            c.execute("UPDATE puzzles SET digest='bad' WHERE preset='premium-sudoku'")
        try:inventory.stage("premium-sudoku",1,root/"bad")
        except Rejected:pass
        else:raise RuntimeError("tampered inventory accepted")
        summary=dict(configurations=len(results),unique_commercial_deliveries=len(all_keys),concurrent_duplicate_rejected=True,inventory_tamper_rejected=True,results=results)
        evidence.write_text(json.dumps(summary,indent=2))
if __name__=="__main__":exercise(Path(sys.argv[1]).resolve(),Path(sys.argv[2]))
