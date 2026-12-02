"use client";

import { Box, Boxes, Binary, Braces, CircuitBoard, Combine, ScanLine, ShieldCheck, Workflow, Waypoints, type LucideIcon } from "lucide-react";
import { Checkbox } from "../ui/checkbox";
import { Badge } from "../ui/card";

const styles:Record<string,{icon:LucideIcon;color:string;tag:string}>={
  "Nominal tower":{icon:Box,color:"var(--node-class)",tag:"Class"},
  "Metaclass chains":{icon:Boxes,color:"var(--node-metaclass)",tag:"Meta"},
  "Type forms":{icon:Braces,color:"var(--tok-generic)",tag:"Form"},
  "Type lattice":{icon:Combine,color:"var(--node-type)",tag:"Type"},
  "Capabilities":{icon:ShieldCheck,color:"var(--node-trait)",tag:"Trait"},
  "Boundaries":{icon:ScanLine,color:"var(--node-boundary)",tag:"Boundary"},
  "Dispatch evidence":{icon:Workflow,color:"var(--node-protocol)",tag:"Evidence"},
  "Callable capabilities":{icon:CircuitBoard,color:"var(--tok-selector)",tag:"Call"},
  "Collections":{icon:Boxes,color:"var(--node-data)",tag:"Data"},
  "Reflection":{icon:Binary,color:"var(--tok-associated)",tag:"Reflect"}
};

export function RegionOptions({groups,selected,onToggle}:{groups:string[];selected:Set<string>;onToggle:(region:string)=>void}){
  const row=(region:string)=>{
    const {icon:Icon,color,tag}=styles[region]??{icon:Waypoints,color:"var(--muted-foreground)",tag:"Region"};
    const checked=selected.has(region);
    const label=region;
    const id="atlas-region-"+region.toLowerCase().replace(/[^a-z0-9]+/g,"-");
    return <label key={region} htmlFor={id} className={"atlas-region-option"+(checked?" checked":"")}>
      <span className="atlas-region-icon" style={{color}}><Icon size={15} strokeWidth={1.8}/></span>
      <span className="atlas-region-name">{label}</span>
      <Badge className="atlas-region-badge" style={{color}}>{tag}</Badge>
      <Checkbox id={id} aria-label={label} checked={checked} onCheckedChange={()=>onToggle(region)} className="atlas-region-check"/>
    </label>;
  };
  const all=groups.every(g=>selected.has(g));
  return <div className="atlas-region-options">
    <div className="atlas-layers-header">
      <h2>Layers</h2>
      <label htmlFor="atlas-all-layers" className="atlas-all-layers"><span>All</span><Checkbox id="atlas-all-layers" aria-label="All layers" checked={all?true:selected.size>0?"indeterminate":false} onCheckedChange={()=>onToggle("all")}/></label>
    </div>
    <div className="atlas-region-list">{groups.map(row)}</div>
  </div>;
}
