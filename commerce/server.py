"""Loopback-only test webhook receiver and bearer-token download endpoint.
Use a trusted TLS reverse proxy for remote testing; no production launch.
"""
import argparse
import json
import os
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
from pathlib import Path
from fulfillment import Ledger,Stripe,Rejected,verify_event,validate_products,work

def handler(ledger,stripe,secret,products):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self,*args): pass # Do not log request identifiers or tokens.
        def reply(self,status,data=b"",mime="application/json"):
            self.send_response(status)
            self.send_header("Content-Type",mime)
            self.send_header("Content-Length",str(len(data)))
            self.send_header("Cache-Control","no-store")
            self.send_header("X-Content-Type-Options","nosniff")
            if mime=="application/zip": self.send_header("Content-Disposition",'attachment; filename="puzzles.zip"')
            self.end_headers();self.wfile.write(data)
        def setup(self):
            super().setup()
            self.connection.settimeout(20)
        def do_POST(self):
            if self.path!="/webhook": self.reply(404);return
            try:
                if self.headers.get("Transfer-Encoding"): raise Rejected("unsupported encoding")
                size=int(self.headers.get("Content-Length","-1"))
                if not 0<size<=1024*1024: raise Rejected("invalid body length")
                body=self.rfile.read(size)
                if len(body)!=size: raise Rejected("truncated body")
                event=verify_event(body,self.headers.get("Stripe-Signature",""),secret)
                result=ledger.ingest(event,stripe,products)
                self.reply(200,json.dumps({"status":result}).encode())
            except (Rejected,ValueError,AttributeError,TypeError):
                self.reply(400,b'{"error":"rejected"}')
            except Exception:
                self.reply(503,b'{"error":"temporarily unavailable"}')
        def do_GET(self):
            if self.path!="/download": self.reply(404);return
            try:
                header=self.headers.get("Authorization","")
                if not header.startswith("Bearer "): raise Rejected("missing token")
                self.reply(200,ledger.download(header[7:]),"application/zip")
            except Rejected: self.reply(403,b'{"error":"unavailable"}')
            except Exception: self.reply(503,b'{"error":"temporarily unavailable"}')
    return Handler

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--root",type=Path,required=True)
    p.add_argument("--delivery-root",type=Path,help="shared Rust daily delivery/reservation ledger")
    sub=p.add_subparsers(dest="command",required=True)
    serve=sub.add_parser("serve");serve.add_argument("--products",type=Path,required=True);serve.add_argument("--port",type=int,default=8091)
    worker=sub.add_parser("work");worker.add_argument("executable",type=Path)
    token=sub.add_parser("token");token.add_argument("session");token.add_argument("--ttl",type=int,default=86400)
    revoke=sub.add_parser("revoke");revoke.add_argument("session")
    a=p.parse_args();ledger=Ledger(a.root,a.delivery_root)
    if a.command=="serve":
        stripe=Stripe(os.environ.get("STRIPE_TEST_KEY",""))
        secret=os.environ.get("STRIPE_WEBHOOK_SECRET","")
        if not secret.startswith("whsec_"): p.error("missing webhook secret")
        products=validate_products(json.loads(a.products.read_text(encoding="utf-8")))
        ThreadingHTTPServer(("127.0.0.1",a.port),handler(ledger,stripe,secret,products)).serve_forever()
    elif a.command=="work": print(work(ledger,a.executable.resolve()))
    elif a.command=="token": print(ledger.issue_token(a.session,a.ttl))
    elif a.command=="revoke": ledger.revoke(a.session)
