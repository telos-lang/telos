import {declarationLabelTokens} from "@/lib/declaration-label.mjs";
import type {SourceEntry} from "@/lib/source-model";
import {declarationVisualKind} from "@/components/declaration-icon";

export function DeclarationLabel({entry,title}:{entry:SourceEntry;title?:string}){
 const visualKind=declarationVisualKind(entry.kind,entry.selectorKind,entry.isAttribute,entry.dataForm);
 return <span className="source-declaration-label" data-symbol-kind={entry.isAttribute?"attribute":entry.kind} data-declaration-kind={visualKind} title={title}>{declarationLabelTokens(entry).map((t,i)=><span key={i} className={"tok-"+t.role+(entry.selector&&t.text==="_"?" selector-placeholder":"")}>{t.text}</span>)}</span>;
}

// Package and module identifiers are paths, not expressions: hyphens in
// package names and path separators must not be interpreted as operators.
export function NamespaceLabel({name,kind="module"}:{name:string;kind?:"package"|"inner-package"|"module"|"file"}){
 return <span className={"source-namespace-label namespace-"+kind}>{name.split(/([./])/).filter(Boolean).map((part,i)=><span key={i} className={part==="."||part==="/"?"tok-punctuation":"namespace-identifier"}>{part}</span>)}</span>;
}
