import Link from "next/link";
import {notFound} from "next/navigation";
import {getSources,getSourceNavigation,getSourceOutline,getSourceModuleNav} from "@/lib/source-content";
import {sourceUrl} from "@/lib/source-model";
import {projectSourceDiagrams} from "@/lib/source-diagrams.mjs";
import {SourceBrowser} from "@/components/source/source-browser";
import {Card} from "@/components/ui/card";
import {BookOpen,Code2,ArrowUpRight} from "lucide-react";
export async function generateMetadata({params}:{params:Promise<{slug?:string[]}>}){const {slug}=await params;return {title:slug?slug.at(-1)+" · Source":"Package source"}}
export default async function SourcePage({params,searchParams}:{params:Promise<{slug?:string[]}>;searchParams:Promise<{view?:string;line?:string;diagram?:string}>}){
 const {slug}=await params;const catalog=getSources();const selected=slug?catalog.modules.find(m=>m.id===slug.join("/")):undefined;
 if(slug&&!selected)notFound();
 const nav=getSourceModuleNav(catalog);
 const query=await searchParams;
 const module=selected?{...selected,outline:getSourceOutline(catalog,selected.id)}:undefined;
 const diagramView=query.view==="diagrams"&&module?projectSourceDiagrams(module):undefined;
 const overview=<div className="source-overview"><div className="eyebrow">LIBRARY / SOURCE</div><h1>Explore the implementation.</h1><p>Browse complete package modules, declarations and implementation blocks. Source code is separate from the explanatory book and the compiler API reference.</p><div className="source-notice"><strong>{catalog.mode==="preview"?"Development source catalogue":"Approved package catalogue"}</strong><p>{catalog.mode==="preview"?"Preview packages are included for engineering inspection. Their presence is not a claim of package completion or release readiness.":"Only packages explicitly approved in the source catalogue are listed."} Module outlines are lexical, not compiler-resolved.</p></div><div className="source-package-cards">{catalog.packages.map(p=>{const m=catalog.modules.find(m=>m.package===p.id&&m.index&&m.path.length===1)||catalog.modules.find(m=>m.package===p.id);return m?<Link href={sourceUrl(m.id)} key={p.id}><Card className="source-package-card"><Code2 size={20}/><span className="source-package-status">{p.status}</span><h2>{p.name}</h2><small>{p.namespace} · {p.version}</small><p>{p.moduleCount} modules <ArrowUpRight size={14}/></p></Card></Link>:null})}</div>{!catalog.packages.length&&<p>No package has been approved in this build. See the publication policy in the application README.</p>}<Link href="/reference/api" className="context-link"><BookOpen size={14}/> Explore the compiler API reference</Link></div>;
 return <SourceBrowser packages={catalog.packages} modules={nav} selected={module} diagrams={diagramView?.diagrams} skippedDiagrams={diagramView?.skipped.length} initialDiagramLine={Number(query.line)||undefined} initialDiagramId={query.diagram} navigation={selected&&!diagramView?getSourceNavigation(catalog,selected.id):undefined} overview={overview}/>;
}
