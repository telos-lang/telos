#!/usr/bin/env python3
"""Opt-in projection of compiler-published ApiDocBundle v2 declaration metadata.

This does not scan source, infer semantic relationships, or publish fixture data.
Select exact API symbol identity keys and write models to an explicit directory.
"""
import argparse
import hashlib
import json
import re
from pathlib import Path
from collections import defaultdict
import render

def one_line(value):
    return " ".join(value.split())

def signature(item):
    text=one_line("".join(s["text"] for s in item["signature"] if s["kind"] not in ("groupStart","groupEnd")))
    render.string(text)
    return text

def project(path,keys):
    path=path.resolve()
    render.require(render.REPO in path.parents and path.is_file(),"bundle must be a repository file")
    source=path.relative_to(render.REPO).as_posix()
    raw=json.loads(path.read_text(encoding="utf-8"))
    render.require(raw.get("schema")==2,"expected schema-v2 compiler API bundle")
    matches={}
    for package in raw.get("packages",[raw]):
        render.require(package.get("schema")==2,"expected schema-v2 package")
        pid=package["package"]["name"]+"@"+package["package"]["version"]
        for symbol in package["symbols"]:
            key=symbol["identityKey"]
            render.require(key not in matches,"duplicate identity key across API packages")
            matches[key]=(pid,symbol)
    models=[]
    for key in keys:
        render.require(key in matches,"unknown compiler identity: "+key)
        pid,symbol=matches[key];grouped=defaultdict(list)
        tone=symbol["kind"] if symbol["kind"] in render.PALETTE else "shape"
        def navigation(element,member=None):
            result=dict(element=element,kind="api",bundle=source,package_id=pid,symbol_id=symbol["id"],identity_key=key)
            if member:result.update(member_id=member["id"],anchor=member["anchor"])
            return result
        refs=[navigation("declaration")]
        for i,member in enumerate(symbol["members"]):
            element="member-"+str(i+1)
            grouped[member["group"]].append({"id":element,"label":signature(member),"kind":"method" if member["kind"] in ("method","constructor","function") else "neutral"})
            refs.append(navigation(element,member))
        if not grouped:
            grouped["Signature"]=[{"id":"signature","label":signature(symbol),"kind":tone}]
            refs.append(navigation("signature"))
        sections=[]
        for label,members in grouped.items():
            for start in range(0,len(members),16):
                sections.append({"label":one_line(label)+(f" · {start//16+1}" if len(members)>16 else ""),"members":members[start:start+16]})
        # A large declaration is split into bounded cards without losing its members.
        for part,start in enumerate(range(0,len(sections),8),1):
            chunk=sections[start:start+8]
            used={"declaration"}|{m["id"] for section in chunk for m in section["members"]}
            identity=hashlib.sha256((pid+"\0"+key+"\0"+str(part)).encode()).hexdigest()[:16]
            slug=re.sub(r"[^a-z0-9]+","-",symbol["name"].lower()).strip("-") or "declaration"
            model={"version":1,"id":"api-"+slug+"-"+identity,"kind":"declaration-map","scope":"source-backed",
                "title":symbol["name"]+" · published API"+(f" ({part})" if len(sections)>8 else ""),
                "description":"Projected from the explicitly supplied schema-v2 API bundle. Published signatures and identities are retained; no compiler conformance or runtime result is inferred.",
                "sources":[source],"navigation":[r for r in refs if r["element"] in used],
                "body":{"declarations":[{"id":"declaration","label":signature(symbol),"kind":tone,"sections":chunk}]}}
            render.validate(model);models.append(model)
    return models

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bundle",type=Path,required=True)
    p.add_argument("--symbol",action="append",required=True,help="exact compiler identityKey; repeat for multiple symbols")
    p.add_argument("--output",type=Path,required=True)
    args=p.parse_args()
    models=project(args.bundle,args.symbol)
    args.output.mkdir(parents=True,exist_ok=True)
    for model in models:
        path=args.output/(model["id"]+".diagram.json")
        path.write_text(json.dumps(model,indent=2,ensure_ascii=False)+"\n",encoding="utf-8")
        path.with_suffix(".svg").write_text(render.render(model),encoding="utf-8")
        print(path)

if __name__=="__main__":
    main()
