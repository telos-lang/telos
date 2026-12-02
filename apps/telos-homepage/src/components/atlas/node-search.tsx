"use client";

import {useMemo,useState} from "react";
import * as Dialog from "@radix-ui/react-dialog";
import {Search,X,ArrowUpRight} from "lucide-react";
import type {AtlasNode} from "@/lib/model";
import {Button} from "../ui/button";
import {Badge} from "../ui/card";

export function NodeSearch({nodes,onPick}:{nodes:AtlasNode[];onPick:(id:string)=>void}){
 const [open,setOpen]=useState(false);
 const [query,setQuery]=useState("");
 const results=useMemo(()=>{
   const q=query.trim().toLowerCase();
   const rank=(n:AtlasNode)=>n.label.toLowerCase()===q?0:n.label.toLowerCase().startsWith(q)?1:n.label.toLowerCase().includes(q)?2:3;
   return nodes.filter(n=>!q||(n.label+" "+n.summary+" "+n.kind+" "+n.group).toLowerCase().includes(q))
     .sort((a,b)=>rank(a)-rank(b)||a.label.localeCompare(b.label));
 },[nodes,query]);
 const pick=(id:string)=>{onPick(id);setOpen(false)};
 return <Dialog.Root open={open} onOpenChange={value=>{setOpen(value);if(value)setQuery("")}}>
   <Dialog.Trigger asChild><Button variant="outline" size="sm" className="atlas-search-trigger" aria-label="Search atlas" title="Search atlas"><Search/><span>Search</span></Button></Dialog.Trigger>
   <Dialog.Portal>
     <Dialog.Overlay className="dialog-overlay"/>
     <Dialog.Content className="search-dialog atlas-node-search">
       <Dialog.Title className="sr-only">Search Semantic Atlas</Dialog.Title>
       <Dialog.Description className="sr-only">Find a semantic node by name, kind or description. Select a result to explore its neighbourhood.</Dialog.Description>
       <form className="search-input" onSubmit={e=>{e.preventDefault();if(results[0])pick(results[0].id)}}>
         <Search size={18}/><input autoFocus aria-label="Search all nodes" placeholder="Search all nodes…" value={query} onChange={e=>setQuery(e.target.value)}/>
         <Dialog.Close asChild><Button type="button" variant="ghost" size="icon" aria-label="Close atlas search"><X/></Button></Dialog.Close>
       </form>
       <div className="atlas-search-results">
         {results.map(n=><button type="button" key={n.id} className="atlas-search-result" onClick={()=>pick(n.id)}>
           <div className={"atlas-search-result-label kind-"+n.kind}><code>{n.label}</code><Badge className="atlas-search-kind">{n.kind.replace("-"," ")}</Badge><small>{n.group}</small></div><ArrowUpRight size={15}/>
         </button>)}
         {!results.length&&<p className="atlas-search-empty">No matching nodes.</p>}
       </div>
     </Dialog.Content>
   </Dialog.Portal>
 </Dialog.Root>
}
