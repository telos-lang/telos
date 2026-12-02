"""Source navigation indexes declarations as written, not resolved semantic entities."""
import json
import re
from pathlib import Path

MODS=r"(?:(?:export|native|intrinsic|primitive|abstract|base|final|const|internal|private|public|module|static|override|mut|async)\s+)*"
DECL=re.compile(r"^"+MODS+r"(class|data|trait|protocol|type|object|fn|measure|let|var)\s+([A-Za-z_]\w*)")
CONST=re.compile(r"^"+MODS+r"const\s+([A-Za-z_]\w*)\s*=")
IMPL=re.compile(r"^"+MODS+r"(impl|extend|extension)\b")
MEMBER=re.compile(r"^"+MODS+r"(?:(type|let|var|fn)\s+)?((?:Self\.)?[A-Za-z_]\w*|\[[^\]]+\]|[+\-*/%<>=!~&|^]+)(?=\s*(?:\(|<|->|:|=|,|via\b|$))")
DIRECTIVE=re.compile(r"^(from|import|expose|export)\b")
MASK=re.compile(r'//[^\n]*|/\*[\s\S]*?\*/|"""[\s\S]*?"""|"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\'')
def mask(source):
    return MASK.sub(lambda m: "".join("\n" if c=="\n" else " " for c in m.group()),source)

def outline(source):
    raw=source.splitlines()
    clean=mask(source).splitlines()
    entries=[]; owner=None; pending=None; curly=paren=square=0
    def item(kind,name,i,parent=None):
        e={"id":f"L{i+1}","kind":kind,"name":name,"line":i+1,"signature":raw[i].strip(),"parent":parent}
        entries.append(e)
        return e
    for i,line in enumerate(clean):
        t=line.strip()
        if not t:continue
        if (curly,paren,square)==(0,0,0):
            d=DECL.match(t); const=CONST.match(t); impl=IMPL.match(t); directive=DIRECTIVE.match(t)
            if d:
                e=item(d[1],d[2],i);pending=e if d[1] in ("class","data","trait","protocol","object","measure") else None
                if d[1]=="data":
                    cases=re.search(r"\{\s*([A-Z]\w*(?:\s*,\s*[A-Z]\w*)*)\s*,?\s*\}\s*$",t)
                    if cases:
                        for case in re.findall(r"[A-Z]\w*",cases[1]):
                            v=item("variant",case,i,e["id"]);v["id"]+= "-"+case
            elif const:
                item("const",const[1],i);pending=None
            elif impl:
                header=t.split("{",1)[0].strip()
                kind="conformance" if re.search(r"\bfor\b",header) else "extension"
                pending=item(kind,header,i)
            elif directive:
                item("import" if directive[1] in ("import","from") else directive[1],raw[i].strip(),i);pending=None
            elif not t.startswith(("{","where","is",")",">",",")):
                pending=None
        elif curly==0 and paren==1 and square==0 and pending:
            field=re.match(r"^(?:_\s+)?([A-Za-z_]\w*)\s*:",t)
            if field:item("component",field[1],i,pending["id"])
        elif curly==1 and paren==square==0 and owner:
            init=re.match(r"^"+MODS+r"init\s+(Self(?:\.[A-Za-z_]\w*)?)\s*(?=\(|<)",t)
            if init:item("initializer",init[1],i,owner["id"])
            m=MEMBER.match(t)
            if not init and m and m[2] not in ("where","return","if","else","match","while","for","throw","in","case","break","continue"):
                name=m[2]; tag=m[1]
                if tag=="type":kind="associated-type"
                elif tag in ("let","var"):kind="field"
                elif name.startswith("Self."):kind="field" if re.match(r"^\s*:",t[m.end():]) or (re.match(r"^\s*(?:mut|let|var)\s+",t) and not re.match(r"^\s*(?:\(|<|->|=\s*\()",t[m.end():])) else "associated"
                elif name.startswith("["):kind="subscript"
                elif owner["kind"]=="data" and name[0].isupper() and re.match(r"^\s*(?:\(|<|,|$)",t[m.end():]):kind="variant"
                elif re.match(r"^\s*:",t[m.end():]):kind="field"
                elif name=="=":kind=None
                elif re.match(r"^\s*(?:->|via\b)",t[m.end():]):kind="property"
                elif re.match(r"^\s*=",t[m.end():]) and not re.match(r"^\s*=\s*\(",t[m.end():]):kind=None
                elif re.match(r"^\s*(?:\(|<|=\s*\()",t[m.end():]) and "(" in t:kind="method"
                elif "->" in t:kind="property"
                elif ":" in t:kind="field"
                else:kind=None
                if kind:item(kind,name,i,owner["id"])
        for ch in line:
            if ch=="(":paren+=1
            elif ch==")":paren=max(0,paren-1)
            elif ch=="[":square+=1
            elif ch=="]":square=max(0,square-1)
            elif ch=="{":
                if curly==0 and paren==0 and square==0:owner=pending;pending=None
                curly+=1
            elif ch=="}":
                curly=max(0,curly-1)
                if curly==0:owner=None
    return entries

def project_sources(repo,manifest,mode):
    data=json.loads(manifest.read_text())
    if data["version"]!=1 or mode not in ("preview","published"):raise ValueError("invalid source catalogue version/mode")
    packages=[]; modules=[]; folders=set()
    for entry in data["packages"]:
        folder=entry["folder"];status=entry["status"]
        if not re.fullmatch(r"[a-zA-Z0-9_-]+",folder) or folder in folders or status not in ("preview","ready"):raise ValueError("invalid package entry "+folder)
        folders.add(folder)
        if status=="ready":
            evidence=entry.get("evidence","")
            p=(repo/evidence).resolve()
            if not evidence or repo not in p.parents or not p.is_file():raise ValueError("ready package requires evidence: "+folder)
        if mode=="published" and status!="ready":continue
        root=repo/"packages"/folder
        manifest_text=(root/"Archon.toml").read_text()
        section=re.search(r"(?ms)^\[package\]\s*\n(.*?)(?=^\[|\Z)",manifest_text)
        def field(name):
            m=re.search(r'(?m)^'+name+r'\s*=\s*"([^"]+)"',section[1] if section else "")
            if not m:raise ValueError("missing manifest field "+name+" in "+folder)
            return m[1]
        namespace=field("namespace")
        package={"id":folder,"name":field("name"),"namespace":namespace,"version":field("version"),"status":status,"moduleCount":0}
        for p in sorted((root/"src").rglob("*")):
            if not p.is_file() or p.is_symlink() or not p.name.endswith(".telos"):continue
            if root.resolve() not in p.resolve().parents:raise ValueError("source escapes package")
            parts=list(p.relative_to(root/"src").parts)
            is_index=parts[-1]==".telos"
            module_parts=parts[:-1] if is_index else parts[:-1]+[p.stem]
            module_name=".".join([namespace]+module_parts)
            body=p.read_text(encoding="utf-8")
            modules.append({"id":p.relative_to(repo).as_posix(),"package":folder,"path":parts,"name":module_name,"index":is_index,"body":body,"outline":outline(body),"lineCount":len(body.splitlines())})
            package["moduleCount"]+=1
        packages.append(package)
    return {"mode":mode,"packages":packages,"modules":modules}

