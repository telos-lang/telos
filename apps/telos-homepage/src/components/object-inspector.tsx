"use client";

import {Fragment,useId,useState,useRef,useEffect,type ReactNode,type RefObject,type CSSProperties} from "react";
import {
  ChevronDown,ChevronRight,CornerUpLeft,Focus,RotateCcw,Maximize2,X,
  ListTree,Download,ArrowLeft,FileCode2,Brackets,Braces,Package,
  ScanSearch,Regex,Eye,Shapes,ScanLine,Layers3,Info,ArrowRight,
  CircleHelp,Blocks,CornerDownRight,type LucideIcon,
} from "lucide-react";
import * as Dialog from "@radix-ui/react-dialog";
import {DeclarationIcon} from "./declaration-icon";
import {bookUrl} from "@/lib/model";
import type {InspectorModel,InspectorEdge,InspectorNode} from "@/lib/object-inspector";

type Step={id:string;label:string;path:string};
type Section="Components & state"|"Type & declaration"|"Callable contracts"|"Methods & properties"|"Projections"|"Reflection"|"Related entities";
const semanticIcons:Record<string,LucideIcon>={
  tuple:Brackets,pack:Package,"type-pack":Layers3,selector:ScanLine,
  pattern:Regex,descriptor:ScanSearch,shape:Shapes,observation:Eye,
  record:Braces,group:Blocks,unavailable:CircleHelp,
};
const iconKinds:Record<string,string>={
  surface:"protocol",projection:"associated-type",route:"method",value:"const",
  group:"namespace",intrinsic:"method",data:"product-data",variant:"variant","type-value":"type",
};
const entityNames=new Set(["type","class","surface","descriptor","shape","variant","type-pack","type-value"]);
const kindLabels:Record<string,string>={
  object:"Object",data:"Data value",type:"Type",class:"Class",surface:"Surface",
  descriptor:"Descriptor",shape:"Shape",variant:"Variant",tuple:"Tuple",pack:"Pack",
  record:"Record","type-pack":"Type pack","type-value":"Type value",projection:"Projection",
  observation:"Observation",method:"Method",property:"Property",route:"Route",
  selector:"Selector",pattern:"Selector pattern",group:"Group",value:"Value",
  intrinsic:"Intrinsic",unavailable:"Unavailable",
};
const lowInformation=new Set(["Semantic type","Nominal type","Nominal declaration","Selected semantic entity."]);

function sectionFor(edge:InspectorEdge,node:InspectorNode):Section{
  if(edge.role==="projection"||edge.role==="projection-result"&&node.kind==="surface"&&edge.label.startsWith("::"))return "Projections";
  if(node.kind==="observation"||edge.role==="observation"||/reflection/i.test(edge.label))return "Reflection";
  if(["field","component","tail"].includes(edge.role))return "Components & state";
  if(edge.role==="route")return "Callable contracts";
  if(["method","property","intrinsic"].includes(edge.role)||/methods$/.test(edge.label))return "Methods & properties";
  if(["type","class","superclass","origin","parameter"].includes(edge.role))return "Type & declaration";
  return "Related entities";
}

// Keep the authored edge order and stable paths. Headings are presentation only;
// homogeneous lists and already named groups need no redundant subheading.
function childRuns(node:InspectorNode,model:InspectorModel){
  const runs:{section:Section;edges:InspectorEdge[]}[]=[];
  for(const edge of node.children){
    const section=sectionFor(edge,model.nodes[edge.target]);
    const last=runs.at(-1);
    if(last?.section===section)last.edges.push(edge);
    else runs.push({section,edges:[edge]});
  }
  return runs;
}

function rowPresentation(node:InspectorNode,label:string,model:InspectorModel,expanded:boolean){
  const isOperation=node.kind==="projection"||node.kind==="observation";
  const result=isOperation&&node.children[0]?.role==="projection-result"?model.nodes[node.children[0].target]:undefined;
  const named=(entity:InspectorNode)=>entityNames.has(entity.kind)&&entity.label!==label&&!entity.preview.includes(entity.label)?entity.label:"";
  let target=named(node);
  let preview=lowInformation.has(node.preview)||node.preview===label||node.preview===target?"":node.preview;
  // In a collapsed operation, show the actual captured result identity, not
  // only its cardinality. An expanded operation delegates the identity to Result.
  if(result){
    target=!expanded?named(result):"";
    preview=expanded||lowInformation.has(result.preview)||result.preview===target||result.preview===label?"":result.preview;
  }
  // Presence is part of a contract, not part of its signature. Keep it
  // visually separate without claiming it for unclassified declarations.
  const presence=node.kind==="route"?preview.match(/^(Required|Optional)\s*·\s*(.*)$/):null;
  return {target,preview:presence?presence[2]:preview,isOperation,presence:presence?.[1],resultKind:result?.kind};

}

export function ObjectInspector({model,asset}:{model:InspectorModel;asset:string}){
  const uid=useId();
  const root:Step={id:model.root,label:model.nodes[model.root].label,path:"root"};
  const defaults=["root"];
  // Prefer the authored primary state groups, but leave space for all root
  // sections. No large inventory is expanded merely because it is a group.
  let initialRows=1+model.nodes[model.root].children.length;
  for(const edge of model.nodes[model.root].children){
    const count=model.nodes[edge.target].children.length;
    if((edge.role==="section"||edge.label==="Static type")&&count>0&&initialRows+count<=13){
      defaults.push("root/"+edge.id);initialRows+=count;
    }
  }
  const [expanded,setExpanded]=useState<Set<string>>(()=>new Set(defaults));
  const [focus,setFocus]=useState<Step[]>([root]);
  const [open,setOpen]=useState(false);
  const [details,setDetails]=useState<string|null>(null);
  const [flash,setFlash]=useState("");
  const active=focus.at(-1)!;
  const inline=useRef<HTMLDivElement>(null),dialog=useRef<HTMLDivElement>(null);
  const inlinePath=useRef<HTMLElement>(null),dialogPath=useRef<HTMLElement>(null);
  useEffect(()=>{
    for(const path of [inlinePath.current,dialogPath.current])if(path)path.scrollLeft=path.scrollWidth;
  },[focus,open]);

  function resetScroll(){
    inline.current?.scrollTo({top:0,left:0});
    dialog.current?.scrollTo({top:0,left:0});
  }
  function reset(){
    setExpanded(new Set(defaults));setFocus([root]);setDetails(null);setFlash("");resetScroll();
  }
  function toggle(path:string){
    setFlash("");
    setExpanded(old=>{
      const next=new Set(old);
      if(next.has(path))next.delete(path);else next.add(path);
      return next;
    });
  }
  function focusOn(chain:Step[]){
    setFocus(chain);setDetails(null);setFlash("");
    setExpanded(old=>new Set([...old,chain.at(-1)!.path]));
    resetScroll();
  }
  function jump(step:Step){
    setFlash(step.path);
    const index=focus.findIndex(x=>x.path===step.path);
    if(index>=0&&step.path!==active.path)setFocus(focus.slice(0,index+1));
    requestAnimationFrame(()=>{
      const host=open?dialog.current:inline.current;
      const el=Array.from(host?.querySelectorAll<HTMLElement>("[data-tree-path]")??[]).find(x=>x.dataset.treePath===step.path);
      el?.scrollIntoView({block:"nearest"});
      el?.querySelector<HTMLElement>("button")?.focus({preventScroll:true});
    });
  }

  function renderTree(prefix:string,host:RefObject<HTMLDivElement|null>){
    let budget=600;
    function row(step:Step,ancestors:Step[],edge?:InspectorEdge,depth=0):ReactNode{
      if(--budget<0)return null;
      const node=model.nodes[step.id];
      const cycle=ancestors.find(x=>x.id===step.id);
      const hasChildren=node.children.length>0;
      const canExpand=hasChildren&&!cycle&&depth<24;
      const show=canExpand&&expanded.has(step.path);
      const chain=[...ancestors,step];
      const section=edge?.role==="section"||(depth===1&&active.path==="root");
      const SemanticIcon=semanticIcons[node.kind];
      // Stored-field names retain field styling, but the icon describes the value
      // (e.g. product data or variant) rather than falsely classifying it as a scalar.
      const kind=node.kind==="value"&&edge?.role==="field"?"field":
        node.kind==="value"&&edge?.role==="component"?"component":
        edge?.role==="parameter"&&node.kind==="type"?"type":
        node.kind==="route"&&!step.label.includes("(")?"property":iconKinds[node.kind]||node.kind;
      const {target,preview,isOperation,presence,resultKind}=rowPresentation(node,step.label,model,!!show);
      const operationBackReference=isOperation&&!show&&node.children[0]?.role==="projection-result"
        ?ancestors.find(a=>a.id===node.children[0].target):undefined;
      const hasDetails=!!(node.note||node.source);
      const resultEdge=edge?.role==="projection-result"&&!step.label.startsWith("::");
      const action=()=>cycle?jump(cycle):canExpand?toggle(step.path):hasChildren?focusOn(chain):setDetails(details===step.path?null:step.path);
      const content=<>
        <span className="oi-chevron">{cycle?<CornerUpLeft size={14}/>:canExpand?(show?<ChevronDown size={15}/>:<ChevronRight size={15}/>):hasChildren?<Focus size={13}/>:resultEdge?<CornerDownRight size={13}/>:<span className="oi-dot"/>}</span>
        <span className="oi-kind-icon">{cycle?null:SemanticIcon?<SemanticIcon className="oi-semantic-icon" size={15} strokeWidth={1.8} aria-hidden="true"/>:<DeclarationIcon kind={kind} name={step.label}/>}</span>
        <span className="oi-label">
          <span className="oi-key">
            <span className="oi-name">{step.label}</span>
            {depth===0&&<span className="oi-root-kind">{kindLabels[node.kind]||node.kind}</span>}
          </span>
          <span className="oi-payload" data-result-kind={resultKind}>
            {cycle?<>{node.label!==step.label&&<span className="oi-target">{node.label}</span>}<span className="oi-cycle">cyclic reference</span></>:operationBackReference?<><CornerUpLeft className="oi-result-arrow" size={12} aria-hidden="true"/><span className="oi-target">{model.nodes[operationBackReference.id].label}</span><span className="oi-cycle-preview">returns ancestor</span></>:<>
              {isOperation&&!show&&resultKind&&(target||preview)&&<ArrowRight className="oi-result-arrow" size={12} aria-hidden="true"/>}
              {target&&<span className="oi-target">{target}</span>}
              {preview&&<span className="oi-preview" data-literal={node.kind==="value"&&preview.startsWith('"')?"string":node.kind==="value"&&/^(true|false)\b/.test(preview)?"boolean":undefined}>{preview}</span>}
              {presence&&<span className="oi-presence" data-presence={presence.toLowerCase()}>{presence}</span>}
            </>}
          </span>
        </span>
      </>;
      const runs=show?childRuns(node,model):[];
      const showHeadings=depth>0&&node.kind!=="group"&&runs.length>1&&node.children.length>=3;
      return <div key={step.path} className="oi-branch" data-kind={node.kind} data-role={edge?.role} data-depth={depth} style={{"--oi-depth":Math.min(depth,8)} as CSSProperties}>
        <div data-tree-path={step.path} data-cycle={cycle?"true":undefined} data-expanded={show?"true":undefined} data-result={resultEdge?"true":undefined} className={"oi-row"+(section?" oi-section":"")+(depth===0?" oi-root":"")+(flash===step.path?" oi-highlight":"")}>
          {cycle||hasChildren||hasDetails?<button type="button" className="oi-disclosure" aria-label={cycle?"Return to "+cycle.label:canExpand?(show?"Collapse ":"Expand ")+step.label:hasChildren?"Focus subtree "+step.label:"Inspect "+step.label} aria-expanded={canExpand?show:undefined} onClick={action}>{content}</button>:<div className="oi-disclosure oi-leaf">{content}</div>}
          {!cycle&&(hasDetails||hasChildren&&depth>0)&&<span className="oi-row-actions">
            {hasDetails&&<button type="button" aria-label={"Details for "+step.label} aria-expanded={details===step.path} title="Details" onClick={()=>setDetails(details===step.path?null:step.path)}><Info size={14}/></button>}
            {hasChildren&&depth>0&&<button type="button" aria-label={"Focus "+step.label} title="Focus subtree" onClick={()=>focusOn(chain)}><Focus size={14}/></button>}
          </span>}
        </div>
        {!cycle&&details===step.path&&<div className="oi-detail">
          {node.note&&<div>{node.note}</div>}
          {node.source&&<div className="oi-source"><code>{node.source.text}</code><a href={bookUrl(node.source.path,"L"+node.source.line)}><FileCode2 size={13}/> View declaration <span>· L{node.source.line}</span></a></div>}
        </div>}
        {show&&<div className="oi-children">
          {runs.map((run,i)=><Fragment key={i}>
            {showHeadings&&run.edges.length>1&&run.section!=="Related entities"&&<div className="oi-run-heading">{run.section}</div>}
            {run.edges.map(e=>row({id:e.target,label:e.label,path:step.path+"/"+e.id},chain,e,depth+1))}
          </Fragment>)}
        </div>}
      </div>;
    }
    const tree=row(active,focus.slice(0,-1));
    return <div ref={host} className="oi-body" aria-label={prefix+" semantic tree"}><div className="oi-column-head" aria-hidden="true"><span>Entity / relation<span className="oi-mobile-column"> · result</span></span><span>Value / semantic result</span></div>{tree}{budget<0&&<div className="oi-limit">Visible row limit reached. Collapse a branch or focus a subtree to continue.</div>}</div>;
  }
  function toolbar(expandedDialog=false){
    return <div className="oi-toolbar">
      <nav ref={expandedDialog?dialogPath:inlinePath} className="oi-crumbs" aria-label="Explorer path">
        {focus.length>1&&<button type="button" aria-label="Previous subtree" onClick={()=>focusOn(focus.slice(0,-1))}><ArrowLeft size={14}/></button>}
        {focus.map((s,i)=><span key={s.path}>{i>0&&<ChevronRight size={11} aria-hidden="true"/>}<button type="button" title={s.label} aria-current={i===focus.length-1?"location":undefined} onClick={()=>focusOn(focus.slice(0,i+1))}>{s.label}</button></span>)}
      </nav>
      <button type="button" className="oi-reset" aria-label="Reset explorer" title="Reset explorer" onClick={reset}><RotateCcw size={14}/><span>Reset</span></button>
    </div>;
  }
  function footer(){
    return <><span className="oi-scope">{model.scope}</span><span>{model.description}</span><span className="oi-hints"><span><ChevronRight size={12}/> Expand</span><span><Focus size={12}/> Focus subtree</span><span><CornerUpLeft size={12}/> Return to ancestor</span></span></>;
  }
  return <figure className="object-inspector" id={"inspector-"+model.id} aria-labelledby={uid+"-title"}>
    <header className="oi-header">
      <span className="oi-symbol"><ListTree size={21}/></span>
      <div className="oi-heading"><span>Semantic explorer</span><strong id={uid+"-title"}>{model.title}</strong></div>
      <a href={asset} download={model.id+".svg"} aria-label="Export static SVG" title="Export static SVG"><Download size={16}/></a>
      <Dialog.Root open={open} onOpenChange={setOpen}>
        <Dialog.Trigger asChild><button type="button" aria-label="Expand explorer" title="Expand explorer"><Maximize2 size={16}/></button></Dialog.Trigger>
        <Dialog.Portal><Dialog.Overlay className="doc-diagram-overlay"/><Dialog.Content className="oi-dialog">
          <header className="oi-header"><span className="oi-symbol"><ListTree size={21}/></span><Dialog.Title>{model.title}</Dialog.Title><Dialog.Close asChild><button type="button" aria-label="Close explorer"><X size={19}/></button></Dialog.Close></header>
          {toolbar(true)}{renderTree("Expanded",dialog)}<Dialog.Description className="oi-caption">{footer()}</Dialog.Description>
        </Dialog.Content></Dialog.Portal>
      </Dialog.Root>
    </header>
    {toolbar()}{renderTree("Inline",inline)}
    <figcaption className="oi-caption">{footer()}</figcaption>
  </figure>;
}
