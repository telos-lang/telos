"use client";
import {useMemo,useState} from "react";
import {Copy,Check,BookOpenText,CodeXml} from "lucide-react";
import {Button} from "./ui/button";
import {tokenLines} from "@/lib/telos-highlight.mjs";
import {documentationBlocks} from "@/lib/telosdoc.mjs";
import {TelosDocView} from "./telosdoc-view";
import {SymbolNavigation,SymbolToken} from "./source/symbol-navigation";
import type {SourceNavigation} from "@/lib/source-model";

export function CodeView({code,language="telos",numbered=false,anchored=false,title,selectedLine,navigation,moduleId,toolbar=true,renderDocs:controlledRenderDocs,onRenderDocsChange}:{code:string;language?:string;numbered?:boolean;anchored?:boolean;title?:string;selectedLine?:number;navigation?:SourceNavigation;moduleId?:string;toolbar?:boolean;renderDocs?:boolean;onRenderDocsChange?:(value:boolean)=>void}){
 const [copied,setCopied]=useState(false);
 const [internalRenderDocs,setInternalRenderDocs]=useState(true);
 const renderDocs=controlledRenderDocs??internalRenderDocs;
 const setRenderDocs=(value:boolean|((current:boolean)=>boolean))=>{const next=typeof value==="function"?value(renderDocs):value;if(controlledRenderDocs===undefined)setInternalRenderDocs(next);onRenderDocsChange?.(next)};
 const isTelos=/^telos(?:\s|$|[-_])/.test(language);
 const rows=useMemo(()=>tokenLines(code,isTelos),[code,isTelos]);
 const docs=useMemo(()=>isTelos?documentationBlocks(rows):[],[rows,isTelos]);
 const segments=useMemo(()=>{
  const result:{start:number;end:number;doc?:typeof docs[number]}[]=[];
  let at=1;
  for(const doc of renderDocs?docs:[]){if(at<doc.start)result.push({start:at,end:doc.start-1});result.push({start:doc.start,end:doc.end,doc});at=doc.end+1}
  if(at<=rows.length)result.push({start:at,end:rows.length});
  return result;
 },[docs,renderDocs,rows.length]);
 const view=<div className={"code-block telos-code "+(anchored?"module-code":"")}>{toolbar&&<div className="code-toolbar"><span>{title||language}</span><div className="code-tools">{docs.length>0&&<Button variant="ghost" size="sm" aria-label={renderDocs?"Show raw documentation":"Render documentation"} aria-pressed={renderDocs} onClick={()=>setRenderDocs(v=>!v)}>{renderDocs?<BookOpenText/>:<CodeXml/>}<span>{renderDocs?"Docs":"Raw"}</span></Button>}<span className="code-line-count">{rows.length} lines</span><Button variant="ghost" size="sm" aria-label="Copy source" onClick={async()=>{try{await navigator.clipboard.writeText(code);setCopied(true);setTimeout(()=>setCopied(false),1200)}catch{setCopied(false)}}}>{copied?<Check/>:<Copy/>}{copied?"Copied":"Copy"}</Button></div></div>}
 <div className="code-content">{segments.map(s=>s.doc?<TelosDocView key={"doc"+s.start} block={s.doc} numbered={numbered} anchored={anchored} selectedLine={selectedLine} onRaw={()=>setRenderDocs(false)}/>:<pre key={"code"+s.start} className="code-segment"><code className={numbered?"numbered-code":undefined}>{rows.slice(s.start-1,s.end).map((row,j)=>{const line=s.start+j;return <span className={"code-line "+(selectedLine===line?"line-selected":"")} key={line} id={anchored?"L"+line:undefined}>{numbered&&(anchored?<a className="line-number" href={"#L"+line} aria-label={"Line "+line}>{line}</a>:<span className="line-number" aria-hidden="true">{line}</span>)}<span className="line-text">{row.map((t,k)=>{const token=<span className={"tok-"+t.role}>{t.text}</span>;const ids=navigation?.links[line+":"+k];return ids?.length&&navigation?<SymbolToken key={k} ids={ids} navigation={navigation} moduleId={moduleId} line={line} column={1+row.slice(0,k).reduce((n,x)=>n+x.text.length,0)}>{token}</SymbolToken>:<span key={k} className={"tok-"+t.role}>{t.text}</span>})}{!row.length?"\u200b":null}</span></span>})}</code></pre>)}</div></div>
 return navigation?<SymbolNavigation navigation={navigation} moduleId={moduleId}>{view}</SymbolNavigation>:view;
}
