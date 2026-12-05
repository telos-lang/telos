import type {SourceSearchItem} from "../source-model";
export const modes=["all","documents","symbols","modules","files","actions"] as const;
export type SearchMode=typeof modes[number];
export type Domain=Exclude<SearchMode,"all">;
export type Base={id:string;title:string;subtitle:string;score:number};
export type DocumentResult=Base & {domain:"documents";href:string;excerpt:string;headingPath:string[];pageId:string};
export type SourceResult=Base & {domain:"symbols"|"files";href:string;target:SourceSearchItem};
export type ModuleResult=Base & {domain:"modules";href:string;packageName:string;children:string[];lineCount:number;kind:"package"|"module"|"namespace"};
export type ActionResult=Base & {domain:"actions";actionId:string;description:string};
export type SearchResult=DocumentResult|SourceResult|ModuleResult|ActionResult;
export type SearchGroup={domain:Domain;total:number;items:SearchResult[]};
export type SearchResponse={groups:SearchGroup[];unavailable:Domain[]};
export type SearchAction={id:string;title:string;description:string;keywords:string[];run:()=>void|Promise<void>};
export const labels:Record<SearchMode,string>={all:"All",documents:"Documents",symbols:"Symbols",modules:"Modules",files:"Files",actions:"Actions"};
export function parseQuery(raw:string,mode:SearchMode){
 const m=raw.match(/^\s*(doc:|sym:|mod:|file:|>)\s*/i);
 const prefix:Record<string,SearchMode>={"doc:":"documents","sym:":"symbols","mod:":"modules","file:":"files",">":"actions"};
 return {mode:m?prefix[m[1].toLowerCase()]:mode,query:m?raw.slice(m[0].length):raw};
}
export function fileQuery(raw:string){
 const m=raw.trim().match(/^(.*?):(\d+)$/);
 return {query:m?m[1]:raw,line:m?Math.max(1,Math.min(Number.MAX_SAFE_INTEGER,Number(m[2]))):undefined};
}
export function nameScore(query:string,value:string){
 const q=query.trim().toLowerCase(),v=value.toLowerCase();
 if(!q)return 1;
 if(v===q)return 100;
 if(v.startsWith(q))return 85;
 if(v.includes(q))return 65;
 const terms=q.split(/\s+/);
 if(terms.length>1&&terms.every(t=>v.includes(t)))return 55;
 const compact=(s:string)=>s.replace(/[^\p{L}\p{N}]/gu,"");
 const n=compact(q),h=compact(v);
 if(n&&h===n)return 95;
 if(n&&h.startsWith(n))return 80;
 if(!n)return 0;
 let at=-1;
 for(const c of n){at=h.indexOf(c,at+1);if(at<0)return 0;}
 return 25;
}
