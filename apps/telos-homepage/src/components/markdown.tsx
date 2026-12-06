"use client";
import {useMemo} from "react";
import {documentHeadings} from "@/lib/document-headings";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import Link from "next/link";
import {DocumentDiagram} from "./diagrams/document-diagram";
import {CodeView} from "./code-view";
import {ObjectInspector} from "./object-inspector";
import {ExternalLink} from "lucide-react";
import {bookUrl,headingId,type DocPage} from "@/lib/model";


function textOf(children:React.ReactNode):string{
 if(typeof children==="string"||typeof children==="number")return String(children);
 if(Array.isArray(children))return children.map(textOf).join("");
 if(children&&typeof children==="object"&&"props" in children)return textOf((children.props as {children?:React.ReactNode}).children);
 return "";
}
function CodeBlock({children}: {children:React.ReactNode}){
 const code=textOf(children);const el=children as {props?:{className?:string}};const language=el?.props?.className?.replace("language-","")||"text";
 return <CodeView code={code} language={language} numbered={code.split("\n").length>5}/>;
}
export function Markdown({page}:{page:DocPage}){
 const headings=useMemo(()=>page.kind==="markdown"?documentHeadings(page.body):[],[page.kind,page.body]);
 const anchor=(line:number|undefined,children:React.ReactNode)=>headings.find(h=>h.line===line)?.id||headingId(textOf(children));
 if(page.kind==="source")return <div className="prose"><h1>{page.title}</h1><p className="source-path">{page.id}</p><CodeView code={page.body} language={page.id.split(".").at(-1)} numbered anchored/></div>;
 return <div className="prose"><ReactMarkdown remarkPlugins={[remarkGfm]} components={{
 a({href,children}){if(!href)return <span>{children}</span>;const target=page.links[href];if(target?.kind==="page"&&target.id)return <Link href={bookUrl(target.id,target.anchor)}>{children}</Link>;if(target?.kind==="asset")return <a href={"/generated/"+target.path}>{children}</a>;if(href.startsWith("#"))return <a href={href}>{children}</a>;if(/^https?:\/\//.test(href))return <a href={href} target="_blank" rel="noreferrer">{children}<ExternalLink className="inline-link-icon" size={12}/></a>;return <span className="unavailable-link" title="Not projected into the site snapshot">{children}</span>},
 p({node,children}){const only=node?.children.filter(n=>n.type!=="text"||n.value.trim());const image=only?.length===1&&only[0].type==="element"&&only[0].tagName==="img"?only[0]:undefined;const src=image?.properties?.src;if(typeof src==="string"&&(page.links[src]?.diagram||page.links[src]?.inspector))return <>{children}</>;return <p>{children}</p>},
 img({src,alt}){const t=typeof src==="string"?page.links[src]:undefined;if(t?.kind==="asset"&&t.inspector)return <ObjectInspector model={t.inspector} asset={"/generated/"+t.path}/>;if(t?.kind==="asset"&&t.diagram&&t.modelPath)return <DocumentDiagram model={t.diagram} asset={"/generated/"+t.path} modelPath={t.modelPath} sourcePages={t.sourcePages??[]} navigation={t.diagramNavigation??[]} alt={alt||undefined}/>;return t?.kind==="asset"?<span className="semantic-figure" role="group"><img src={"/generated/"+t.path} alt={alt||""}/>{alt&&<span className="semantic-caption">{alt}</span>}</span>:<span>{alt}</span>},
 h1({children,node}){return <h1 id={anchor(node?.position?.start.line,children)}>{children}</h1>},
 h2({children,node}){return <h2 id={anchor(node?.position?.start.line,children)}>{children}</h2>},
 h3({children,node}){return <h3 id={anchor(node?.position?.start.line,children)}>{children}</h3>},
 h4({children,node}){return <h4 id={anchor(node?.position?.start.line,children)}>{children}</h4>},
 h5({children,node}){return <h5 id={anchor(node?.position?.start.line,children)}>{children}</h5>},
 h6({children,node}){return <h6 id={anchor(node?.position?.start.line,children)}>{children}</h6>},
 pre({children}){return <CodeBlock>{children}</CodeBlock>},
 table({children}){return <div className="table-scroll"><table>{children}</table></div>}
 }}>{page.body}</ReactMarkdown></div>
}
