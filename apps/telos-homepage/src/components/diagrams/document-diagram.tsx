"use client";
import { useId, useState } from "react";
import { ArrowUpRight, ArrowLeftRight, Braces, Diamond, ListOrdered, Route, Download, GitBranch, GitFork, Layers3, ListTree, Link2, Maximize2, Network, PanelsTopLeft, Table2, Workflow, X } from "lucide-react";
import Link from "next/link";
import * as Dialog from "@radix-ui/react-dialog";
import {sourceUrl} from "@/lib/source-model";
import { bookUrl } from "@/lib/model";
import type { DiagramModel, DiagramNavigation } from "@/lib/diagram-model";
import { DiagramWorkspace } from "./core/workspace";
import { DiagramView } from "./diagram-views";

export const diagramKinds = {
  "hierarchy": { label: "Hierarchy", icon: GitFork },
  "parallel-hierarchy": { label: "Parallel hierarchy", icon: GitBranch },
  "relation-graph": { label: "Relationship graph", icon: Network },
  "organization-map": { label: "Organization", icon: Layers3 },
  "anatomy": { label: "Anatomy", icon: PanelsTopLeft },
  "composition": { label: "Composition", icon: Braces },
  "pipeline": { label: "Pipeline", icon: Workflow },
  "matrix": { label: "Matrix", icon: Table2 },
  "coordinate-map": { label:"Coordinate mapping", icon:ArrowLeftRight },
  "declaration-map": { label:"Declaration anatomy", icon:Braces },
  "dispatch-resolution": { label:"Dispatch resolution", icon:GitFork },
  "authority-boundary": { label:"Authority boundary", icon:Layers3 },
  "derivation": { label:"Evidence derivation", icon:GitBranch },
  "evaluation-phases": { label:"Evaluation phases", icon:Workflow },
  "storage-graph": { label:"Storage graph", icon:Network },
  "sequence": { label: "Sequence", icon: ArrowLeftRight },
  "state-machine": { label: "State machine", icon: Route },
  "type-lattice": { label: "Type lattice", icon: Diamond },
  "structural-lanes": { label: "Structural lanes", icon: ListOrdered },
} satisfies Record<DiagramModel["kind"], {label:string; icon: typeof ListTree}>;

const scopes: Record<DiagramModel["scope"],string> = {
  specification: "Specification",
  "source-backed": "Source-backed",
  illustrative: "Illustrative",
  editorial: "Editorial",
};

function DiagramHeading({ model, id }: { model: DiagramModel; id?: string }) {
  const kind = diagramKinds[model.kind];
  const Icon = kind.icon;
  return <div className="doc-diagram-heading">
    <span className="doc-diagram-symbol" aria-hidden="true"><Icon size={19} strokeWidth={1.6}/></span>
    <div><span className="doc-diagram-eyebrow">{kind.label}</span><strong id={id}>{model.title}</strong></div>
  </div>;
}

export function DocumentDiagram({ model, asset, modelPath, sourcePages, navigation, sourceModules=[], generated=false, cataloguePreview=false, alt }: { model: DiagramModel; asset?: string; modelPath?: string; sourcePages: string[]; navigation:DiagramNavigation[]; sourceModules?:string[]; generated?:boolean; cataloguePreview?:boolean; alt?: string }) {
  const id=useId();
  const [open,setOpen]=useState(false);
  const kind = diagramKinds[model.kind];
  const Icon=kind.icon;
  return <figure id={"diagram-"+model.id} className="doc-diagram" data-diagram-kind={model.kind} data-diagram-id={model.id} aria-labelledby={id+"-title"} aria-describedby={id+"-description"}>
    <header className="doc-diagram-header">
      <DiagramHeading model={model} id={id+"-title"}/>
      <div className="doc-diagram-actions">
        {!generated&&!cataloguePreview&&modelPath&&<Link href={"/diagrams?id="+encodeURIComponent(model.id)} title="Open in diagram catalogue" aria-label="Open in diagram catalogue"><Link2 size={16}/></Link>}
        {modelPath&&<a href={bookUrl(modelPath)} title="View diagram model" aria-label="View diagram model"><Braces size={16}/></a>}
        {asset&&<a href={asset} download={model.id+".svg"} title="Export portable SVG" aria-label="Export portable SVG"><Download size={16}/></a>}
        <Dialog.Root open={open} onOpenChange={setOpen}>
          <Dialog.Trigger asChild><button title="Expand diagram" aria-label="Expand diagram"><Maximize2 size={16}/></button></Dialog.Trigger>
          <Dialog.Portal><Dialog.Overlay className="doc-diagram-overlay"/><Dialog.Content className="doc-diagram-dialog" data-diagram-kind={model.kind}>
            <header className="doc-diagram-header">
              <div className="doc-diagram-heading"><span className="doc-diagram-symbol" aria-hidden="true"><Icon size={19}/></span><div><span className="doc-diagram-eyebrow">{kind.label} · {generated?"Lexical source projection":scopes[model.scope]}</span><Dialog.Title>{model.title}</Dialog.Title></div></div>
              <Dialog.Close asChild><button aria-label="Close expanded diagram" title="Close expanded diagram"><X size={20}/></button></Dialog.Close>
            </header>
            <DiagramWorkspace model={model} sourcePages={sourcePages} sourceModules={sourceModules} navigation={navigation} expanded label="Expanded diagram content"><DiagramView model={model}/></DiagramWorkspace>
            <Dialog.Description className="doc-diagram-dialog-caption">{model.description}</Dialog.Description>
          </Dialog.Content></Dialog.Portal>
        </Dialog.Root>
      </div>
    </header>
    <DiagramWorkspace model={model} sourcePages={sourcePages} sourceModules={sourceModules} navigation={navigation} label={alt||model.title}><DiagramView model={model}/></DiagramWorkspace>
    <figcaption id={id+"-description"}>
      <span className="doc-diagram-description">{model.description}</span>
      <div className="doc-diagram-meta"><span className="doc-diagram-scope"><span aria-hidden="true"/>{generated?"Lexical source projection":scopes[model.scope]}</span>
        <details className="doc-diagram-sources"><summary>Sources <span>{model.sources.length}</span></summary><div>{model.sources.map(source=>(sourcePages.includes(source)||sourceModules.includes(source))?<Link key={source} href={sourceModules.includes(source)?sourceUrl(source):bookUrl(source)}>{source}<ArrowUpRight size={12} aria-hidden="true"/></Link>:<span key={source}>{source}</span>)}</div></details>
      </div>
    </figcaption>
  </figure>;
}
