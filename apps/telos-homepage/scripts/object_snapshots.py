"""Validate finite semantic explorer graphs and render their portable overview."""
import json
import re
from html import escape
from pathlib import Path

KINDS = {"object","group","value","type","class","surface","projection","method","property","route","intrinsic","tuple","pack","type-pack","data","variant","selector","pattern","descriptor","shape","type-value","observation","unavailable","record"}
ROLES = {"related","section","type","class","field","superclass","property","method","intrinsic","origin","route","parameter","tail","projection","projection-result","component","observation"}
ID = re.compile(r"^[a-zA-Z0-9_-]{1,100}$")

def validate(model, repo):
    def check(ok, message):
        if not ok:
            raise ValueError("Object snapshot: " + message)
    check(isinstance(model, dict) and model.get("version") == 1, "unsupported version")
    for field in ("id","title","description","scope","root"):
        check(isinstance(model.get(field),str) and 0 < len(model[field]) <= 500, field)
    check(ID.fullmatch(model["id"]), "invalid id")
    nodes=model.get("nodes")
    check(isinstance(nodes,dict) and 0 < len(nodes) <= 1000 and model["root"] in nodes, "invalid nodes/root")
    sources=model.get("sources")
    check(isinstance(sources,list) and 0 < len(sources) <= 100, "sources")
    for source in sources:
        check(isinstance(source,str) and not Path(source).is_absolute() and ".." not in Path(source).parts, "source path")
        p=(repo/source).resolve()
        check(repo.resolve() in p.parents and p.is_file(), "unknown source "+source)
    for nid,node in nodes.items():
        check(ID.fullmatch(nid) and isinstance(node,dict) and node.get("kind") in KINDS, "invalid entity "+nid)
        for field in ("label","preview"):
            check(isinstance(node.get(field),str) and 0 < len(node[field]) <= 500, nid+" "+field)
        if "note" in node: check(isinstance(node["note"],str) and len(node["note"]) <= 2000, nid+" note")
        if "source" in node:
            s=node["source"]
            check(isinstance(s,dict) and s.get("path") in sources and type(s.get("line")) is int and 1 <= s["line"] <= len((repo/s["path"]).read_text().splitlines()), nid+" source")
            check(isinstance(s.get("text"),str) and (repo/s["path"]).read_text().splitlines()[s["line"]-1].strip()==s["text"],nid+" stale source text")
        children=node.get("children")
        check(isinstance(children,list) and len(children)<=150, nid+" children")
        ids=set()
        for edge in children:
            check(isinstance(edge,dict) and isinstance(edge.get("id"),str) and ID.fullmatch(edge["id"]) and edge["id"] not in ids, nid+" edge id")
            ids.add(edge["id"])
            check(isinstance(edge.get("label"),str) and 0 < len(edge["label"]) <= 500 and edge.get("target") in nodes and edge.get("role") in ROLES, nid+" edge")
            if edge["role"]=="projection":
                check(nodes[edge["target"]]["kind"]=="projection", nid+" projection target")
        if node["kind"] in ("projection","observation"):
            check(len(children)<=1 and (not children or children[0]["role"]=="projection-result") and (children or node.get("note")), nid+" projection result or reason")
    seen=set(); todo=[model["root"]]
    while todo:
        nid=todo.pop()
        if nid in seen: continue
        seen.add(nid)
        todo.extend(e["target"] for e in nodes[nid]["children"])
    check(seen==set(nodes), "unreachable nodes: "+str(set(nodes)-seen))
    return model

def render(model):
    """Portable first-frame overview with the same bounded expansion policy."""
    nodes = model["nodes"]
    root = nodes[model["root"]]
    rows = [(0, root["label"], root, True)]
    visible_count = 1 + len(root["children"])
    for edge in root["children"]:
        node = nodes[edge["target"]]
        count = len(node["children"])
        opened = (edge["role"] == "section" or edge["label"] == "Static type") and 0 < count <= 13 - visible_count
        rows.append((1, edge["label"], node, opened))
        if opened:
            visible_count += count
            rows.extend((2, child["label"], nodes[child["target"]], False) for child in node["children"])

    # Keep semantic categories aligned with the live inspector; text is a
    # portable overview, not a second model of the graph.
    palette = {
        "object":"#27568c", "class":"#27568c", "group":"#475569",
        "type":"#67429b", "type-value":"#67429b", "type-pack":"#67429b",
        "surface":"#9a3d60", "projection":"#6239a4",
        "route":"#245ea8", "method":"#245ea8", "property":"#46558e",
        "intrinsic":"#245ea8", "observation":"#46558e", "descriptor":"#405776",
        "value":"#98450f", "data":"#356b48", "variant":"#356b48",
        "tuple":"#356b48", "pack":"#356b48", "record":"#356b48",
        "shape":"#356b48", "selector":"#99366f", "pattern":"#99366f",
    }
    named_kinds = {"type","class","surface","descriptor","shape","variant","type-pack","type-value"}
    generic = {"Semantic type","Nominal type","Nominal declaration","Selected semantic entity."}
    def preview(label,node,opened):
        entity=node
        if node["kind"] in {"projection","observation"} and node["children"]:
            entity=nodes[node["children"][0]["target"]]
        summary=entity["preview"]
        name=entity["label"] if entity["kind"] in named_kinds and entity["label"]!=label and entity["label"] not in summary else ""
        if summary in generic or summary in {label,name}:summary=""
        return " · ".join(s for s in (name,summary) if s)
    def shorten(value,limit):
        return value if len(value)<=limit else value[:limit-1]+"…"

    width=840
    row_height=31
    y0=94
    height=y0+len(rows)*row_height+88
    out=[
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" role="img" aria-labelledby="title desc">',
        f'<title id="title">{escape(model["title"])}</title>',
        f'<desc id="desc">{escape(model["description"])}. Compact overview; full recursive traversal is available in the language book.</desc>',
        f'<rect x="1" y="1" width="{width-2}" height="{height-2}" rx="12" fill="#fff" stroke="#cbd5e1"/>',
        '<rect x="18" y="17" width="32" height="32" rx="8" fill="#f1f5f9" stroke="#d7dae1"/>',
        '<path d="M27 25v16m0-12h11m-11 8h11" stroke="#67429b" stroke-width="1.5" fill="none"/>',
        '<text x="62" y="27" font-family="sans-serif" font-size="10" letter-spacing="1" font-weight="600" fill="#475569">TELOS · SEMANTIC EXPLORER</text>',
        f'<text x="62" y="45" font-family="sans-serif" font-size="17" font-weight="600" fill="#172033">{escape(model["title"])}</text>',
        '<path d="M0 62H840" stroke="#e2e8f0"/>',
        '<text x="20" y="80" font-family="sans-serif" font-size="10" fill="#475569">ENTITY / RELATION</text>',
        '<text x="363" y="80" font-family="sans-serif" font-size="10" fill="#475569">VALUE / SEMANTIC RESULT</text>',
    ]
    for i,(depth,label,node,opened) in enumerate(rows):
        y=y0+i*row_height+(20 if i else 0)
        x=22+depth*20
        color=palette.get(node["kind"],"#475569")
        if depth<=1:
            fill="#f1f5f9" if depth==1 else "#f8fafc"
            out.append(f'<rect x="{x-5}" y="{y-4}" width="{width-x-14}" height="{43 if depth==0 else 27}" rx="5" fill="{fill}" stroke="{"#cbd5e1" if depth==0 else "none"}"/>')
            if depth==0 or opened:
                out.append(f'<rect x="{x-5}" y="{y-4}" width="3" height="{43 if depth==0 else 27}" rx="1" fill="{color}"/>')
        if depth:
            for d in range(depth):
                gx=18+d*20
                out.append(f'<path d="M{gx} {y-5}v31" fill="none" stroke="#b8c3d0"/>')
            out.append(f'<path d="M{x-4} {y+7}h4" fill="none" stroke="#b8c3d0"/>')
        if node["children"]:
            d=f'M{x} {y+5}l4 4 4-4' if opened else f'M{x+2} {y+3}l4 4-4 4'
            out.append(f'<path d="{d}" fill="none" stroke="#64748b" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>')
        else:
            out.append(f'<circle cx="{x+4}" cy="{y+7}" r="1.8" fill="#94a3b8"/>')
        out.append(f'<rect x="{x+16}" y="{y+2}" width="8" height="10" rx="2" fill="{color}" fill-opacity=".85"/>')
        label_text=shorten(label,max(10,(355-x-30)//7))
        value=preview(label,node,opened)
        out.append(f'<text x="{x+31}" y="{y+12}" font-family="monospace" font-size="12" font-weight="{"650" if depth<2 else "400"}" fill="#172033"><title>{escape(label)}</title>{escape(label_text)}</text>')
        out.append(f'<text x="363" y="{y+12}" font-family="monospace" font-size="12" fill="{color}"><title>{escape(value)}</title>{escape(shorten(value,63))}</text>')
    if depth==0:
            root_kind={"object":"Object","data":"Data value","type":"Type","class":"Class"}.get(node["kind"],node["kind"].replace("-"," ").capitalize())
            out.append(f'<text x="{x+31}" y="{y+28}" font-family="sans-serif" font-size="10" fill="#475569">{escape(root_kind)}</text>')
    footer=y0+len(rows)*row_height+27
    out.extend([
        f'<path d="M0 {footer}H840" stroke="#e2e8f0"/>',
        f'<text x="20" y="{footer+19}" font-family="sans-serif" font-size="11" font-weight="600" fill="#334155">{escape(model["scope"])}</text>',
        f'<text x="20" y="{footer+36}" font-family="sans-serif" font-size="11" fill="#475569">Static overview · open the language book to expand the remaining branches.</text>',
        '</svg>',
    ])
    return "\n".join(out)+"\n"

def load(repo, book, write=False):
    models={}; ids=set()
    for path in sorted(book.rglob("*.inspector.json")):
        model=validate(json.loads(path.read_text()),repo)
        if model["id"] in ids: raise ValueError("Duplicate inspector id "+model["id"])
        ids.add(model["id"])
        svg=path.with_suffix(".svg")
        expected=render(model)
        if write: svg.write_text(expected)
        elif not svg.is_file() or svg.read_text()!=expected: raise ValueError("Missing/stale inspector SVG: "+str(svg))
        models[svg.resolve()]=model
    return models

if __name__=="__main__":
    app=Path(__file__).resolve().parents[1]
    load(app.parents[1],app/"content/book",write=True)
