"use client";
import {useMemo,useState} from "react";
import Link from "next/link";
import {Search,ArrowUpRight,Network,BookOpen,Link2} from "lucide-react";
import {bookUrl} from "@/lib/model";
import {searchDiagrams,relatedDiagrams,type DiagramCatalogueEntry} from "@/lib/diagram-catalogue.mjs";
import {DocumentDiagram,diagramKinds} from "./document-diagram";

export function DiagramCatalogue({entries,initialId,initialQuery="",initialKind="all",initialScope="all"}:{entries:DiagramCatalogueEntry[];initialId?:string;initialQuery?:string;initialKind?:string;initialScope?:string}){
 const [query,setQuery]=useState(initialQuery),[kind,setKind]=useState(initialKind),[scope,setScope]=useState(initialScope);
 const [selected,setSelected]=useState(initialId??entries[0]?.id);
 const filtered=useMemo(()=>searchDiagrams(entries,query,kind,scope),[entries,query,kind,scope]);
 const current=filtered.find(e=>e.id===selected)??filtered[0];
 const related=current?relatedDiagrams(current,entries):[];
 const choose=(id:string,reset=false)=>{if(reset){setQuery("");setKind("all");setScope("all")}setSelected(id);};
 const permanent=current?"/diagrams?id="+encodeURIComponent(current.id):"/diagrams";
 const kinds=[...new Set(entries.map(e=>e.model.kind))].sort();
 return <main className="wide-page diagram-catalogue">
  <div className="eyebrow">LIBRARY / VISUALIZATIONS</div>
  <h1>Diagram catalogue</h1><p className="lede">Browse authored semantic models by concept, diagram type, source declaration and documentation chapter. Each entry links to its original context.</p>
  <div className="diagram-catalogue-summary"><span><strong>{entries.length}</strong> models</span><span><strong>{kinds.length}</strong> diagram types</span><span><strong>{new Set(entries.flatMap(e=>e.placements.map(p=>p.id))).size}</strong> chapters</span><Link href="/source">Package source diagrams <ArrowUpRight size={13}/></Link></div>
  <div className="diagram-catalogue-filters"><label className="field-search"><Search size={16}/><input aria-label="Search diagrams" value={query} onChange={e=>setQuery(e.target.value)} placeholder="Search types, concepts, selectors…"/></label><label><span>Type</span><select aria-label="Diagram type" value={kind} onChange={e=>setKind(e.target.value)}><option value="all">All types</option>{kinds.map(k=><option key={k} value={k}>{diagramKinds[k].label}</option>)}</select></label><label><span>Provenance</span><select aria-label="Diagram provenance" value={scope} onChange={e=>setScope(e.target.value)}><option value="all">All scopes</option>{["source-backed","specification","illustrative","editorial"].map(s=><option key={s} value={s}>{s.replace("-"," ")}</option>)}</select></label></div>
  <div className="diagram-catalogue-workspace">
   <aside className="diagram-catalogue-list"><div className="diagram-catalogue-list-head">{filtered.length} matching models</div><div className="diagram-catalogue-scroll">{filtered.map(e=>{const Icon=diagramKinds[e.model.kind].icon;return <button key={e.id} data-catalogue-id={e.id} type="button" aria-pressed={e.id===current?.id} onClick={()=>choose(e.id)}><Icon size={16}/><span><strong>{e.model.title}</strong><small>{diagramKinds[e.model.kind].label} · {e.placements.length} {e.placements.length===1?"chapter":"chapters"}</small></span></button>})}{!filtered.length&&<p>No matching diagrams.</p>}</div></aside>
   <section className="diagram-catalogue-preview">{current?<><div className="diagram-catalogue-preview-head"><span>{current.model.scope.replace("-"," ")}</span><Link href={permanent}><Link2 size={14}/> Permanent link</Link></div><DocumentDiagram cataloguePreview key={current.id} model={current.model} asset={current.asset} modelPath={current.modelPath} sourcePages={current.sourcePages} navigation={current.navigation}/>
    <section className="diagram-catalogue-context"><h2><BookOpen size={16}/> In the documentation</h2>{current.placements.map(p=><Link key={p.id} href={bookUrl(p.id,"diagram-"+current.id)}><span>{p.title}<small>{p.id.replace("apps/telos-homepage/content/book/","")}</small></span><ArrowUpRight size={14}/></Link>)}</section>
    {related.length>0&&<section className="diagram-catalogue-context"><h2><Network size={16}/> Related by exact source or Atlas identity</h2>{related.slice(0,12).map(e=><button key={e.id} type="button" onClick={()=>choose(e.id,true)}><span>{e.title}<small>{[...e.sharedSources,...e.sharedAtlas.map(t=>"Atlas: "+t)].join(" · ")}</small></span><ArrowUpRight size={14}/></button>)}</section>}
    </>:<div className="diagram-catalogue-empty">Choose another filter or search term.</div>}</section>
  </div>
 </main>;
}
