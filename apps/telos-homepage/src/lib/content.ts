import "server-only";import {readFileSync} from "node:fs";import {join} from "node:path";import {cache} from "react";import type {Snapshot} from "./model";
export const getContent=cache(()=>JSON.parse(readFileSync(join(process.cwd(),".generated/book.json"),"utf8")) as Snapshot);
export function navData(){const s=getContent();const ids=new Set([...s.book,...s.spec]);return s.pages.filter(p=>ids.has(p.id)).map(p=>({id:p.id,title:p.title,excerpt:p.body.slice(0,1200)}));}
