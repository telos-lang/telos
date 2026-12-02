"""Project already-produced ApiDocBundle v2 data; no source-level API inference.

The complete canonical bundle validator remains in apps/telos-docs. This adapter
checks the fields it consumes and keeps the exact semantic IDs and signature spans.
"""
import json
from pathlib import Path

def project_api(path):
    if path is None:
        return []
    raw=json.loads(Path(path).read_text(encoding="utf-8"))
    if raw.get("schema") != 2:
        raise ValueError("Expected ApiDocBundle or documentation collection schema 2")
    bundles=raw.get("packages",[raw])
    if not isinstance(bundles,list) or not bundles:
        raise ValueError("Expected a nonempty bundle collection")
    packages=[]
    package_ids=set()
    def need(obj,k,t):
        v=obj[k]
        if not isinstance(v,t):raise ValueError("Invalid API "+k)
        return v
    def spans(obj):
        result=[]
        for span in need(obj,"signature",list):
            record={"kind":need(span,"kind",str),"text":need(span,"text",str)}
            for k in ("target","targetEntityKey","ref","anchor"):
                if k in span:record[k]=need(span,k,str)
            result.append(record)
        return result
    def docs(obj):
        return {k:need(obj,k,str) for k in ("summary","body") if k in obj}
    for bundle in bundles:
        if bundle.get("schema")!=2:raise ValueError("Expected package schema 2")
        pkg=need(bundle,"package",dict)
        name=need(pkg,"name",str);version=need(pkg,"version",str)
        pid=name+"@"+version
        if pid in package_ids:raise ValueError("Duplicate package "+pid)
        package_ids.add(pid);ids=set(); symbols=[]
        for symbol in need(bundle,"symbols",list):
            sid=need(symbol,"id",str)
            if sid in ids:raise ValueError("Duplicate API symbol "+sid)
            ids.add(sid); members=[];anchors=set()
            for member in need(symbol,"members",list):
                mid=need(member,"id",str);anchor=need(member,"anchor",str)
                if mid in ids or anchor in anchors:raise ValueError("Duplicate API member "+mid)
                ids.add(mid);anchors.add(anchor)
                members.append({"id":mid,"anchor":anchor,"name":need(member,"name",str),"kind":need(member,"kind",str),"group":need(member,"group",str),"signature":spans(member),**docs(member)})
            module=need(symbol,"module",list)
            if not all(isinstance(x,str) for x in module):raise ValueError("Invalid module path")
            symbols.append({"id":sid,"identityKey":need(symbol,"identityKey",str),"name":need(symbol,"name",str),"kind":need(symbol,"kind",str),"module":module,"signature":spans(symbol),"members":members,**docs(symbol)})
        packages.append({"id":pid,"name":name,"version":version,"summary":pkg.get("summary",""),"symbols":symbols})
    return packages
