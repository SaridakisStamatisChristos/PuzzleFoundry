"""Private one-time purchase fulfillment. Standard library only.
No checkout activation, customer email storage, or public artifact directory.
"""
import contextlib
import hashlib
import hmac
import json
import os
import re
import secrets
import sqlite3
import subprocess
import tempfile
import time
import urllib.request
from pathlib import Path
import zipfile

SESSION = re.compile(r"cs_(?:test|live)_[A-Za-z0-9_]{1,200}\Z")
PRICE = re.compile(r"price_[A-Za-z0-9_]{1,200}\Z")
PRESETS = {"number","picture","diagonal","thermometer","killer","jigsaw","arrow","cage-arithmetic","cross-sum","star-placement","diagonal-9","thermometer-9","killer-9","arrow-9","jigsaw-9","cage-arithmetic-6","cross-sum-6","star-placement-8","loop-3","knight-path","king-path","ships-4","bridges-8","kakuro-4","star-battle-5","kakuro-7","star-battle-8"}
PHYSICAL = {"kakuro","cross-sums","arithmetic","star-battle","battleships","bridges","slitherlink","knight-path","king-path"}
PREMIUM = {"premium-sudoku","premium-nonogram","premium-killer"} | {"premium-"+f for f in PHYSICAL}
PRESETS |= PREMIUM
def premium_commands(preset,seed,count,folder):
    if preset=="premium-sudoku": return ("sudoku-premium","medium",seed,count,100000,folder),"sudoku"
    if preset=="premium-nonogram": return ("nonogram-premium","mixed",15,15,"any",seed,count,100000,folder),"nonogram"
    if preset=="premium-killer": return ("killer-premium","easy",seed,count,100000,folder),"killer"
    if preset in PREMIUM: return ("physical-premium",preset[8:],seed,count,100000,folder),"physical"
    raise Rejected("unknown premium preset")
EVENTS = {"checkout.session.completed","checkout.session.async_payment_succeeded"}
class Rejected(ValueError): pass

def verify_event(body, header, secret, now=None):
    if not secret or not isinstance(header,str) or len(header)>8192 or len(body)>1024*1024:
        raise Rejected("invalid signature input")
    fields={}
    for entry in header.split(","):
        k,sep,v=entry.partition("=")
        if sep: fields.setdefault(k,[]).append(v)
    ts=fields.get("t",[])
    if len(ts)!=1 or not ts[0].isdigit() or len(ts[0])>12:
        raise Rejected("invalid timestamp")
    now=time.time() if now is None else now
    if abs(now-int(ts[0]))>300: raise Rejected("expired signature")
    expected=hmac.new(secret.encode(),ts[0].encode()+b"."+body,hashlib.sha256).hexdigest()
    if not any(hmac.compare_digest(expected,s) for s in fields.get("v1",[]) if re.fullmatch(r"[0-9a-f]{64}",s)):
        raise Rejected("invalid signature")
    try: event=json.loads(body)
    except (ValueError,UnicodeError) as e: raise Rejected("invalid JSON") from e
    if not isinstance(event,dict): raise Rejected("invalid event")
    return event

def validate_products(config):
    if not isinstance(config,dict) or not config: raise Rejected("empty product configuration")
    for price,p in config.items():
        if not PRICE.fullmatch(price) or not isinstance(p,dict) or set(p)!={"preset","count","amount","currency"}:
            raise Rejected("invalid product")
        if p["preset"] not in PRESETS or type(p["count"]) is not int or not 1<=p["count"]<=100:
            raise Rejected("invalid preset/count")
        if type(p["amount"]) is not int or not 1<=p["amount"]<=100000000 or not isinstance(p["currency"],str) or not re.fullmatch("[a-z]{3}",p["currency"]):
            raise Rejected("invalid price")
    return config

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*args,**kwargs): return None

class Stripe:
    def __init__(self,key):
        if not isinstance(key,str) or not key.startswith(("sk_test_","rk_test_")):
            raise Rejected("only Stripe test credentials accepted in this release")
        self.key=key
        self.opener=urllib.request.build_opener(NoRedirect())
    def get(self,path):
        req=urllib.request.Request("https://api.stripe.com/v1/"+path,headers={"Authorization":"Bearer "+self.key})
        with self.opener.open(req,timeout=15) as response:
            data=response.read(2*1024*1024+1)
        if len(data)>2*1024*1024: raise Rejected("oversized Stripe response")
        return json.loads(data)
    def checkout(self,sid):
        if not SESSION.fullmatch(sid): raise Rejected("invalid session")
        return self.get("checkout/sessions/"+sid),self.get("checkout/sessions/"+sid+"/line_items?limit=2")

class Ledger:
    def __init__(self,root,delivery_root=None):
        self.root=Path(root).resolve()
        self.root.mkdir(mode=0o700,parents=True,exist_ok=True)
        self.artifacts=self.root/"orders"
        self.artifacts.mkdir(mode=0o700,exist_ok=True)
        self.db=self.root/"orders.sqlite3"
        self.delivery_root=Path(delivery_root if delivery_root is not None else self.root/"delivery-ledger").resolve()
        if self.delivery_root==self.root or self.delivery_root==self.artifacts or self.root.is_relative_to(self.delivery_root): raise Rejected("invalid shared delivery root")
        self.delivery_root.mkdir(mode=0o700,parents=True,exist_ok=True)
        with self.connect() as c:
            c.executescript("""
            CREATE TABLE IF NOT EXISTS configuration(name TEXT PRIMARY KEY,value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS orders(
              sid TEXT PRIMARY KEY, price TEXT NOT NULL, preset TEXT NOT NULL,
              count INTEGER NOT NULL, amount INTEGER NOT NULL,currency TEXT NOT NULL,
              status TEXT NOT NULL CHECK(status IN ('pending','ready','revoked')),
              digest TEXT, size INTEGER
            );
            CREATE TABLE IF NOT EXISTS keys(
              canonical TEXT PRIMARY KEY, sid TEXT NOT NULL REFERENCES orders(sid)
            );
            CREATE TABLE IF NOT EXISTS claims(
              digest TEXT PRIMARY KEY, sid TEXT NOT NULL REFERENCES orders(sid),
              expires INTEGER NOT NULL, consumed INTEGER NOT NULL DEFAULT 0 CHECK(consumed IN (0,1))
            );
            CREATE TABLE IF NOT EXISTS tokens(
              digest TEXT PRIMARY KEY, sid TEXT NOT NULL REFERENCES orders(sid), expires INTEGER NOT NULL
            );
            """)
            c.execute("BEGIN IMMEDIATE")
            bound=c.execute("SELECT value FROM configuration WHERE name='delivery_root'").fetchone()
            if bound is None:
                if c.execute("SELECT 1 FROM keys LIMIT 1").fetchone(): raise Rejected("legacy fulfilled orders require audited migration to shared ledger")
                c.execute("INSERT INTO configuration VALUES('delivery_root',?)",(str(self.delivery_root),))
            elif bound["value"]!=str(self.delivery_root): raise Rejected("delivery root differs from bound ledger")
    @contextlib.contextmanager
    def connect(self):
        c=sqlite3.connect(self.db,timeout=30)
        c.row_factory=sqlite3.Row
        c.execute("PRAGMA foreign_keys=ON")
        try:
            with c: yield c
        finally: c.close()
    def ingest(self,event,stripe,products):
        if event.get("type") not in EVENTS: return "ignored"
        if event.get("livemode") is not False: raise Rejected("not a test-mode event")
        obj=event.get("data",{}).get("object",{})
        sid=obj.get("id","")
        if not isinstance(sid,str) or not SESSION.fullmatch(sid) or not sid.startswith("cs_test_"): raise Rejected("invalid session")
        s,lines=stripe.checkout(sid)
        if s.get("id")!=sid or s.get("livemode") is not False or s.get("mode")!="payment": raise Rejected("session mismatch")
        if s.get("status")!="complete" or s.get("payment_status")!="paid": return "awaiting payment"
        data=lines.get("data",[])
        if lines.get("has_more") is not False or not isinstance(data,list) or len(data)!=1: raise Rejected("unsupported cart")
        line=data[0];price=line.get("price",{}).get("id")
        p=products.get(price)
        if p is None or type(line.get("quantity")) is not int or line["quantity"]!=1: raise Rejected("unrecognized product or quantity")
        if s.get("amount_total")!=p["amount"] or s.get("currency")!=p["currency"] or line.get("amount_total")!=p["amount"] or line.get("currency")!=p["currency"]:
            raise Rejected("amount/currency mismatch")
        with self.connect() as c:
            c.execute("BEGIN IMMEDIATE")
            c.execute("INSERT OR IGNORE INTO orders(sid,price,preset,count,amount,currency,status) VALUES(?,?,?,?,?,?,'pending')",(sid,price,p["preset"],p["count"],p["amount"],p["currency"]))
            row=c.execute("SELECT * FROM orders WHERE sid=?",(sid,)).fetchone()
            if tuple(row[k] for k in ("price","preset","count","amount","currency"))!=(price,p["preset"],p["count"],p["amount"],p["currency"]):
                raise Rejected("conflicting order replay")
        return "accepted"
    def artifact(self,sid):
        return self.artifacts/(hashlib.sha256(sid.encode()).hexdigest()+".zip")
    def next_order(self):
        with self.connect() as c:
            row=c.execute("SELECT * FROM orders WHERE status='pending' ORDER BY sid LIMIT 1").fetchone()
            return dict(row) if row else None
    def _publish(self,sid,archive,keys):
        # Serialize the commit boundary across workers; deterministic files can
        # be regenerated if a process crashes before the database commit.
        data=Path(archive).read_bytes()
        digest=hashlib.sha256(data).hexdigest()
        with self.connect() as c:
            c.execute("BEGIN IMMEDIATE")
            row=c.execute("SELECT * FROM orders WHERE sid=?",(sid,)).fetchone()
            if row is None or row["status"]!="pending": return False
            if len(keys)!=row["count"] or len(set(keys))!=len(keys): raise Rejected("duplicate/incomplete pack")
            for key in keys:
                if c.execute("SELECT 1 FROM keys WHERE canonical=?",(key,)).fetchone(): return False
            target=self.artifact(sid)
            fd,name=tempfile.mkstemp(dir=self.artifacts,prefix=".order-")
            try:
                with os.fdopen(fd,"wb") as file:
                    file.write(data);file.flush();os.fsync(file.fileno())
                os.replace(name,target)
            finally:
                if os.path.exists(name): os.unlink(name)
            c.executemany("INSERT INTO keys VALUES(?,?)",[(key,sid) for key in keys])
            c.execute("UPDATE orders SET status='ready',digest=?,size=? WHERE sid=?",(digest,len(data),sid))
        return True
    @staticmethod
    def _secret_digest(secret):
        if not isinstance(secret,str) or not re.fullmatch(r"[A-Za-z0-9_-]{43}",secret):
            raise Rejected("invalid credential")
        return hashlib.sha256(secret.encode()).hexdigest()
    def issue_claim(self,sid,ttl=3600):
        """Operator authorization boundary; never use a checkout ID as a credential."""
        if type(ttl) is not int or not 60<=ttl<=86400: raise Rejected("invalid claim lifetime")
        claim=secrets.token_urlsafe(32)
        with self.connect() as c:
            c.execute("BEGIN IMMEDIATE")
            if not c.execute("SELECT 1 FROM orders WHERE sid=? AND status='ready'",(sid,)).fetchone(): raise Rejected("order unavailable")
            c.execute("INSERT INTO claims(digest,sid,expires) VALUES(?,?,?)",(self._secret_digest(claim),sid,int(time.time())+ttl))
        return claim
    def redeem_claim(self,claim):
        digest=self._secret_digest(claim);now=int(time.time())
        token=secrets.token_urlsafe(32)
        with self.connect() as c:
            c.execute("BEGIN IMMEDIATE")
            row=c.execute("SELECT c.sid,c.expires FROM claims c JOIN orders o ON c.sid=o.sid WHERE c.digest=? AND c.consumed=0 AND c.expires>? AND o.status='ready'",(digest,now)).fetchone()
            if row is None: raise Rejected("claim unavailable")
            c.execute("UPDATE claims SET consumed=1 WHERE digest=?",(digest,))
            c.execute("INSERT INTO tokens VALUES(?,?,?)",(self._secret_digest(token),row["sid"],now+86400))
        return token
    def prune_credentials(self):
        with self.connect() as c:
            now=int(time.time())
            a=c.execute("DELETE FROM claims WHERE expires<=? OR consumed=1",(now,)).rowcount
            b=c.execute("DELETE FROM tokens WHERE expires<=?",(now,)).rowcount
            return a+b
    def issue_token(self,sid,ttl=86400):
        if type(ttl) is not int or not 60<=ttl<=604800: raise Rejected("invalid token lifetime")
        token=secrets.token_urlsafe(32)
        with self.connect() as c:
            c.execute("BEGIN IMMEDIATE")
            if not c.execute("SELECT 1 FROM orders WHERE sid=? AND status='ready'",(sid,)).fetchone(): raise Rejected("order unavailable")
            c.execute("INSERT INTO tokens VALUES(?,?,?)",(hashlib.sha256(token.encode()).hexdigest(),sid,int(time.time())+ttl))
        return token
    def download(self,token):
        if not re.fullmatch(r"[A-Za-z0-9_-]{43}",token): raise Rejected("invalid token")
        with self.connect() as c:
            row=c.execute("SELECT o.* FROM tokens t JOIN orders o ON t.sid=o.sid WHERE t.digest=? AND t.expires>? AND o.status='ready'",(hashlib.sha256(token.encode()).hexdigest(),int(time.time()))).fetchone()
            if not row: raise Rejected("invalid or expired token")
            data=self.artifact(row["sid"]).read_bytes()
            if len(data)!=row["size"] or not hmac.compare_digest(hashlib.sha256(data).hexdigest(),row["digest"]):
                raise Rejected("artifact integrity failure")
            return data
    def revoke(self,sid):
        with self.connect() as c:
            c.execute("UPDATE orders SET status='revoked' WHERE sid=?",(sid,))
            c.execute("DELETE FROM tokens WHERE sid=?",(sid,))
            c.execute("DELETE FROM claims WHERE sid=?",(sid,))

def work(ledger,exe,inventory=None):
    row=ledger.next_order()
    if row is None: return "idle"
    sid=row["sid"];preset=row["preset"];count=row["count"]
    base=preset in {"number","picture"}
    premium=preset in PREMIUM
    kind=premium_commands(preset,0,count,"unused")[1] if premium else None
    pack="pack-"+kind if premium else ("pack" if base else "pack-custom")
    verify="verify-"+kind if premium else ("check-published" if base else "verify-custom")
    rid=hashlib.sha256(sid.encode()).hexdigest()
    reservation=ledger.delivery_root/("purchase--"+rid)
    def run(*args,check=True):
        return subprocess.run([str(exe),*map(str,args)],check=check,timeout=1800,capture_output=True,text=True)
    def validate_pack(archive,records):
        keys=[]
        with zipfile.ZipFile(archive) as z:
            expected={f"{i:05}{suffix}" for i in range(1,count+1) for suffix in (".json",".svg","-solution.svg",".pdf","-solution.pdf")}
            if premium: expected |= {f"{i:05}-guide.md" for i in range(1,count+1)}
            if set(z.namelist())!=expected or len(z.namelist())!=len(expected) or z.testzip() is not None: raise Rejected("invalid order archive")
            records.mkdir()
            for i in range(1,count+1):
                path=records/f"{i:05}.json";path.write_bytes(z.read(path.name))
                run(verify,path)
                obj=json.loads(path.read_text(encoding="utf-8"))
                p=obj["puzzle"]
                actual=({"number_placement":"number","picture_grid":"picture"}.get(p.get("genre")) if base else p.get("name"))
                if premium:
                    actual="premium-"+kind
                    if kind=="physical":
                        actual="premium-"+p["name"].removesuffix("-premium")
                if actual!=preset: raise Rejected("reserved preset mismatch")
                keys.append(obj["canonical"])
        if len(set(keys))!=count: raise Rejected("duplicate pack")
        return keys
    for attempt in range(32):
        with tempfile.TemporaryDirectory(dir=ledger.root) as tmp:
            tmp=Path(tmp);archive=tmp/"pack.zip"
            if not reservation.exists():
                seed=int.from_bytes(hashlib.sha256(f"commerce-v1:{sid}:{attempt}".encode()).digest()[:8],"big")
                folder=tmp/"candidates"
                if premium and inventory is not None and attempt<16 and inventory.stage(preset,count,folder,attempt,ledger.delivery_root): pass
                elif premium: run(*premium_commands(preset,seed,count,folder)[0])
                else: run("generate" if base else "generate-variant-batch",preset,seed,count,*([2] if base else []),folder)
                run(pack,folder,archive)
                records=tmp/"published"
                validate_pack(archive,records)
                result=run("reserve-purchase",ledger.delivery_root,rid,records,check=False)
                if result.returncode:
                    if "puzzle already delivered to a customer" in result.stderr or "feed locked" in result.stderr:
                        if "feed locked" in result.stderr: time.sleep(min(2,0.1*(attempt+1)))
                        continue
                    raise Rejected("reservation failed: "+result.stderr.strip())
                archive.unlink()
            # The committed reservation is authoritative, even if a different
            # worker won the race or the database transaction previously failed.
            for retry in range(30):
                result=run("reserve-purchase",ledger.delivery_root,rid,reservation/"records",check=False)
                if result.returncode==0:break
                if "feed locked" not in result.stderr:raise Rejected(result.stderr.strip())
                time.sleep(0.2)
            else:raise Rejected("reservation replay lock timeout")
            manifest=json.loads((reservation/"reservation.json").read_text(encoding="utf-8"))
            if manifest["id"]!=rid or len(manifest["keys"])!=count: raise Rejected("reservation mismatch")
            run(pack,reservation/"records",archive)
            keys=validate_pack(archive,tmp/"replayed")
            if set(keys)!=set(manifest["keys"]): raise Rejected("reservation/archive mismatch")
            if ledger._publish(sid,archive,keys): return "ready"
            with ledger.connect() as c:
                status=c.execute("SELECT status FROM orders WHERE sid=?",(sid,)).fetchone()["status"]
            if status!="pending": return status
            raise Rejected("database keys conflict with committed reservation")
    raise Rejected("order uniqueness retry budget exhausted")
