#!/usr/bin/env python3
"""Render portable, deterministic SVGs from Telos documentation diagram models."""
import argparse
import json
import re
import sys
import textwrap
from pathlib import Path
from xml.sax.saxutils import escape
import semantic_views
from orthogonal import route_cards

DEV = Path(__file__).resolve().parents[2]
REPO = DEV.parents[3]
PALETTE = {
    "class": ("#E9EFFA", "#315B99"),
    "data": ("#E5F4EF", "#16715B"),
    "value": ("#E5F4EF", "#16715B"),
    "shape": ("#E5F3F7", "#23748A"),
    "metaclass": ("#F1EBF9", "#7452A4"),
    "trait": ("#F1EBF9", "#7452A4"),
    "protocol": ("#E5F3F7", "#23748A"),
    "callable": ("#FCF1DF", "#98621C"),
    "static": ("#EEF0F3", "#586574"),
    "neutral": ("#F3F5F7", "#657383"),
    "family": ("#FCF1DF", "#98621C"), "method": ("#FCF1DF", "#98621C"),
    "evidence": ("#F1EBF9", "#7452A4"), "object": ("#E9EFFA", "#315B99"),
}
RELATIONS = {
    "superclass": ("is", "#315B99", ""),
    "class-of": ("class-of", "#7452A4", "6 4"),
    "conformance": ("|=", "#7452A4", "6 3"),
    "subtype": ("<:", "#16715B", "2 3"),
    "equality": ("==", "#16715B", ""),
    "forwarding": ("forward", "#98621C", "6 3"),
    "dependency": ("requires", "#586574", "4 3"),
    "invocation": ("call", "#586574", ""),
}
CELL = {"neutral": ("#F3F5F7", "#657383"), "selected": ("#E5F4EF", "#16715B"),
        "conditional": ("#FCF1DF", "#98621C"), "rejected": ("#FDEAEA", "#A33B3B")}
KINDS = {"organization-map", "hierarchy", "anatomy", "pipeline", "matrix",
         "composition", "parallel-hierarchy", "relation-graph", "sequence", "state-machine", "type-lattice", "structural-lanes"} | semantic_views.KINDS

class Invalid(ValueError):
    pass

def require(condition, message):
    if not condition:
        raise Invalid(message)

def obj(value, required, optional=()):
    require(isinstance(value, dict), "expected object")
    require(set(required) <= set(value), "missing keys: " + ", ".join(sorted(set(required)-set(value))))
    require(set(value) <= set(required)|set(optional), "unknown keys: " + ", ".join(sorted(set(value)-set(required)-set(optional))))

def string(value):
    require(isinstance(value, str) and bool(value.strip()), "expected nonempty string")
    require(len(value) <= 900, "text too long; split the diagram")
    require(not any(ord(c)<32 for c in value), "control characters are not supported")
    return value

def array(value, limit=40):
    require(isinstance(value, list) and 0 < len(value) <= limit, "expected nonempty bounded array")
    return value

def tone(value):
    require(value in PALETTE, "unknown node kind: " + str(value))

def card(value):
    obj(value, ("label",), ("kind", "detail"))
    string(value["label"])
    tone(value.get("kind", "neutral"))
    if "detail" in value:
        string(value["detail"])

def unique(items):
    require(len(items)==len(set(items)), "duplicate identity or label")

def validate(m):
    obj(m, ("version","id","kind","title","description","sources","scope","body"), ("source_links","navigation"))
    require(type(m["version"]) is int and m["version"]==1, "unsupported model version")
    require(re.fullmatch(r"[a-z0-9][a-z0-9-]*", string(m["id"])) is not None, "invalid diagram ID")
    require(m["kind"] in KINDS, "unknown diagram kind")
    for k in ("title","description","scope"):
        string(m[k])
    require(m["scope"] in ("specification","source-backed","illustrative","editorial"), "unknown provenance scope")
    for p in array(m["sources"]):
        p=Path(string(p))
        require(not p.is_absolute() and ".." not in p.parts, "source must be repository-relative")
        target=(REPO/p).resolve()
        require(REPO in target.parents and target.exists(), "missing/outside source: "+str(p))
    b=m["body"]; k=m["kind"]
    if k in semantic_views.KINDS:
        semantic_views.validate_body(k,b,sys.modules[__name__])
    elif k in ("organization-map","anatomy"):
        obj(b, ("groups",))
        for g in array(b["groups"], 12):
            obj(g, ("label","members"), ("kind","detail"))
            string(g["label"]); tone(g.get("kind","neutral"))
            if "detail" in g: string(g["detail"])
            for item in array(g["members"], 24): card(item)
        unique([g["label"] for g in b["groups"]])
    elif k=="hierarchy":
        obj(b, ("root","edge_label"))
        string(b["edge_label"])
        ids=[]
        def visit(n, depth):
            require(depth <= 8, "hierarchy too deep")
            obj(n, ("id","label"), ("kind","detail","children"))
            ids.append(string(n["id"]))
            card({k:v for k,v in n.items() if k in ("label","kind","detail")})
            for c in array(n["children"], 12) if "children" in n else []: visit(c,depth+1)
        visit(b["root"],0); unique(ids); require(len(ids)<=50,"too many hierarchy nodes")
    elif k=="pipeline":
        obj(b, ("stages","connections"))
        stages=array(b["stages"],8)
        for s in stages:
            obj(s, ("label","input","output"), ("detail","kind"))
            card({k:v for k,v in s.items() if k in ("label","kind","detail")})
            string(s["input"]); string(s["output"])
        require(isinstance(b["connections"],list) and len(b["connections"])==len(stages)-1,"expected one connection per adjacent pair")
        for i,c in enumerate(b["connections"]):
            obj(c, ("kind",))
            require(c["kind"] in ("equal","mismatch","illustrative"),"invalid connection")
            if c["kind"] in ("equal","mismatch"):
                same=stages[i]["output"]==stages[i+1]["input"]
                require(same==(c["kind"]=="equal"),"connection contradicts displayed port labels")
    elif k=="matrix":
        obj(b, ("columns","rows","row_axis","column_axis"))
        string(b["row_axis"]); string(b["column_axis"])
        cols=array(b["columns"],8)
        for c in cols: string(c)
        unique(cols)
        for row in array(b["rows"],24):
            obj(row, ("label","cells")); string(row["label"])
            require(isinstance(row["cells"],list) and len(row["cells"])==len(cols),"matrix row width mismatch")
            for c in row["cells"]:
                obj(c, ("label",), ("status",))
                string(c["label"]); require(c.get("status","neutral") in CELL,"invalid cell status")
        unique([r["label"] for r in b["rows"]])
    elif k=="composition":
        obj(b, ("inputs","result"))
        for g in array(b["inputs"],6):
            obj(g, ("id","label","members"), ("kind",))
            string(g["id"]); string(g["label"]); tone(g.get("kind","neutral"))
            for member in array(g["members"],16): string(member)
            unique(g["members"])
        unique([g["id"] for g in b["inputs"]])
        result=b["result"]; obj(result, ("label","members")); string(result["label"])
        expected={(g["id"],mem) for g in b["inputs"] for mem in g["members"]}
        actual=[]
        for mem in array(result["members"],40):
            obj(mem, ("from","label")); string(mem["from"]); string(mem["label"])
            actual.append((mem["from"],mem["label"]))
        unique(actual); require(set(actual)==expected,"result must preserve every input member exactly once")
        unique([mem["label"] for mem in result["members"]])
    elif k=="parallel-hierarchy":
        obj(b, ("left_label","right_label","pairs","vertical_relation","horizontal_relation"), ("closure",))
        string(b["left_label"]); string(b["right_label"])
        require(b["vertical_relation"]=="superclass","parallel hierarchy vertical relation must be superclass")
        require(b["horizontal_relation"] in RELATIONS,"unknown horizontal relation")
        for p in array(b["pairs"],12):
            obj(p, ("left","right")); card(p["left"]); card(p["right"])
        if "closure" in b:
            for c in array(b["closure"],12): string(c)
    elif k in ("relation-graph","type-lattice"):
        obj(b, ("nodes","relations"))
        nodes=array(b["nodes"],30); lookup={}
        for n in nodes:
            obj(n, ("id","label","rank"), ("kind","detail"))
            ident=string(n["id"]); require(ident not in lookup,"duplicate node ID")
            require(type(n["rank"]) is int and 0<=n["rank"]<=8,"rank must be integer 0..8")
            card({k:v for k,v in n.items() if k in ("label","kind","detail")})
            lookup[ident]=n
        ranks=sorted({n["rank"] for n in nodes})
        require(ranks==list(range(len(ranks))),"ranks must be contiguous")
        edges=[]
        for e in array(b["relations"],40):
            obj(e, ("from","to","kind"))
            require(e["from"] in lookup and e["to"] in lookup,"unknown edge endpoint")
            require(e["kind"] in RELATIONS,"unknown relation kind")
            require(e["from"]!=e["to"],"relationship graph edges require distinct endpoints")
            if k=="type-lattice":
                require(e["kind"]=="subtype" and lookup[e["from"]]["rank"]>lookup[e["to"]]["rank"],"lattice edges must point upward by one rank and denote subtyping")
            edges.append((e["from"],e["to"],e["kind"]))
        unique(edges)
        if k=="type-lattice":
            require(set(lookup)=={e for a,b,_ in edges for e in (a,b)},"isolated lattice node")
    elif k=="sequence":
        obj(b, ("participants","messages"), ("activations","fragments"))
        ids=[]
        for n in array(b["participants"],6):
            obj(n, ("id","label"), ("kind","detail"))
            ids.append(string(n["id"]))
            card({k:v for k,v in n.items() if k!="id"})
        unique(ids)
        for e in array(b["messages"],24):
            obj(e, ("from","to","label","kind"), ("detail",))
            require(e["from"] in ids and e["to"] in ids,"unknown sequence participant")
            require(e["from"]!=e["to"],"self messages require a separate participant in v1")
            require(e["kind"] in ("call","return","signal","exception"),"unknown message kind")
            string(e["label"])
            if "detail" in e:string(e["detail"])
        for a in array(b["activations"],24) if "activations" in b else []:
            obj(a,("participant","start","end"))
            require(a["participant"] in ids,"unknown activation participant")
            require(type(a["start"]) is int and type(a["end"]) is int and 0<=a["start"]<=a["end"]<len(b["messages"]),"activation range invalid")
        for f in array(b["fragments"],16) if "fragments" in b else []:
            obj(f,("kind","start","end","label"),("branches",))
            require(f["kind"] in ("alt","opt","loop","exception"),"invalid sequence fragment")
            require(type(f["start"]) is int and type(f["end"]) is int and 0<=f["start"]<=f["end"]<len(b["messages"]),"fragment range invalid")
            string(f["label"])
            if "branches" in f:
                require(f["kind"]=="alt","branches require alt fragment")
                branches=array(f["branches"],8);require(len(branches)>=2,"alternative requires at least two branches")
                start=f["start"]
                for branch in branches:
                    obj(branch,("label","start","end"));string(branch["label"])
                    require(type(branch["start"]) is int and type(branch["end"]) is int and branch["start"]==start and branch["start"]<=branch["end"]<=f["end"],"alternative branches must partition the message range")
                    start=branch["end"]+1
                require(start==f["end"]+1,"alternative branches do not cover range")
        alternatives=[f for f in b.get("fragments",[]) if "branches" in f]
        for i,f in enumerate(alternatives):
            for other in alternatives[i+1:]:
                require(f["end"]<other["start"] or other["end"]<f["start"],"overlapping alternatives are not supported")
    elif k=="state-machine":
        obj(b, ("states","initial","transitions"))
        ids=[]; terminal=set()
        for n in array(b["states"],12):
            obj(n, ("id","label"), ("kind","detail","terminal"))
            ids.append(string(n["id"]))
            card({k:v for k,v in n.items() if k not in ("id","terminal")})
            if "terminal" in n:
                require(type(n["terminal"]) is bool,"terminal must be boolean")
                if n["terminal"]:terminal.add(n["id"])
        unique(ids); require(b["initial"] in ids,"unknown initial state")
        edges=[]
        for e in array(b["transitions"],30):
            obj(e, ("from","to","label"), ("guard","effect"))
            require(e["from"] in ids and e["to"] in ids,"unknown transition endpoint")
            require(e["from"] not in terminal,"terminal state cannot have outgoing transitions")
            for key in ("label","guard","effect"):
                if key in e:string(e[key])
            edges.append((e["from"],e["to"],e["label"],e.get("guard","")))
        unique(edges)
        reached={b["initial"]}
        while True:
            expanded=reached|{dst for src,dst,_,_ in edges if src in reached}
            if expanded==reached:break
            reached=expanded
        require(reached==set(ids),"unreachable state")
    elif k=="structural-lanes":
        obj(b, ("lanes",))
        for lane in array(b["lanes"],6):
            obj(lane, ("label","kind","cells"))
            string(lane["label"])
            require(lane["kind"] in ("positional","keyed","replay"),"unknown structural lane kind")
            for c in array(lane["cells"],16):card(c)
        unique([lane["label"] for lane in b["lanes"]])
    if "source_links" in m or "navigation" in m:
        def element_ids(value):
            if isinstance(value,dict):
                return ({value["id"]} if "id" in value and isinstance(value["id"],str) else set()) | set().union(*(element_ids(v) for v in value.values()))
            if isinstance(value,list):return set().union(*(element_ids(v) for v in value))
            return set()
        identifiers=element_ids(b);seen=[]
        for ref in array(m["source_links"],80) if "source_links" in m else []:
            obj(ref,("element","path","line","text"))
            require(ref["element"] in identifiers,"source link references unknown element")
            require(ref["path"] in m["sources"],"source link must name declared provenance")
            path=REPO/ref["path"]
            require(path.is_file() and path.name.endswith(".telos"),"source link requires a Telos source file")
            rows=path.read_text(encoding="utf-8").splitlines()
            require(type(ref["line"]) is int and 1<=ref["line"]<=len(rows),"source link line out of range")
            require(rows[ref["line"]-1].strip()==string(ref["text"]),"stale source link text")
            seen.append((ref["element"],ref["path"],ref["line"]))
        unique(seen)
        if "navigation" in m:
            atlas=json.loads((REPO/"apps/telos-homepage/content/atlas/core.json").read_text())
            atlas_ids={n["id"] for n in atlas["nodes"]}
            for nav in array(m["navigation"],100):
                require(nav.get("element") in identifiers,"navigation references unknown element")
                if nav.get("kind")=="atlas":
                    obj(nav,("element","kind","target"))
                    require(nav["target"] in atlas_ids,"unknown Atlas target")
                elif nav.get("kind")=="api":
                    obj(nav,("element","kind","bundle","package_id","symbol_id","identity_key"),("member_id","anchor"))
                    require(nav["bundle"] in m["sources"],"API navigation bundle must be declared provenance")
                    raw=json.loads((REPO/nav["bundle"]).read_text())
                    require(raw.get("schema")==2,"API navigation requires schema 2")
                    packages=raw.get("packages",[raw])
                    pkg=next((p for p in packages if p["package"]["name"]+"@"+p["package"]["version"]==nav["package_id"]),None)
                    require(pkg is not None,"unknown API package")
                    symbol=next((s for s in pkg["symbols"] if s["id"]==nav["symbol_id"] and s["identityKey"]==nav["identity_key"]),None)
                    require(symbol is not None,"unknown exact API symbol")
                    if "member_id" in nav:
                        require(any(x["id"]==nav["member_id"] and x["anchor"]==nav.get("anchor") for x in symbol["members"]),"unknown API member")
                    else:require("anchor" not in nav,"API anchor requires a member ID")
                else:require(False,"unknown navigation kind")
    return m

def lines(s, width, size=15):
    return textwrap.wrap(s, width=max(5,int(width/(size*.63))), break_long_words=True, break_on_hyphens=False) or [""]

class SVG:
    def __init__(self, m, w):
        self.m=m; self.w=w; self.parts=[]
    def rect(self,x,y,w,h,fill="#FFFFFF",stroke="#A8B1BE",radius=8):
        self.parts.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{radius}" fill="{fill}" stroke="{stroke}"/>')
    def text(self,x,y,s,size=15,weight=400,anchor="start",color="#182432"):
        self.parts.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" text-anchor="{anchor}" fill="{color}">{escape(str(s))}</text>')
    def multiline(self,x,y,s,w,size=15,weight=400,anchor="start",color="#182432"):
        for i,l in enumerate(lines(s,w,size)):
            self.text(x,y+i*(size+5),l,size,weight,anchor,color)
        return len(lines(s,w,size))*(size+5)
    def path(self,pts,color="#657383",dash="",arrow=False):
        d="M"+" L".join(f"{x} {y}" for x,y in pts)
        marker=f' marker-end="url(#arrow-{color[1:]})"' if arrow else ""
        pattern=f' stroke-dasharray="{dash}"' if dash else ""
        self.parts.append(f'<path d="{d}" fill="none" stroke="{color}" stroke-width="1.6"{pattern}{marker}/>')
    def node_height(self,n,w):
        return 20+(15 if n.get("kind","neutral")!="neutral" else 0)+20*len(lines(n["label"],w-24))+ (17*len(lines(n["detail"],w-24,12))+5 if "detail" in n else 0)
    def node(self,x,y,w,h,n):
        fill,stroke=PALETTE[n.get("kind","neutral")]
        self.rect(x,y,w,h,fill,stroke)
        offset=0
        if n.get("kind","neutral")!="neutral":
            self.text(x+12,y+15,n["kind"],10,600,color=stroke); offset=15
        used=self.multiline(x+12,y+22+offset,n["label"],w-24,15,600)
        if "detail" in n: self.multiline(x+12,y+24+offset+used,n["detail"],w-24,12,color="#465566")
    def header(self):
        y=28+self.multiline(24,34,self.m["title"],self.w-48,22,600)
        self.text(24,y+8,self.m["scope"].replace("-"," ").upper(),11,600,color="#586574")
        return y+32
    def finish(self,y):
        y+=24
        h=y+self.multiline(24,y,self.m["description"],self.w-48,13,color="#465566")+18
        colors=set(c for _,c,_ in RELATIONS.values())|{"#657383","#A33B3B"}
        defs="".join(f'<marker id="arrow-{c[1:]}" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0 0 L8 4 L0 8 Z" fill="{c}"/></marker>' for c in sorted(colors))
        ident=self.m["id"]
        return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {self.w} {h}" width="{self.w}" height="{h}" role="img" aria-labelledby="{ident}-title {ident}-desc" font-family="system-ui, -apple-system, sans-serif">\n'
                f'<title id="{ident}-title">{escape(self.m["title"])}</title><desc id="{ident}-desc">{escape(self.m["description"])}</desc>\n'
                f'<defs>{defs}</defs><rect width="100%" height="100%" fill="#FFFFFF"/>\n'+"\n".join(self.parts)+"\n</svg>\n")

def group_height(svg,g,w):
    return 31+21*len(lines(g["label"],w-24,16))+(17*len(lines(g["detail"],w-24,12))+4 if "detail" in g else 0)+sum(svg.node_height(n,w-24)+8 for n in g["members"])

def group(svg,x,y,w,g):
    h=group_height(svg,g,w)
    fill,stroke=PALETTE[g.get("kind","neutral")]
    svg.rect(x,y,w,h,fill,stroke)
    svg.multiline(x+12,y+23,g["label"],w-24,16,600)
    yy=y+22+21*len(lines(g["label"],w-24,16))
    if "detail" in g: yy+=svg.multiline(x+12,yy,g["detail"],w-24,12)+4
    for n in g["members"]:
        nh=svg.node_height(n,w-24); svg.node(x+12,yy,w-24,nh,n); yy+=nh+8
    return h

def render(m):
    validate(m); b=m["body"]; k=m["kind"]
    if k in semantic_views.KINDS:return semantic_views.render_body(m,sys.modules[__name__])
    if k in ("organization-map","anatomy"):
        cols=2 if k=="organization-map" and len(b["groups"])>1 else 1
        w=900 if cols==2 else 650
        s=SVG(m,w); y=s.header(); gw=(w-48-16*(cols-1))//cols
        for i in range(0,len(b["groups"]),cols):
            row=b["groups"][i:i+cols]
            heights=[group(s,24+j*(gw+16),y,gw,g) for j,g in enumerate(row)]
            y+=max(heights)+16
    elif k=="hierarchy":
        # Compact outline tree: root above; each immediate subtree in its own column.
        root=b["root"]; children=root.get("children",[]); cols=max(1,len(children))
        cw=390; w=max(650,48+cols*cw+(cols-1)*16); s=SVG(m,w); y=s.header()
        rh=s.node_height(root,260); s.node((w-260)//2,y,260,rh,root)
        start=y+rh+44; maxy=start
        def branch(n,x,yy,depth):
            nx=x+depth*24; nw=cw-depth*24
            h=s.node_height(n,nw); s.node(nx,yy,nw,h,n)
            nexty=yy+h+10
            for c in n.get("children",[]):
                s.path([(nx+12,yy+h),(nx+12,nexty+18),(nx+24,nexty+18)])
                nexty=branch(c,x,nexty,depth+1)
            return nexty
        if children:
            centers=[24+j*(cw+16)+cw//2 for j in range(cols)]
            s.path([(w//2,y+rh),(w//2,y+rh+20),(centers[0],y+rh+20)])
            if cols>1: s.path([(centers[0],y+rh+20),(centers[-1],y+rh+20)])
            for j,c in enumerate(children):
                s.path([(centers[j],y+rh+20),(centers[j],start)])
                maxy=max(maxy,branch(c,24+j*(cw+16),start,0))
        s.text(24,maxy+18,b["edge_label"],12,color="#465566"); y=maxy+24
    elif k=="pipeline":
        w=710;s=SVG(m,w); y=s.header()
        for i,st in enumerate(b["stages"]):
            nh=s.node_height(st,520); x=95
            fill,stroke=PALETTE[st.get("kind","callable")]
            ih=20*len(lines(st["input"],380)); oh=20*len(lines(st["output"],380))
            h=nh+ih+oh+32
            s.rect(x,y,520,h,fill,stroke)
            s.multiline(x+14,y+24,st["label"],490,15,600)
            if "detail" in st: s.multiline(x+14,y+24+20*len(lines(st["label"],490)),st["detail"],490,12)
            s.text(x+14,y+nh+16,"Input",13,600); s.multiline(x+120,y+nh+16,st["input"],380)
            s.text(x+14,y+nh+ih+25,"Output",13,600); s.multiline(x+120,y+nh+ih+25,st["output"],380)
            y+=h
            if i<len(b["connections"]):
                kind=b["connections"][i]["kind"]; col="#A33B3B" if kind=="mismatch" else "#16715B"
                s.path([(w//2,y),(w//2,y+46)],col,"5 3" if kind=="mismatch" else "",True)
                s.text(w//2+14,y+26,{"equal":"==  equal port labels","mismatch":"!=  incompatible labels","illustrative":"connection"}[kind],13,600,color=col)
                y+=46
    elif k=="matrix":
        cw=180; rw=200; w=48+rw+cw*len(b["columns"]); s=SVG(m,w); y=s.header()
        s.text(24,y,b["row_axis"]+" / "+b["column_axis"],13,600); y+=22
        head=max(46,max(20*len(lines(c,cw-20))+18 for c in b["columns"]))
        for i,c in enumerate(b["columns"]):
            x=24+rw+i*cw;s.rect(x,y,cw-4,head,"#EEF0F3");s.multiline(x+10,y+23,c,cw-24,15,600)
        y+=head+4
        for r in b["rows"]:
            h=max([20*len(lines(r["label"],rw-20))+18]+[20*len(lines(c["label"],cw-20))+18+(15 if c.get("status","neutral")!="neutral" else 0) for c in r["cells"]])
            s.rect(24,y,rw-4,h,"#EEF0F3");s.multiline(34,y+23,r["label"],rw-20,15,600)
            for i,c in enumerate(r["cells"]):
                x=24+rw+i*cw;fill,stroke=CELL[c.get("status","neutral")]
                s.rect(x,y,cw-4,h,fill,stroke)
                status=c.get("status","neutral"); offset=0
                if status!="neutral": s.text(x+10,y+14,status,10,600,color=stroke);offset=15
                s.multiline(x+10,y+23+offset,c["label"],cw-24)
            y+=h+4
    elif k=="composition":
        cw=250; w=max(650,48+len(b["inputs"])*(cw+12)); s=SVG(m,w); y=s.header()
        centers=[]; heights=[]; lookup={}
        for i,g in enumerate(b["inputs"]):
            x=24+i*(cw+12); centers.append(x+cw//2)
            lookup[g["id"]]=g
            heights.append(group(s,x,y,cw,{"label":g["label"],"kind":g.get("kind","neutral"),"members":[{"label":a,"kind":g.get("kind","neutral")} for a in g["members"]]}))
        yy=y+max(heights)+40
        for x,h in zip(centers,heights): s.path([(x,y+h),(x,yy-15),(w//2,yy-15),(w//2,yy)],arrow=True)
        result=b["result"]; members=[{"label":r["label"],"detail":"from "+lookup[r["from"]]["label"],"kind":lookup[r["from"]].get("kind","neutral")} for r in result["members"]]
        y=yy+group(s,24,yy,w-48,{"label":result["label"],"members":members})
    elif k=="parallel-hierarchy":
        w=780;s=SVG(m,w);y=s.header();cw=280;lx=36;rx=w-36-cw
        s.text(lx,y,b["left_label"],15,600);s.text(rx,y,b["right_label"],15,600); y+=20
        label,col,dash=RELATIONS[b["horizontal_relation"]]
        for i,p in enumerate(b["pairs"]):
            h=max(s.node_height(p["left"],cw),s.node_height(p["right"],cw))
            s.node(lx,y,cw,h,p["left"]);s.node(rx,y,cw,h,p["right"])
            mid=y+h//2
            s.path([(lx+cw,mid),(rx,mid)],col,dash,True)
            s.text(w//2,mid-8,label,12,600,"middle",col)
            y+=h
            if i<len(b["pairs"])-1:
                for x in (lx+cw//2,rx+cw//2):
                    s.path([(x,y+34),(x,y)],"#315B99",arrow=True)
                y+=34
        if "closure" in b:
            y+=32;s.text(36,y,"Superclass closure (child to parent)",14,600);y+=18
            for c in b["closure"]:
                h=s.node_height({"label":c},260);s.node((w-260)//2,y,260,h,{"label":c})
                y+=h
                if c!=b["closure"][-1]:s.path([(w//2,y),(w//2,y+25)],"#315B99",arrow=True);y+=25
    elif k=="sequence":
        ps=b["participants"]; gap=215; w=max(650,48+len(ps)*gap); s=SVG(m,w); y=s.header()
        for f in b.get("fragments",[]):
            y+=s.multiline(24,y+15,f["kind"]+" · "+f["label"]+" · messages "+str(f["start"]+1)+"–"+str(f["end"]+1),w-48,12,600)+8
            for branch in f.get("branches",[]):
                y+=s.multiline(36,y+12,branch["label"]+" · messages "+str(branch["start"]+1)+"–"+str(branch["end"]+1),w-72,12,color="#465566")+6
        step=(w-48)//len(ps); centers={p["id"]:24+i*step+step//2 for i,p in enumerate(ps)}
        h=max(s.node_height(p,step-24) for p in ps)
        for p in ps:s.node(centers[p["id"]]-(step-24)//2,y,step-24,h,p)
        top=y+h; y=top+16
        heights=[max(64,18*len(lines(e["label"],max(120,abs(centers[e["from"]]-centers[e["to"]])-24),13))+ (17*len(lines(e.get("detail",""),w-90,12)) if e.get("detail") else 0)+32) for e in b["messages"]]
        end=y+sum(heights)
        for x in centers.values():s.path([(x,top),(x,end)],"#657383","3 5")
        for a in b.get("activations",[]):
            start=y+sum(heights[:a["start"]])+24;finish=y+sum(heights[:a["end"]+1])-16
            s.rect(centers[a["participant"]]-5,start,10,max(10,finish-start),"#E9EFFA","#315B99",2)
        for i,(e,h) in enumerate(zip(b["messages"],heights)):
            a=centers[e["from"]]; z=centers[e["to"]]; col="#16715B" if e["kind"]=="return" else "#A33B3B" if e["kind"]=="exception" else "#98621C" if e["kind"]=="signal" else "#586574"
            label_width=max(120,abs(a-z)-24)
            s.text(24,y+14,str(i+1).zfill(2),11,600,color="#657383")
            n=s.multiline((a+z)//2,y+15,e["label"],label_width,13,600,"middle",col)
            yy=y+n+9;s.path([(a,yy),(z,yy)],col,"5 4" if e["kind"]!="call" else "",True)
            if "detail" in e:s.multiline(48,yy+16,e["detail"],w-90,12,color="#465566")
            y+=h
    elif k=="state-machine":
        # Reachability ranks preserve the directed topology, including cycles.
        from collections import deque
        lookup={n["id"]:n for n in b["states"]}
        ranks={b["initial"]:0};pending=deque([b["initial"]])
        while pending:
            src=pending.popleft()
            for t in b["transitions"]:
                if t["from"]==src and t["to"] not in ranks:
                    ranks[t["to"]]=ranks[src]+1;pending.append(t["to"])
        levels=[[n for n in b["states"] if ranks[n["id"]]==r] for r in range(max(ranks.values())+1)]
        cw=220;gap=92;w=max(660,116+max(len(row) for row in levels)*(cw+gap)-gap)
        s=SVG(m,w);y=s.header()+48;pos={}
        display={n["id"]:{**n,"detail":("Terminal" if n.get("terminal") else "Initial state" if n["id"]==b["initial"] else "State")+(" · "+n["detail"] if n.get("detail") else "")} for n in b["states"]}
        for row in levels:
            h=max(s.node_height(display[n["id"]],cw) for n in row)
            start=(w-(len(row)*cw+(len(row)-1)*gap))/2
            for i,n in enumerate(row):pos[n["id"]]=(start+i*(cw+gap),y,cw,h)
            y+=h+100
        edges=[(t["from"],t["to"],t["label"]) for t in b["transitions"]]
        routes=route_cards(pos,edges,w,y-35)
        # Initial marker is a distinct visual primitive, not a model transition.
        x,yy,ww,hh=pos[b["initial"]];cx=x+ww/2
        s.parts.append(f'<circle cx="{cx}" cy="{yy-29}" r="5" fill="#586574"/>')
        s.path([(cx,yy-23),(cx,yy)],"#586574",arrow=True)
        for t,(points,anchor) in zip(b["transitions"],routes):
            s.path(points,"#586574",arrow=True)
            if anchor:
                x,yy=anchor;lw=max(28,len(t["label"])*7+16)
                s.rect(x-lw/2,yy-10,lw,20,"#FFFFFF","#A8B1BE",5);s.text(x,yy+4,t["label"],11,600,"middle")
        for n in b["states"]:
            x,yy,ww,hh=pos[n["id"]]
            if n.get("terminal"):s.rect(x-4,yy-4,ww+8,hh+8,"#FFFFFF","#657383",11)
            s.node(x,yy,ww,hh,display[n["id"]])
        y-=55
        s.text(24,y,"Transition inventory",15,600);y+=20
        for i,t in enumerate(b["transitions"],1):
            heading=f'{i}. {lookup[t["from"]]["label"]} → {lookup[t["to"]]["label"]} · {t["label"]}'
            y+=s.multiline(24,y+15,heading,w-48,13,600)+6
            for key in ("guard","effect"):
                if key in t:y+=s.multiline(40,y+12,key.capitalize()+": "+t[key],w-64,12,color="#465566")+4
            y+=8
    elif k=="structural-lanes":
        w=850;s=SVG(m,w);y=s.header()
        for lane in b["lanes"]:
            s.multiline(24,y+15,lane["label"]+" · "+lane["kind"],w-48,14,600);y+=33
            cols=min(4,len(lane["cells"])); cw=(w-48-(cols-1)*10)//cols
            for start in range(0,len(lane["cells"]),cols):
                cells=lane["cells"][start:start+cols]
                h=max(s.node_height(c,cw) for c in cells)
                for i,c in enumerate(cells):s.node(24+i*(cw+10),y,cw,h,c)
                y+=h+10
            y+=14
    else:
        ranks={}
        for n in b["nodes"]: ranks.setdefault(n["rank"],[]).append(n)
        nw=240; gap=44; w=max(650,48+max(len(v) for v in ranks.values())*(nw+gap)-gap)
        s=SVG(m,w);y=s.header();pos={}
        for rank in sorted(ranks):
            ns=ranks[rank]; rowh=max(s.node_height(n,nw) for n in ns)
            start=(w-(len(ns)*nw+(len(ns)-1)*gap))//2
            for i,n in enumerate(ns):pos[n["id"]]=(start+i*(nw+gap),y,nw,rowh,n)
            y+=rowh+90
        edges=[(e["from"],e["to"],RELATIONS[e["kind"]][0]) for e in b["relations"]]
        routes=route_cards({id:p[:4] for id,p in pos.items()},edges,w,y-30)
        for e,(points,anchor) in zip(b["relations"],routes):
            label,col,dash=RELATIONS[e["kind"]]
            s.path(points,col,dash,e["kind"]!="equality")
            if anchor:
                x,yy=anchor;lw=max(28,len(label)*7+16)
                s.rect(x-lw/2,yy-10,lw,20,"#FFFFFF",col,5);s.text(x,yy+4,label,11,600,"middle",col)
        for x,yy,ww,hh,n in pos.values():s.node(x,yy,ww,hh,n)
        y-=60
        # Every relationship remains available even if a crowded track has no safe label.
        for e in b["relations"]:
            y+=s.multiline(24,y+15,pos[e["from"]][4]["label"]+"  "+RELATIONS[e["kind"]][0]+"  →  "+pos[e["to"]][4]["label"],w-48,12,color="#465566")
    return s.finish(y)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("paths",nargs="*",type=Path,help="diagram JSON files; default: all in apps/telos-homepage/content/book")
    p.add_argument("--check",action="store_true",help="check validity and byte-for-byte SVG freshness without writing")
    args=p.parse_args()
    paths=sorted(args.paths or DEV.rglob("*.diagram.json"))
    require(bool(paths),"no models found")
    ids=set()
    for path in paths:
        try:
            model=json.loads(path.read_text(encoding="utf-8"))
            validate(model)
            require(model["id"] not in ids,"duplicate diagram ID")
            ids.add(model["id"])
            output=path.with_suffix(".svg")
            svg=render(model)
            if args.check:
                require(output.is_file() and output.read_text(encoding="utf-8")==svg,"missing or stale SVG")
            else:
                output.write_text(svg,encoding="utf-8")
            print(("checked " if args.check else "rendered ")+str(path))
        except (Invalid,ValueError,TypeError,KeyError,OSError) as exc:
            print(f"{path}: {exc}",file=sys.stderr);return 1
    return 0

if __name__=="__main__":
    sys.exit(main())
