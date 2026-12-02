"use client";
import {useMemo,useState} from "react";
import Link from "next/link";
import {Code2,Download,Search,Link2} from "lucide-react";
import {sourceUrl} from "@/lib/source-model";
import type {SourceDiagram} from "@/lib/source-diagrams.mjs";
import {renderSourceDiagramSvg} from "@/lib/source-diagram-svg.mjs";
import {DocumentDiagram} from "@/components/diagrams/document-diagram";
import {DeclarationIcon} from "@/components/declaration-icon";
import {TypeExpression} from "@/components/diagrams/primitives/semantic";
export function SourceDiagramBrowser({moduleId,diagrams,skipped,initialLine,initialId}:{moduleId:string;diagrams:SourceDiagram[];skipped:number;initialLine?:number;initialId?:string}){
 const [selected,setSelected]=useState(()=>diagrams.find(d=>d.model.id===initialId)?.model.id??diagrams.find(d=>d.ownerLine===initialLine||d.model.source_links?.some(l=>l.line===initialLine))?.model.id??diagrams[0]?.model.id);
 const [query,setQuery]=useState("");
 const filtered=useMemo(()=>diagrams.filter(d=>[d.name,d.kind,d.model.body.declarations[0]?.label??""].join(" ").toLowerCase().includes(query.toLowerCase())),[diagrams,query]);
 const diagram=filtered.find(d=>d.model.id===selected)??filtered[0];
 const permalink=diagram?sourceUrl(moduleId)+"?view=diagrams&diagram="+encodeURIComponent(diagram.model.id):sourceUrl(moduleId);
 const asset=useMemo(()=>diagram?"data:image/svg+xml;charset=utf-8,"+encodeURIComponent(renderSourceDiagramSvg(diagram.model)):undefined,[diagram]);
 return <section className="source-diagram-browser">
  <div className="source-diagram-toolbar">
   <label className="source-diagram-search"><Search size={13}/><input aria-label="Filter declaration diagrams" placeholder="Filter…" value={query} onChange={e=>setQuery(e.target.value)}/></label>
   <div className="source-diagram-choices" role="group" aria-label="Declaration diagrams">{filtered.map(d=><button type="button" key={d.model.id} data-source-owner={d.owner} aria-pressed={diagram?.model.id===d.model.id} onClick={()=>setSelected(d.model.id)}><DeclarationIcon kind={d.kind} name={d.name}/><TypeExpression value={d.name}/>{d.totalParts>1&&<small>{d.part}/{d.totalParts}</small>}<small>L{d.ownerLine}</small></button>)}</div>
   <div className="source-diagram-actions">{skipped>0&&<span title={skipped+" source entries could not be represented"}>+{skipped}</span>}{diagram&&<><Link href={sourceUrl(moduleId,diagram.ownerLine)} title="Read declaration source" aria-label="Read declaration source"><Code2 size={14}/></Link><Link href={permalink} title="Permanent diagram link" aria-label="Permanent diagram link"><Link2 size={14}/></Link><a download={diagram.model.id+".diagram.json"} href={"data:application/json;charset=utf-8,"+encodeURIComponent(JSON.stringify(diagram.model,null,2))} title="Download diagram model" aria-label="Download diagram model"><Download size={14}/></a></>}</div>
  </div>
  {diagram?<div className="source-diagram-stage"><DocumentDiagram key={diagram.model.id} model={diagram.model} asset={asset} sourcePages={[]} navigation={[]} sourceModules={[moduleId]} generated/></div>:<div className="source-diagram-empty"><Search size={18}/><span>No declaration diagrams match the filter.</span></div>}
 </section>;
}
