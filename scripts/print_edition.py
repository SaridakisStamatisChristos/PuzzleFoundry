"""Offline paperback production, black ink / white or cream paper, no-bleed interior."""
import argparse, hashlib, json, os, re, shutil, subprocess, tempfile
from pathlib import Path
TRIMS={"6x9":(432,648),"letter":(612,792),"8x10":(576,720)}
PAPERS={"white":.002252,"cream":.0025}
THEMES={"midnight":(.08,.14,.21),"forest":(.08,.24,.18),"burgundy":(.30,.09,.13)}
RULES={
"sudoku":"Fill each row, column and 3 x 3 box with digits 1 through 9.",
"nonogram":"Fill the runs indicated by each row and column; separate successive runs by at least one empty cell.",
"killer":"Apply Sudoku rules. Each cage totals its clue, with no repeated digit in that cage.",
"kakuro":"Fill each white run with distinct digits 1 through 9 totaling its clue.",
"cross-sums":"Fill each white run with distinct digits 1 through 9 totaling its clue.",
"arithmetic":"Use each digit once per row and column. Each cage satisfies its displayed operation and target.",
"star-battle":"Place two stars in each row, column and region. Stars may not touch, even diagonally.",
"battleships":"Locate the fleet using the row and column counts and given clues. Ships may not touch, even diagonally.",
"bridges":"Join islands using one or two bridges, meeting each island degree. Bridges cannot cross; all islands must connect.",
"slitherlink":"Draw a single closed loop along grid edges. Each clue counts its incident loop edges.",
"knight-path":"Connect all cells in one path using chess knight moves, from the indicated start to end.",
"king-path":"Connect all cells in one path using chess king moves, from the indicated start to end.",
}
def run(*a):
    return subprocess.run(list(map(str,a)),check=True,capture_output=True,text=True,timeout=1800).stdout
def geometry(trim,paper,pages):
    w,h=TRIMS[trim]
    limit=(590 if paper=="white" else 550) if trim=="letter" else (828 if paper=="white" else 776)
    if type(pages) is not int or not 24<=pages<=limit or pages%2: raise ValueError("unsupported paperback page count")
    inside=next(m for n,m in [(150,27),(300,36),(500,45),(700,54),(828,63)] if pages<=n)
    spine=pages*PAPERS[paper]*72
    return dict(trim=[w,h],pages=pages,inside=inside,outside=27,vertical=27,spine=spine,cover=[2*w+spine+18,h+18],bleed=9,paper=paper)
def family(raw):
    schema=raw.get("schema")
    if schema=="puzzlefoundry-nonogram-premium-v1": return "nonogram"
    if schema=="puzzlefoundry-killer-v1": return "killer"
    if schema=="puzzlefoundry-physical-v1": return raw["puzzle"]["name"].removesuffix("-premium")
    if raw.get("quality",{}).get("schema")=="puzzlefoundry-sudoku-quality-v1": return "sudoku"
    raise ValueError("not a premium record")
def records_index(records):
    out=[]; keys=set()
    for p in sorted(records.glob("*.json")):
        raw=json.loads(p.read_text(encoding="utf-8")); f=family(raw); key=raw["canonical"]
        if f not in RULES or not isinstance(key,str) or not key or key in keys: raise ValueError("invalid or duplicate record")
        keys.add(key); out.append(dict(file=p.name,family=f,key=key,sha256=hashlib.sha256(p.read_bytes()).hexdigest()))
    if not out: raise ValueError("no premium records")
    return out
def register_font():
    from reportlab.pdfbase import pdfmetrics
    from reportlab.pdfbase.ttfonts import TTFont
    font=os.environ.get("PUZZLEFOUNDRY_COVER_FONT")
    if not font:
        candidate=Path("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
        if candidate.is_file(): font=str(candidate)
    if not font: raise ValueError("set PUZZLEFOUNDRY_COVER_FONT to a licensed embeddable TTF")
    pdfmetrics.registerFont(TTFont("Edition",font))
def textline(c,text,x,y,width,size=12,center=False):
    from reportlab.pdfbase import pdfmetrics
    actual=min(size,width/max(pdfmetrics.stringWidth(text,"Edition",1),1))
    if actual<7: raise ValueError("text too long to print legibly")
    c.setFont("Edition",actual)
    (c.drawCentredString if center else c.drawString)(x,y,text)
def frontmatter(path,g,title,subtitle,author,rights,index):
    from reportlab.pdfgen import canvas
    from reportlab.lib.utils import simpleSplit
    w,h=g["trim"]; c=canvas.Canvas(str(path),pagesize=(w,h),invariant=1,initialFontName="Edition")
    c.setTitle(title); c.setAuthor(author)
    def line(s,y,size=12): textline(c,s,48,y,w-96,size)
    line(title,h-110,26);line(subtitle,h-150,15);line(author,h-190,12);c.showPage()
    line("Publication information",h-65,20)
    y=h-100
    for s in simpleSplit(rights,"Edition",11,w-96):
        line(s,y,11);y-=17
        if y<70: raise ValueError("copyright notice too long")
    line("PuzzleFoundry | Independently verified puzzles",60,10);c.showPage()
    line("Contents",h-65,20);line("How to play",h-105,12)
    line("Puzzles",h-135,12);line("Solutions",h-165,12)
    line(f"{len(index)} puzzles and their matching solutions.",h-210,12);c.showPage()
    line("How to play",h-65,20);y=h-100
    for f in sorted({i["family"] for i in index}):
        chunks=simpleSplit(f.replace("-"," ").title()+": "+RULES[f],"Edition",10,w-96)
        if y-14*len(chunks)<60: c.showPage();line("How to play (continued)",h-65,18);y=h-100
        for s in chunks:line(s,y,10);y-=14
        y-=8
    c.showPage();c.save()
def cover(path,g,title,subtitle,author,theme):
    from reportlab.pdfgen import canvas
    w,h=g["trim"]; spine=g["spine"]; cw,ch=g["cover"]; b=9
    c=canvas.Canvas(str(path),pagesize=(cw,ch),invariant=1,initialFontName="Edition")
    c.setTitle(title+" - cover");c.setAuthor(author)
    c.setFillColorRGB(*THEMES[theme]);c.rect(0,0,cw,ch,fill=1,stroke=0)
    c.setStrokeColorRGB(.65,.72,.72);c.setLineWidth(.7)
    x=b+w+spine
    c.rect(x+27,b+27,w-54,h-54,fill=0,stroke=1)
    # Original vector motif; no answer grid or copyrighted artwork.
    cell=min(w,h)/20; left=x+w/2-3*cell; bottom=b+h*.25
    for row in range(6):
        for col in range(6):
            if (row*3+col*5+row*col)%7<3:
                c.setFillColorRGB(.35,.52,.52);c.rect(left+col*cell,bottom+row*cell,cell,cell,fill=1,stroke=0)
            else:c.rect(left+col*cell,bottom+row*cell,cell,cell,fill=0,stroke=1)
    c.setFillColorRGB(.98,.97,.92)
    for s,y,size in [(title,.79,32),(subtitle,.70,15),(author,.13,13)]:
        textline(c,s,x+w/2,b+h*y,w-80,size,True)
    textline(c,"Independently verified logic puzzles",b+w/2,b+h*.70,w-80,16,True)
    textline(c,"Solutions included",b+w/2,b+h*.62,w-80,12,True)
    if g["pages"]>79 and spine>=18:
        c.saveState();c.translate(b+w+spine/2,b+h/2);c.rotate(90)
        textline(c,title,0,-3,h-80,min(12,spine-9),True);c.restoreState()
    # Reserve both lower corners, including the standard back-right barcode area.
    c.setFillColorRGB(1,1,1);c.rect(b+w-162,b+18,144,86,fill=1,stroke=0)
    c.save()
def embed(source,target):
    run("gs","-dBATCH","-dNOPAUSE","-dSAFER","-sDEVICE=pdfwrite","-dCompatibilityLevel=1.4","-dEmbedAllFonts=true","-dSubsetFonts=true","-sOutputFile="+str(target),"-c","<</NeverEmbed []>> setdistillerparams","-f",source)
def preflight(path,expected,count,g=None):
    from pypdf import PdfReader
    reader=PdfReader(path)
    if reader.is_encrypted or len(reader.pages)!=count: raise ValueError("invalid page count/encryption")
    for p in reader.pages:
        if p.rotation or abs(float(p.mediabox.width)-expected[0])>.1 or abs(float(p.mediabox.height)-expected[1])>.1: raise ValueError("page geometry")
    rows=run("pdffonts",path).splitlines()[2:]
    if not rows or any(not re.search(r"\byes\s+(yes|no)\s+(yes|no)\s+\d+\s+\d+\s*$",row) for row in rows): raise ValueError("unembedded fonts")
    result=subprocess.run(["gs","-dBATCH","-dNOPAUSE","-dSAFER","-sDEVICE=bbox",str(path)],capture_output=True,text=True,check=True,timeout=1800)
    boxes=[list(map(float,x)) for x in re.findall(r"%%HiResBoundingBox:\s+([\d.-]+)\s+([\d.-]+)\s+([\d.-]+)\s+([\d.-]+)",result.stderr)]
    if len(boxes)!=count: raise ValueError("missing visual preflight bounds")
    if g:
        w,h=expected
        for i,(l,b,r,t) in enumerate(boxes):
            if (l,b,r,t)==(0,0,0,0): continue
            left,right=(g["inside"],g["outside"]) if i%2==0 else (g["outside"],g["inside"])
            if l<left-1 or b<g["vertical"]-1 or r>w-right+1 or t>h-g["vertical"]+1: raise ValueError(f"ink outside printable area on page {i+1}")
    return {"pages":count,"fonts":rows,"ink_bounds":boxes}
def build(exe,records,out,title,subtitle,trim,template,paper="white",author="PuzzleFoundry",rights="All rights reserved.",theme="midnight"):
    from pypdf import PdfReader,PdfWriter,Transformation
    from reportlab.pdfgen import canvas
    register_font()
    if any(not isinstance(s,str) or not s.strip() or len(s)>limit or not s.isascii() or any(ord(c)<32 for c in s) for s,limit in [(title,60),(subtitle,80),(author,80),(rights,800)]): raise ValueError("invalid ASCII publication metadata")
    if template not in {"classic","gutter"} or theme not in THEMES: raise ValueError("invalid template/theme")
    index=records_index(records)
    w,h=TRIMS[trim]
    if out.exists():raise FileExistsError(out)
    out.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out.parent) as temp:
        tmp=Path(temp); raw=tmp/"native.pdf"; front=tmp/"front.pdf"; combined=tmp/"combined.pdf"
        interior=tmp/"interior.pdf"; cover_pdf=tmp/"cover.pdf"
        # Snapshot source records before proof checking, for consistent manifest.
        snapshot=tmp/"records";snapshot.mkdir()
        for i in index:
            data=(records/i["file"]).read_bytes()
            if hashlib.sha256(data).hexdigest()!=i["sha256"]:raise ValueError("record changed during build")
            (snapshot/i["file"]).write_bytes(data)
        run(exe,"book-industrial",snapshot,title,subtitle,trim,"classic",raw)
        native=PdfReader(raw)
        if len(native.pages)!=2+2*len(index):raise ValueError("native page count mismatch")
        frontmatter(front,{"trim":[w,h]},title,subtitle,author,rights,index)
        fm=PdfReader(front)
        # Native title is replaced by production front matter, solutions divider retained.
        sources=list(fm.pages)+list(native.pages)[1:]
        n=max(24,len(sources)+(len(sources)%2))
        g=geometry(trim,paper,n)
        if template=="classic":g["outside"]=max(g["inside"],g["outside"])
        writer=PdfWriter()
        for i in range(n):
            page=writer.add_blank_page(width=w,height=h)
            if i>=len(sources):continue
            left,right=(g["inside"],g["outside"]) if i%2==0 else (g["outside"],g["inside"])
            scale=min((w-left-right-4)/w,(h-2*g["vertical"]-4)/h)
            x=left+(w-left-right-w*scale)/2;y=(h-h*scale)/2
            page.merge_transformed_page(sources[i],Transformation().scale(scale).translate(x,y))
        writer.add_metadata({"/Title":title,"/Author":author,"/Subject":subtitle})
        with combined.open("wb") as f:writer.write(f)
        embed(combined,interior);cover(cover_pdf,g,title,subtitle,author,theme)
        evidence={"interior":preflight(interior,[w,h],n,g),"cover":preflight(cover_pdf,g["cover"],1)}
        (tmp/"preflight.json").write_text(json.dumps(evidence,indent=2))
        preview=tmp/"preview";preview.mkdir()
        for p,num in [(interior,len(fm.pages)+1),(cover_pdf,1)]:
            run("pdftoppm","-f",num,"-l",num,"-r",100,"-png","-singlefile",p,preview/p.stem)
        manifest=dict(schema="puzzlefoundry-print-v2",title=title,subtitle=subtitle,author=author,rights=rights,theme=theme,template=template,geometry=g,records=index,vendor_certified=False,sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in (interior,cover_pdf,tmp/"preflight.json")})
        (tmp/"manifest.json").write_text(json.dumps(manifest,indent=2))
        package=tmp/"edition";package.mkdir()
        for p in (interior,cover_pdf,tmp/"manifest.json",tmp/"preflight.json",preview):shutil.move(str(p),str(package/p.name))
        # Same-filesystem publication; no overwrite of an existing edition.
        if out.exists():raise FileExistsError(out)
        package.rename(out)
if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("exe",type=Path);p.add_argument("records",type=Path);p.add_argument("out",type=Path)
    p.add_argument("--title",required=True);p.add_argument("--subtitle",default="Logic puzzle collection");p.add_argument("--author",default="PuzzleFoundry");p.add_argument("--rights",default="All rights reserved.")
    p.add_argument("--trim",choices=TRIMS,default="letter");p.add_argument("--template",choices=["classic","gutter"],default="gutter");p.add_argument("--paper",choices=PAPERS,default="white");p.add_argument("--theme",choices=THEMES,default="midnight")
    a=p.parse_args();build(a.exe.resolve(),a.records.resolve(),a.out.resolve(),a.title,a.subtitle,a.trim,a.template,a.paper,a.author,a.rights,a.theme)
