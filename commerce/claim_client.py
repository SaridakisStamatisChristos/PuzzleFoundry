"""Redeem an operator-delivered one-time claim and save a private ZIP.
Credentials are entered interactively, never placed in URLs or CLI arguments.
"""
import argparse
import getpass
import json
import os
import re
import tempfile
import urllib.parse
import urllib.request
from pathlib import Path
from fulfillment import NoRedirect
def endpoint(value):
    u=urllib.parse.urlsplit(value)
    if u.username or u.password or u.query or u.fragment or u.path not in ("","/") or not u.hostname:
        raise ValueError("use a service origin without paths or credentials")
    if u.scheme!="https" and not (u.scheme=="http" and u.hostname in {"127.0.0.1","localhost","::1"}):
        raise ValueError("HTTPS required except explicit loopback testing")
    return value.rstrip("/")
def save(origin,claim,out):
    if not re.fullmatch(r"[A-Za-z0-9_-]{43}",claim): raise ValueError("invalid claim")
    if out.exists() or out.is_symlink(): raise FileExistsError(out)
    opener=urllib.request.build_opener(NoRedirect())
    def request(path,secret,method):
        return opener.open(urllib.request.Request(origin+path,method=method,headers={"Authorization":"Bearer "+secret}),timeout=60)
    with request("/claim",claim,"POST") as response:
        raw=response.read(4097)
        if len(raw)>4096: raise ValueError("invalid response")
        token=json.loads(raw)["download_token"]
        if not re.fullmatch(r"[A-Za-z0-9_-]{43}",token): raise ValueError("invalid token response")
    # Keep the download token available only if recovery is needed. The claim
    # itself is spent after exchange; do not silently lose a paid entitlement.
    try:
        download(origin,token,out,opener)
    except Exception:
        print("Claim redeemed; retain this private recovery download token:",token)
        raise
def download(origin,token,out,opener=None):
    if not re.fullmatch(r"[A-Za-z0-9_-]{43}",token): raise ValueError("invalid token")
    if out.exists() or out.is_symlink(): raise FileExistsError(out)
    opener=opener or urllib.request.build_opener(NoRedirect())
    req=urllib.request.Request(origin+"/download",headers={"Authorization":"Bearer "+token})
    out.parent.mkdir(parents=True,exist_ok=True)
    fd,name=tempfile.mkstemp(dir=out.parent,prefix=".download-")
    try:
        with os.fdopen(fd,"wb") as file,opener.open(req,timeout=60) as response:
            total=0
            if response.headers.get_content_type()!="application/zip": raise ValueError("unexpected response type")
            while chunk:=response.read(65536):
                total+=len(chunk)
                if total>256*1024*1024: raise ValueError("download exceeds size limit")
                file.write(chunk)
            file.flush();os.fsync(file.fileno())
        # No overwrite, including a concurrent file creation.
        os.link(name,out)
    finally:
        os.unlink(name)
if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("origin");p.add_argument("output",type=Path);p.add_argument("--recovery-token",action="store_true")
    a=p.parse_args();origin=endpoint(a.origin)
    secret=getpass.getpass("Private download token: " if a.recovery_token else "One-time claim code: ")
    if a.recovery_token: download(origin,secret,a.output)
    else: save(origin,secret,a.output)
    print("Saved private package.")
