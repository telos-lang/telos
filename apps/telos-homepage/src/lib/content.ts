import "server-only";import {readFileSync,statSync} from "node:fs";import {join} from "node:path";import type {Snapshot} from "./model";
const path=join(process.cwd(),".generated/book.json");
let snapshot:Snapshot|undefined,stamp=-1;
export function getContent(){
 const next=statSync(path).mtimeMs;
 if(!snapshot||stamp!==next){snapshot=JSON.parse(readFileSync(path,"utf8")) as Snapshot;stamp=next;}
 return snapshot;
}
export function navData(){const s=getContent();const ids=new Set([...s.book,...s.spec]);return s.pages.filter(p=>ids.has(p.id)).map(p=>({id:p.id,title:p.title,excerpt:p.body.slice(0,1200)}));}
