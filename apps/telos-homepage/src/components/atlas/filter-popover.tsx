"use client";

import * as Popover from "@radix-ui/react-popover";
import {SlidersHorizontal,RotateCcw} from "lucide-react";
import {RELATIONS} from "@/lib/atlas/layout";
import {Button} from "../ui/button";
import {Checkbox} from "../ui/checkbox";
import {RelationSwatch} from "./relation-markers";

export type AtlasFilters={
  edgeKinds:Set<string>;
  kinds:string[];
  kind:string;
  isolate:boolean;
  setEdgeKinds:(value:Set<string>)=>void;
  setKind:(value:string)=>void;
  setIsolate:(value:boolean)=>void;
  reset:()=>void;
};
const presets=[
  {label:"All",kinds:Object.keys(RELATIONS)},
  {label:"Hierarchy",kinds:["inherits","class-of","subtype","bottom","class-value"]},
  {label:"Capabilities",kinds:["conforms","requires","blanket","contract","deferred"]}
];

export function FilterPopover({filters:f}:{filters:AtlasFilters}){
 const modified=f.edgeKinds.size!==Object.keys(RELATIONS).length||f.kind!=="all"||f.isolate;
 return <Popover.Root>
   <Popover.Trigger asChild><Button size="icon" variant="ghost" className={"atlas-filter-trigger"+(modified?" modified":"")} title="Filters" aria-label="Filters"><SlidersHorizontal/>{modified&&<span className="atlas-filter-active-dot"/>}</Button></Popover.Trigger>
   <Popover.Portal><Popover.Content className="atlas-filter-popover" side="top" align="center" sideOffset={12} collisionPadding={12} aria-label="Graph filters" style={{backdropFilter:"blur(16px) saturate(1.15)"}}>
     <div className="atlas-filter-header"><h3>Filters</h3><Button variant="ghost" size="sm" onClick={f.reset}><RotateCcw/> Reset</Button></div>
     <div className="atlas-filter-group">
       <h4>Connections</h4>
       <div className="atlas-filter-presets">{presets.map(p=>{
         const active=p.kinds.length===f.edgeKinds.size&&p.kinds.every(k=>f.edgeKinds.has(k));
         return <button type="button" key={p.label} aria-pressed={active} onClick={()=>f.setEdgeKinds(new Set(p.kinds))}>{p.label}</button>
       })}</div>
       <div className="atlas-filter-relations">{Object.entries(RELATIONS).map(([k,v])=><label key={k} htmlFor={"atlas-edge-filter-"+k} className="edge-filter">
         <RelationSwatch kind={k}/><span>{v.label}</span><Checkbox id={"atlas-edge-filter-"+k} aria-label={v.label} checked={f.edgeKinds.has(k)} onCheckedChange={checked=>{const next=new Set(f.edgeKinds);if(checked===true)next.add(k);else next.delete(k);f.setEdgeKinds(next)}}/>
       </label>)}</div>
     </div>
     <div className="atlas-filter-group">
       <label className="atlas-filter-kind" htmlFor="atlas-node-kind"><span>Node kind</span><select id="atlas-node-kind" aria-label="Node kind" value={f.kind} onChange={e=>f.setKind(e.target.value)}><option value="all">All kinds</option>{f.kinds.map(k=><option value={k} key={k}>{k.replace("-"," ")}</option>)}</select></label>
       <label className="atlas-filter-isolate" htmlFor="atlas-dim-edges"><span>Dim unrelated edges</span><Checkbox id="atlas-dim-edges" checked={f.isolate} onCheckedChange={v=>f.setIsolate(v===true)}/></label>
     </div>
   </Popover.Content></Popover.Portal>
 </Popover.Root>
}
