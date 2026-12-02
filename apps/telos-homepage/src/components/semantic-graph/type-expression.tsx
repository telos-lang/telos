import {highlightTelos} from "@/lib/telos-highlight.mjs";
export function TypeExpression({value}:{value:string}){
 return <span className="doc-type-expression">{highlightTelos(value).map((token,i)=><span className={"tok-"+token.role} key={i}>{token.text}</span>)}</span>;
}
