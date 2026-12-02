"use client";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import {BookOpenText,Link2,ExternalLink,CodeXml} from "lucide-react";
import {directiveOrder,remarkSemanticReferences,type TelosDocBlock} from "@/lib/telosdoc.mjs";
import {tokenLines} from "@/lib/telos-highlight.mjs";
import type {ReactNode} from "react";

const sections:Record<string,string>={typeparam:"Type parameters",param:"Parameters",returns:"Returns",raises:"Raises",see:"See also"};

function textOf(node:ReactNode):string{
 if(typeof node==="string"||typeof node==="number")return String(node);
 if(Array.isArray(node))return node.map(textOf).join("");
 if(node&&typeof node==="object"&&"props" in node)return textOf((node.props as {children?:ReactNode}).children);
 return "";
}

export function DocMarkdown({text}:{text:string}){
 return <ReactMarkdown remarkPlugins={[remarkGfm,remarkSemanticReferences]} skipHtml components={{
  a({href,children}){return href&&/^(https?:\/\/|mailto:)/i.test(href)?<a href={href} target="_blank" rel="noopener noreferrer">{children}<ExternalLink size={11} aria-hidden="true"/></a>:<span className="telosdoc-unresolved">{children}</span>},
  img({alt}){return <span className="telosdoc-unresolved">[Image: {alt||"documentation image"}]</span>},
  code({className,children}){return className?.includes("telosdoc-semantic-ref")?<code className="telosdoc-ref" title="Semantic reference; compiler resolution not available"><Link2 size={12} aria-hidden="true"/>{children}</code>:<code className={className}>{children}</code>},
  pre({children}){
   const el=children as {props?:{className?:string}};
   const lang=el?.props?.className||"";
   const code=textOf(children).replace(/\n$/,"");
   return <pre className="telosdoc-example"><code>{tokenLines(code,lang==="language-telos").map((row,i)=><span key={i} className="telosdoc-example-line">{i>0?"\n":null}{row.map((t,j)=><span key={j} className={"tok-"+t.role}>{t.text}</span>)}</span>)}</code></pre>
  },
  table({children}){return <div className="telosdoc-table-wrap"><table>{children}</table></div>}
 }}>{text}</ReactMarkdown>
}

export function TelosDocView({block,numbered,anchored,selectedLine,onRaw}:{block:TelosDocBlock;numbered:boolean;anchored:boolean;selectedLine?:number;onRaw:()=>void}){
 const selected=selectedLine!==undefined&&selectedLine>=block.start&&selectedLine<=block.end;
 const isModule=block.marker==="//!";
 const tagLines=new Set(block.tags.map(t=>block.start+t.line-1));
 const anchor=(line:number)=>anchored&&line!==block.start?"L"+line:undefined;
 return <div className={"telosdoc-row "+(selected?"telosdoc-selected":"")} id={anchored?"L"+block.start:undefined}>
  {numbered&&<div className="telosdoc-gutter">
   {anchored?<a href={"#L"+block.start} title={"Documentation lines "+block.start+"–"+block.end}>{block.start}</a>:<span>{block.start}</span>}
   <BookOpenText size={13} strokeWidth={1.7} aria-hidden="true"/>
  </div>}
  <span className="telosdoc-indent" aria-hidden="true" style={{width:"calc(var(--code-text-inset) + "+block.indent+"ch)"}}/>
  <section className={"telosdoc-card"+(isModule?" telosdoc-module":"")+(block.tags.length?" has-tags":"")} aria-label={isModule?"Module documentation":"Documentation comment"}>
   {anchored&&Array.from({length:block.end-block.start},(_,i)=>block.start+i+1).filter(line=>!tagLines.has(line)).map(line=><span className="telosdoc-line-anchor" key={line} id={anchor(line)}/>)}
   {isModule&&<header className="telosdoc-header"><BookOpenText size={14} strokeWidth={1.7}/><span>Module documentation</span></header>}
   <button type="button" onClick={onRaw} className="telosdoc-raw-button" title="Show raw documentation comments" aria-label="Show raw documentation comments"><CodeXml size={15} strokeWidth={1.7}/></button>
   {block.prose&&<div className="telosdoc-prose"><DocMarkdown text={block.prose}/></div>}
   {block.tags.length>0&&<div className="telosdoc-details">
    {directiveOrder.map(kind=>{
     const tags=block.tags.filter(t=>t.kind===kind);
     if(!tags.length)return null;
     const hasSubjects=tags.some(t=>!!t.subject);
     const Group=hasSubjects?"dl":"div";
     const Description=hasSubjects?"dd":"div";
     return <section key={kind} className={"telosdoc-section telosdoc-"+kind}>
      <h4>{sections[kind]}</h4>
      <Group className={hasSubjects?"with-subjects":"without-subjects"}>
       {tags.map((tag,i)=><div key={i} id={anchor(block.start+tag.line-1)} className={"telosdoc-tag "+(tag.subject?"has-subject":"")} title={tag.authored===tag.kind?undefined:"Legacy @"+tag.authored}>
        {hasSubjects&&<dt>{tag.subject?<DocMarkdown text={tag.subject.startsWith("[")||tag.subject.startsWith("`")?tag.subject:"`"+tag.subject+"`"}/>:null}</dt>}
        <Description className="telosdoc-description"><DocMarkdown text={tag.body}/></Description>
       </div>)}
      </Group>
     </section>
    })}
   </div>}
  </section>
 </div>
}
