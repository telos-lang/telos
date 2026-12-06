"""Project the book and a deliberately non-semantic source inventory into a website snapshot."""
import hashlib, json, os, re, shutil, sys
from pathlib import Path
from api_projection import project_api
from source_projection import project_sources
from object_snapshots import load as load_inspectors

APP=Path(__file__).resolve().parents[1]
REPO=APP.parents[1]
BOOK=APP/"content/book"
OUT=APP/"public/generated"
PRIVATE=APP/".generated"
SPEC=REPO/"docs/spec"
SOURCES=REPO/"packages/universe/src"
def key(p): return p.relative_to(REPO).as_posix()
def read(p): return p.read_text(encoding="utf-8")
def title(p,body):
    m=re.search(r"^#\s+(.+)$",body,re.M)
    return m.group(1).strip() if m else p.stem.replace("-"," ").title()
def allowed(p):
    return any(p==r or r in p.parents for r in [BOOK,SPEC,REPO/"packages",REPO/"examples"])
def main():
    if OUT.exists():shutil.rmtree(OUT)
    OUT.mkdir(parents=True)
    PRIVATE.mkdir(exist_ok=True)
    pages={}; assets={}; warnings=[]
    api=project_api(os.environ.get("TELOS_API_BUNDLE"))
    api_symbols={(package["id"],symbol["id"],symbol["identityKey"]):symbol for package in api for symbol in package["symbols"]}
    # Validate every authoring model before exposing it to the frontend.
    sys.path.insert(0,str(BOOK/"visuals/tooling"))
    from render import validate as validate_diagram, render as render_diagram
    diagrams={}; diagram_ids=set()
    for model_path in sorted(BOOK.rglob("*.diagram.json")):
        model=validate_diagram(json.loads(read(model_path)))
        if model["id"] in diagram_ids:raise ValueError("Duplicate diagram ID: "+model["id"])
        diagram_ids.add(model["id"])
        svg_path=model_path.with_suffix(".svg")
        if not svg_path.is_file() or read(svg_path)!=render_diagram(model):
            raise ValueError("Missing or stale diagram SVG; run visuals/tooling/render.py: "+str(svg_path))
        diagrams[svg_path.resolve()]=(model_path,model)
    inspectors=load_inspectors(REPO,BOOK)
    def register(p):
        if not p.is_file() or not allowed(p):return None
        k=key(p)
        if k in pages:return k
        if (p.name!=".telos" and p.suffix.lower() not in (".md",".telos",".toml",".json",".py",".mmd",".txt")) or p.stat().st_size>1_000_000:return None
        body=read(p); is_md=p.suffix==".md"
        pages[k]={"id":k,"title":title(p,body) if is_md else p.name,"body":body,"kind":"markdown" if is_md else "source","links":{}}
        return k
    order=["learn","philosophy","idioms","patterns","style","architecture","case-studies","reference","visuals","verification","planning"]
    def book_order(p):
        parts=p.relative_to(BOOK).parts
        if len(parts)==1:return (-1,())
        return (order.index(parts[0]) if parts[0] in order else len(order),tuple("" if part in ("README.md","INDEX.md","index.md") else part for part in parts[1:]))
    book_files=sorted(BOOK.rglob("*.md"),key=book_order)
    spec_files=sorted(p for section in ("lang","universe","toolchain","telosdoc","packages") for p in (SPEC/section).rglob("*.md"))
    for p in book_files+spec_files:register(p)
    pattern=re.compile(r"^((?:(?:export|native|intrinsic|primitive|abstract|base|final|const|internal|private|public)\s+)*)(class|data|trait|protocol|type|object|fn)\s+([A-Za-z_][A-Za-z_0-9]*)\b(.*)$")
    inventory=[]
    for p in sorted(SOURCES.rglob("*.telos")):
        body=read(p); source=register(p); module=p.relative_to(SOURCES).with_suffix("").as_posix().replace("/",".")
        for line_no,line in enumerate(body.splitlines(),1):
            m=pattern.match(line)
            if not m:continue
            mods,kind,name,tail=m.groups()
            if name=="module" and kind=="fn":continue
            # Source scan is not a publication/visibility resolver. Explicit private/internal candidates are not published as entries.
            if {"private","internal"} & set(mods.split()):continue
            inventory.append({"id":f"source:{module}:{name}:{line_no}","name":name,"kind":kind,"module":module,"group":module.split(".")[0] if "." in module else "core","source":source,"line":line_no,"signature":line.strip(),"status":"source candidate","exported":"export" in mods.split()})
    processed=set()
    while True:
        pending=[p for p in pages.values() if p["id"] not in processed]
        if not pending:break
        for page in pending:
            processed.add(page["id"])
            if page["kind"]!="markdown":continue
            src=REPO/page["id"]
            for target in re.findall(r"\]\(([^)\n]+)\)",page["body"]):
                if re.match(r"^(https?://|mailto:|#)",target):continue
                path,sep,fragment=target.partition("#")
                p=(src.parent/path).resolve()
                if not p.exists() or not allowed(p):
                    page["links"][target]={"kind":"unavailable"}
                    if BOOK in src.parents and not p.exists():warnings.append((page["id"],target))
                    continue
                if p.is_dir():p=next((p/x for x in ("README.md","INDEX.md","index.md") if (p/x).is_file()),p)
                if p.suffix.lower() in (".svg",".png",".jpg",".jpeg",".webp"):
                    name=hashlib.sha256(key(p).encode()).hexdigest()[:16]+p.suffix
                    shutil.copyfile(p,OUT/name);assets[key(p)]=name
                    page["links"][target]={"kind":"asset","path":name}
                    if p in inspectors:
                        model=inspectors[p]
                        for source in model['sources']: register(REPO/source)
                        page['links'][target]['inspector']=model
                    if p in diagrams:
                        model_path,model=diagrams[p]
                        # Reuse image syntax so external Markdown still renders its SVG.
                        model_id=register(model_path)
                        source_pages=[dest for source in model["sources"] if (dest:=register(REPO/source))]
                        navigation=[]
                        for nav in model.get("navigation",[]):
                            if nav["kind"]=="atlas":navigation.append(nav);continue
                            symbol=api_symbols.get((nav["package_id"],nav["symbol_id"],nav["identity_key"]))
                            if symbol and ("member_id" not in nav or any(mem["id"]==nav["member_id"] and mem["anchor"]==nav["anchor"] for mem in symbol["members"])):
                                navigation.append(nav)
                        page["links"][target].update(diagram=model,modelPath=model_id,sourcePages=source_pages,diagramNavigation=navigation)
                else:
                    dest=register(p)
                    page["links"][target]={"kind":"page","id":dest,"anchor":fragment} if dest else {"kind":"unavailable"}
    if warnings:raise SystemExit("Broken book links: "+repr(warnings))
    atlas=json.loads(read(APP/"content/atlas/core.json"))
    ids={n["id"] for n in atlas["nodes"]}
    assert len(ids)==len(atlas["nodes"])
    for n in atlas["nodes"]:
        assert register(REPO/n["source"]),n
    for e in atlas["edges"]:
        assert e["from"] in ids and e["to"] in ids and register(REPO/e["source"]),e
    # Reachability is undirected for navigation, not a subtyping claim.
    adjacency={id:set() for id in ids}
    seen_edges=set()
    for e in atlas["edges"]:
        edge_key=(e["from"],e["to"],e["kind"])
        assert edge_key not in seen_edges, ("Duplicate atlas edge",edge_key)
        seen_edges.add(edge_key)
        adjacency[e["from"]].add(e["to"])
        adjacency[e["to"]].add(e["from"])
    assert "any" in ids
    reached={"any"}
    pending=["any"]
    while pending:
        for other in adjacency[pending.pop()]-reached:
            reached.add(other)
            pending.append(other)
    assert reached==ids, ("Disconnected atlas nodes",sorted(ids-reached))
    catalogue=json.loads(read(BOOK/"patterns/chapter-catalogue.json"))
    # Keep source and specification pages separate from the authored book. Reference data is not a resolved API.
    payload={"pages":list(pages.values()),"book":list(map(key,book_files)),"spec":list(map(key,spec_files)),"inventory":inventory,"atlas":atlas,"catalogue":catalogue,"api":api}
    (PRIVATE/"book.json").write_text(json.dumps(payload,ensure_ascii=False,separators=(",",":"))+"\n")
    source_catalog=project_sources(REPO,APP/"content/source-packages.json",os.environ.get("TELOS_SOURCE_MODE","preview"))
    (PRIVATE/"source.json").write_text(json.dumps(source_catalog,ensure_ascii=False,separators=(",",":"))+"\n")
    print("Source catalogue:",len(source_catalog["packages"]),"packages,",len(source_catalog["modules"]),"modules,",source_catalog["mode"])
    print(f"Book: {len(book_files)} chapters, {len(spec_files)} specification pages, {len(inventory)} source candidates, {len(atlas['nodes'])} curated nodes, {len(atlas['edges'])} edges; {len(assets)} assets, {len(diagrams)} validated diagram models")
if __name__=="__main__":main()
