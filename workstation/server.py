"""Local-only PuzzleFoundry workstation. No external service or payment access."""
import argparse, concurrent.futures, hashlib, hmac, json, os, re, secrets, shutil
import subprocess, sys, threading, time, uuid, webbrowser
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

REPO=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(REPO))
from commerce.fulfillment import PREMIUM
from commerce.inventory import Inventory
from scripts.print_edition import TRIMS,PAPERS,THEMES

ID=re.compile(r"[a-f0-9]{32}\Z")
SEED=re.compile(r"[0-9]{1,20}\Z")
THEME_CHOICES=("mixed","cat","fish","butterfly","sailboat","rocket","car","house","tree","mountain","heart","diamond","mushroom","abstract-orb","abstract-mosaic")
DIFFICULTIES={
    "sudoku":("beginner","easy","medium","hard","expert"),
    "nonogram":("any","beginner","easy","medium","hard","expert"),
    "killer":("easy","medium","hard"),
    "physical":("any","easy","medium","hard"),
}
STATIC={"/app.mjs":("app.mjs","text/javascript"),"/style.css":("style.css","text/css")}
MIME={".svg":"image/svg+xml",".pdf":"application/pdf",".zip":"application/zip",".json":"application/json",".png":"image/png",".md":"text/plain; charset=utf-8"}
class Invalid(ValueError):pass

def string(v,name,limit):
    if not isinstance(v,str) or not v.strip() or len(v)>limit or not v.isascii() or any(ord(c)<32 for c in v):
        raise Invalid("invalid "+name)
    return v

def choice(v,allowed,name):
    if not isinstance(v,str) or v not in allowed:raise Invalid("invalid "+name)
    return v

def integer(v,lo,hi,name):
    if type(v) is not int or not lo<=v<=hi:raise Invalid("invalid "+name)
    return v

def kind(preset):
    f=preset.removeprefix("premium-")
    return f if f in ("sudoku","nonogram","killer") else "physical"

def validate(data):
    if not isinstance(data,dict):raise Invalid("expected JSON object")
    action=choice(data.get("action"),("generate","inventory","book"),"action")
    if action=="generate":
        allowed={"action","preset","tier","seed","count","budget","theme","height","width"}
        if set(data)-allowed:raise Invalid("unknown generation fields")
        p=choice(data.get("preset"),PREMIUM,"preset");k=kind(p)
        tier=choice(data.get("tier"),DIFFICULTIES[k],"difficulty")
        seed=data.get("seed")
        if not isinstance(seed,str) or not SEED.fullmatch(seed) or int(seed)>=2**64:raise Invalid("invalid uint64 seed")
        count=integer(data.get("count"),1,100,"count")
        budget=integer(data.get("budget",100000),count,100000,"budget")
        result=dict(action=action,preset=p,tier=tier,seed=seed,count=count,budget=budget)
        if k=="nonogram":
            result.update(theme=choice(data.get("theme","mixed"),THEME_CHOICES,"theme"),height=integer(data.get("height",15),5,50,"height"),width=integer(data.get("width",15),5,50,"width"))
            if result["theme"].startswith("abstract-") and (result["height"],result["width"])!=(10,10):raise Invalid("abstract themes require 10 x 10")
        return result
    jobs=data.get("jobs")
    if not isinstance(jobs,list) or not 1<=len(jobs)<=100 or any(not isinstance(i,str) or not ID.fullmatch(i) for i in jobs) or len(set(jobs))!=len(jobs):raise Invalid("invalid batch selection")
    if action=="inventory":
        if set(data)!={"action","jobs"}:raise Invalid("unknown inventory fields")
        return dict(action=action,jobs=jobs)
    if set(data)-{"action","jobs","title","subtitle","author","rights","trim","template","paper","theme","print"}:raise Invalid("unknown book fields")
    full=data.get("print",False)
    if type(full) is not bool:raise Invalid("invalid print option")
    return dict(action=action,jobs=jobs,title=string(data.get("title"),"title",60),subtitle=string(data.get("subtitle","Logic puzzle collection"),"subtitle",80),author=string(data.get("author","PuzzleFoundry"),"author",80),rights=string(data.get("rights","All rights reserved."),"rights",800),trim=choice(data.get("trim","letter"),TRIMS,"trim"),template=choice(data.get("template","gutter"),("classic","gutter"),"template"),paper=choice(data.get("paper","white"),PAPERS,"paper"),theme=choice(data.get("theme","midnight"),THEMES,"cover theme"),print=full)

def args_for(d,folder):
    p=d["preset"]; k=kind(p); common=(d["seed"],d["count"],d["budget"],folder)
    if k=="sudoku":return ("sudoku-premium",d["tier"],*common)
    if k=="killer":return ("killer-premium",d["tier"],*common)
    if k=="nonogram":return ("nonogram-premium",d["theme"],d["height"],d["width"],d["tier"],*common)
    return ("physical-premium",p.removeprefix("premium-"),*common,d["tier"])

def atomic_json(path,value):
    temp=path.with_suffix(".tmp")
    with temp.open("w",encoding="utf-8") as f:
        json.dump(value,f,ensure_ascii=True);f.flush();os.fsync(f.fileno())
    os.replace(temp,path)

class Workstation:
    def __init__(self,root,exe,delivery_root=None,inventory_root=None):
        self.root=Path(root).resolve();self.root.mkdir(parents=True,exist_ok=True)
        self.exe=Path(exe).resolve()
        if not self.exe.is_file():raise Invalid("Rust executable missing")
        self.lock_path=self.root/".workstation-lock"
        try:self.lock_path.mkdir()
        except FileExistsError:raise Invalid("workspace locked; stop existing workstation before clearing a stale lock")
        self.guard=threading.RLock();self.pool=None
        try:
            self.jobs=self.root/"jobs";self.jobs.mkdir(exist_ok=True)
            self.delivery=Path(delivery_root).resolve() if delivery_root else None
            self.inventory=Inventory(inventory_root or self.root/"inventory",self.exe)
            for p in self.jobs.iterdir():
                if p.is_dir() and not p.is_symlink() and ID.fullmatch(p.name):
                    s=self.state(p.name)
                    if s["status"] in ("queued","running"):
                        s.update(status="interrupted",error="Workstation stopped before completion");atomic_json(p/"state.json",s)
            self.pool=concurrent.futures.ThreadPoolExecutor(max_workers=1)
        except BaseException:
            self.lock_path.rmdir();raise
    def close(self):
        if self.pool:self.pool.shutdown(wait=True)
        self.lock_path.rmdir()
    def state(self,jid):
        if not ID.fullmatch(jid):raise Invalid("invalid job ID")
        p=self.jobs/jid
        if p.is_symlink() or not (p/"state.json").is_file():raise Invalid("unknown job")
        return json.loads((p/"state.json").read_text(encoding="utf-8"))
    def list(self):
        with self.guard:
            rows=[self.state(p.name) for p in self.jobs.iterdir() if p.is_dir() and not p.is_symlink() and ID.fullmatch(p.name)]
            return sorted(rows,key=lambda x:x["created"],reverse=True)
    def submit(self,raw):
        d=validate(raw)
        with self.guard:
            if sum(s["status"] in ("queued","running") for s in self.list())>=8:raise Invalid("job queue full")
            for jid in d.get("jobs",[]):
                s=self.state(jid)
                if s["status"]!="ready" or s["request"]["action"]!="generate":raise Invalid("select completed generation batches")
            jid=uuid.uuid4().hex;folder=self.jobs/jid;folder.mkdir()
            s=dict(id=jid,created=time.time(),status="queued",request=d,files=[],result={})
            atomic_json(folder/"state.json",s)
            self.pool.submit(self.execute,jid)
            return s
    def run(self,*args,python=False):
        cmd=[sys.executable] if python else [str(self.exe)]
        result=subprocess.run(cmd+list(map(str,args)),capture_output=True,text=True,timeout=5400,check=False)
        if result.returncode:raise Invalid((result.stderr or result.stdout or "command failed")[-3000:])
        return result.stdout
    def execute(self,jid):
        folder=self.jobs/jid
        with self.guard:
            s=self.state(jid);s["status"]="running";atomic_json(folder/"state.json",s)
        d=s["request"];files=[];result={}
        try:
            if d["action"]=="generate":
                records=folder/"records";k=kind(d["preset"])
                result=json.loads(self.run(*args_for(d,records)))
                paths=sorted(records.glob("*.json"))
                if len(paths)!=d["count"] or result.get("accepted")!=d["count"]:raise Invalid("incomplete generation")
                for p in paths:self.run("verify-"+k,p)
                self.run("pack-"+k,records,folder/"puzzles.zip")
                files=["puzzles.zip"]+["records/"+p.name for p in sorted(records.iterdir()) if p.is_file() and p.suffix in (".json",".svg")]
            elif d["action"]=="inventory":
                imported=0
                for batch in d["jobs"]:
                    b=self.state(batch);imported+=self.inventory.ingest(b["request"]["preset"],self.jobs/batch/"records")
                result={"imported":imported}
            else:
                records=folder/"records";records.mkdir();keys=set();n=0
                for batch in d["jobs"]:
                    for p in sorted((self.jobs/batch/"records").glob("*.json")):
                        raw=p.read_bytes();key=json.loads(raw)["canonical"]
                        if key in keys:raise Invalid("duplicate in selected edition")
                        keys.add(key);n+=1
                        if n>1000:raise Invalid("edition exceeds 1000 puzzles")
                        (records/f"{n:05}.json").write_bytes(raw)
                if d["print"]:
                    self.run(REPO/"scripts/print_edition.py",self.exe,records,folder/"edition","--title="+d["title"],"--subtitle="+d["subtitle"],"--author="+d["author"],"--rights="+d["rights"],"--trim="+d["trim"],"--template="+d["template"],"--paper="+d["paper"],"--theme="+d["theme"],python=True)
                    files=["edition/"+p for p in ("interior.pdf","cover.pdf","manifest.json","preflight.json","preview/interior.png","preview/cover.png")]
                else:
                    self.run("book-industrial",records,d["title"],d["subtitle"],d["trim"],d["template"],folder/"book.pdf")
                    files=["book.pdf"]
                result={"puzzles":n}
            s.update(status="ready",files=files,result=result)
        except Exception as e:
            s.update(status="failed",error=str(e)[-3000:],files=[])
        finally:
            with self.guard:atomic_json(folder/"state.json",s)
    def file(self,jid,name):
        s=self.state(jid)
        if s["status"]!="ready" or name not in s["files"]:raise Invalid("unknown artifact")
        base=self.jobs/jid;path=base/name
        if not path.resolve().is_relative_to(base.resolve()) or path.is_symlink() or not path.is_file() or path.suffix not in MIME:raise Invalid("invalid artifact")
        return path

class LocalServer(ThreadingHTTPServer):
    daemon_threads=True
    request_queue_size=16
    def __init__(self,addr,ws):
        self.ws=ws;self.token=secrets.token_urlsafe(32);self.slots=threading.BoundedSemaphore(16)
        super().__init__(addr,Handler)
        self.origin="http://127.0.0.1:"+str(self.server_port)
    def process_request(self,request,address):
        if not self.slots.acquire(False):self.shutdown_request(request);return
        try:super().process_request(request,address)
        except BaseException:self.slots.release();raise
    def process_request_thread(self,request,address):
        try:super().process_request_thread(request,address)
        finally:self.slots.release()

class Handler(BaseHTTPRequestHandler):
    def log_message(self,*args):pass
    def setup(self):super().setup();self.connection.settimeout(15)
    def headers_for(self,status,mime,length,download=None):
        self.send_response(status);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(length))
        self.send_header("Cache-Control","no-store");self.send_header("X-Content-Type-Options","nosniff")
        self.send_header("Referrer-Policy","no-referrer");self.send_header("X-Frame-Options","DENY")
        self.send_header("Content-Security-Policy","default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob: data:; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'")
        if download:self.send_header("Content-Disposition",'attachment; filename="'+download+'"')
        self.end_headers()
    def reply(self,status,data,mime="application/json"):
        if not isinstance(data,bytes):data=json.dumps(data).encode()
        self.headers_for(status,mime,len(data));self.wfile.write(data)
    def trusted(self,api=False):
        if self.headers.get_all("Host")!=[self.server.origin.removeprefix("http://")]:return False
        if self.headers.get_all("Origin",[]) not in ([],[self.server.origin]):return False
        if self.headers.get("Sec-Fetch-Site") not in (None,"none","same-origin"):return False
        if api:
            token=self.headers.get_all("X-Workstation-Token",[])
            return len(token)==1 and hmac.compare_digest(token[0].encode(),self.server.token.encode())
        return True
    def do_GET(self):
        if not self.trusted(self.path.startswith("/api/")):self.reply(403,{"error":"forbidden"});return
        try:
            if self.path=="/":
                html=(Path(__file__).with_name("index.html")).read_text().replace("__TOKEN__",self.server.token)
                self.reply(200,html.encode(),"text/html; charset=utf-8")
            elif self.path in STATIC:
                name,mime=STATIC[self.path];self.reply(200,Path(__file__).with_name(name).read_bytes(),mime)
            elif self.path=="/api/config":self.reply(200,dict(presets=sorted(PREMIUM),tiers=DIFFICULTIES,themes=THEME_CHOICES,trims=list(TRIMS),papers=list(PAPERS),covers=list(THEMES)))
            elif self.path=="/api/jobs":self.reply(200,self.server.ws.list())
            elif self.path=="/api/inventory":self.reply(200,self.server.ws.inventory.stats(self.server.ws.delivery))
            elif self.path.startswith("/api/file/"):
                parts=self.path.split("/",4)
                if len(parts)!=5:raise Invalid("invalid file path")
                p=self.server.ws.file(parts[3],parts[4])
                with p.open("rb") as f:
                    self.headers_for(200,MIME[p.suffix],p.stat().st_size,p.name);shutil.copyfileobj(f,self.wfile)
            else:self.reply(404,{"error":"not found"})
        except Invalid as e:self.reply(400,{"error":str(e)})
        except (BrokenPipeError,ConnectionResetError):pass
        except Exception:self.reply(500,{"error":"local operation failed"})
    def do_POST(self):
        if not self.trusted(True):self.reply(403,{"error":"forbidden"});return
        try:
            if self.path!="/api/jobs":self.reply(404,{"error":"not found"});return
            lengths=self.headers.get_all("Content-Length",[])
            if self.headers.get("Transfer-Encoding") or len(lengths)!=1 or not lengths[0].isdigit() or len(lengths[0])>6 or not 0<int(lengths[0])<=65536:raise Invalid("invalid request size")
            if self.headers.get("Content-Type")!="application/json":raise Invalid("JSON required")
            raw=self.rfile.read(int(lengths[0]))
            if len(raw)!=int(lengths[0]):raise Invalid("truncated request")
            self.reply(202,self.server.ws.submit(json.loads(raw)))
        except (Invalid,ValueError) as e:self.reply(400,{"error":str(e)})
        except Exception:self.reply(500,{"error":"local operation failed"})

def main():
    p=argparse.ArgumentParser();p.add_argument("exe",type=Path);p.add_argument("workspace",type=Path)
    p.add_argument("--port",type=int,default=8095);p.add_argument("--inventory",type=Path);p.add_argument("--delivery-root",type=Path);p.add_argument("--no-browser",action="store_true")
    a=p.parse_args();ws=Workstation(a.workspace,a.exe,a.delivery_root,a.inventory)
    try:
        with LocalServer(("127.0.0.1",a.port),ws) as server:
            print(server.origin,flush=True)
            if not a.no_browser:webbrowser.open(server.origin)
            try:server.serve_forever()
            except KeyboardInterrupt:pass
    finally:ws.close()
if __name__=="__main__":main()
