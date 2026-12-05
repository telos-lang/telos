import type {SourceSearchItem} from "@/lib/source-model";
import {Signature} from "./symbol-navigation";
import {selectorLabel} from "@/lib/source-selectors.mjs";
import {NamespaceLabel} from "./declaration-label";
import {DeclarationIcon} from "@/components/declaration-icon";
import {DocMarkdown} from "@/components/telosdoc-view";
export function FilePreview({item}:{item:SourceSearchItem}){
 return <>
  <div className="symbol-heading"><DeclarationIcon kind={item.moduleId.endsWith("/.telos")?"inner-package":"module"} large/><div className="symbol-title"><strong><NamespaceLabel name={item.name} kind="file"/></strong><span><NamespaceLabel name={item.moduleName}/> · {item.lineCount} lines</span></div></div>
  {item.doc?.prose&&<div className="symbol-doc"><DocMarkdown text={item.doc.prose}/></div>}
  {!!item.outline?.length&&<div className="navigator-file-outline"><h4>Declarations</h4>{item.outline.map((e,i)=><div key={i}><DeclarationIcon kind={e.kind} name={e.name} selectorKind={e.selectorKind} isAttribute={e.isAttribute} dataForm={e.dataForm}/><span title={selectorLabel(e,true,true)}>{selectorLabel(e)}</span><small>{e.line}</small></div>)}</div>}
  {item.preview&&<div className="navigator-file-preview"><h4>Source preview</h4><Signature signature={item.preview}/></div>}
 </>;
}
