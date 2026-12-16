"""Offline print edition: native puzzle vectors, embedded fonts, preflight, cover.
Requires Ghostscript, Poppler and reportlab installed by the operator.
"""
import argparse,json,re,subprocess,tempfile,hashlib,shutil
from pathlib import Path
TRIMS={"6x9":(432,648),"letter":(612,792),"8x10":(576,720)}
def run(*a):
    return subprocess.run(list(map(str,a)),check=True,capture_output=True,text=True,timeout=1800).stdout
def build(exe,records,out,title,subtitle,trim,template,paper):
    from reportlab.pdfgen import canvas
    from reportlab.pdfbase import pdfmetrics
    from reportlab.pdfbase.ttfonts import TTFont
    import os
    font=os.environ.get("PUZZLEFOUNDRY_COVER_FONT")
    if not font: raise ValueError("set PUZZLEFOUNDRY_COVER_FONT to a licensed embeddable TTF")
    pdfmetrics.registerFont(TTFont("Cover",font))
    w,h=TRIMS[trim]
    if out.exists(): raise FileExistsError(out)
    with tempfile.TemporaryDirectory(dir=out.parent) as tmp:
        tmp=Path(tmp); raw=tmp/"native.pdf"; interior=tmp/"interior.pdf"
        run(exe,"book-industrial",records,title,subtitle,trim,template,raw)
        run("gs","-dBATCH","-dNOPAUSE","-dSAFER","-sDEVICE=pdfwrite","-dCompatibilityLevel=1.4","-dEmbedAllFonts=true","-dSubsetFonts=true","-sOutputFile="+str(interior),"-c","<</NeverEmbed []>> setdistillerparams","-f",raw)
        info=run("pdfinfo",interior)
        pages=int(re.search(r"^Pages:\s+(\d+)",info,re.M)[1])
        size=re.search(r"^Page size:\s+([\d.]+) x ([\d.]+) pts",info,re.M)
        if not size or (float(size[1]),float(size[2]))!=(w,h): raise ValueError("trim mismatch")
        if pages<24 or pages%2: raise ValueError("print edition requires at least 24 even-numbered pages")
        spine=pages*paper*72
        bleed=9
        cover=tmp/"cover.pdf"; c=canvas.Canvas(str(cover),pagesize=(2*w+spine+2*bleed,h+2*bleed),invariant=1)
        c.setFillColorRGB(.08,.14,.21);c.rect(0,0,2*w+spine+2*bleed,h+2*bleed,fill=1,stroke=0)
        c.setFillColorRGB(.94,.94,.9)
        def centered(txt,x,y,maxsize,width):
            size=min(maxsize,width/max(pdfmetrics.stringWidth(txt,"Cover",1),1))
            c.setFont("Cover",size);c.drawCentredString(x,y,txt)
        x=bleed+w+spine+w/2
        centered(title,x,h*.70,32,w-72);centered(subtitle,x,h*.60,15,w-72)
        centered("PuzzleFoundry",x,60,14,w-72)
        centered("A collection of independently verified logic puzzles.",bleed+w/2,h*.60,14,w-72)
        # Keep the back-cover barcode area blank.
        c.setFillColorRGB(1,1,1);c.rect(bleed+w-162,bleed+24,144,86,fill=1,stroke=0)
        c.save()
        for p in (interior,cover):
            rows=run("pdffonts",p).splitlines()[2:]
            if not rows or any(not re.search(r"\byes\s+(yes|no)\s+(yes|no)\s+\d+\s+\d+\s*$",row) for row in rows): raise ValueError("unembedded fonts: "+p.name)
        result={"pages":pages,"trim_points":[w,h],"spine_points":spine,"paper_inches_per_page":paper,"template":template,"vendor_certified":False,"sha256":{p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in (interior,cover)}}
        (tmp/"manifest.json").write_text(json.dumps(result,indent=2))
        raw.unlink()
        shutil.move(str(tmp),str(out))
if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("exe",type=Path);p.add_argument("records",type=Path);p.add_argument("out",type=Path);p.add_argument("--title",required=True);p.add_argument("--subtitle",default="Logic puzzle collection");p.add_argument("--trim",choices=TRIMS,default="letter");p.add_argument("--template",choices=["classic","gutter"],default="gutter");p.add_argument("--paper",type=float,default=.002252);a=p.parse_args()
    if not .001<=a.paper<=.01: p.error("invalid paper thickness")
    build(a.exe.resolve(),a.records.resolve(),a.out.resolve(),a.title,a.subtitle,a.trim,a.template,a.paper)
