import "server-only";
import {readFileSync,statSync} from "node:fs";
import {join} from "node:path";
import type {SourceCatalog} from "./source-model";
import type {Atlas} from "./model";
import {createSourceNavigation} from "./source-navigation.mjs";
import {rankSourceSearch} from "./source-search.mjs";

const path=join(process.cwd(),".generated/source.json");
let snapshot:SourceCatalog|undefined;
let stamp=-1;
export function getSources(){
 const next=statSync(path).mtimeMs;
 if(!snapshot||stamp!==next){snapshot=JSON.parse(readFileSync(path,"utf8")) as SourceCatalog;stamp=next;}
 return snapshot;
}
const bookPath=join(process.cwd(),".generated/book.json");
let atlasSnapshot:Atlas|undefined,atlasStamp=-1;
function getAtlas(){
 try{const next=statSync(bookPath).mtimeMs;if(!atlasSnapshot||atlasStamp!==next){atlasSnapshot=(JSON.parse(readFileSync(bookPath,"utf8")) as {atlas:Atlas}).atlas;atlasStamp=next}}catch{atlasSnapshot=undefined;atlasStamp=-1}
 return atlasSnapshot;
}
let indexedCatalog:SourceCatalog|undefined,indexedAtlas:Atlas|undefined;
let navigation:ReturnType<typeof createSourceNavigation>|undefined;
function index(catalog:SourceCatalog){
 const atlas=getAtlas();
 if(indexedCatalog!==catalog||indexedAtlas!==atlas){indexedCatalog=catalog;indexedAtlas=atlas;navigation=createSourceNavigation(catalog,atlas)}
 return navigation!;
}
export function getSourceNavigation(catalog:SourceCatalog,id:string){return index(catalog).navigationFor(id)}
export function getSourceSearch(catalog:SourceCatalog,mode:"symbols"|"files",query:string,active:string){
 return rankSourceSearch(index(catalog).searchCatalogue(mode),query,active,mode);
}

export function getSourceOutline(catalog:SourceCatalog,id:string){return index(catalog).outlineFor(id)}

let navSnapshot:SourceCatalog|undefined;
let navModules:import("./source-model").ModuleNav[]=[];
export function getSourceModuleNav(catalog:SourceCatalog){
 if(navSnapshot!==catalog){
  navModules=catalog.modules.map(({body,...m})=>({...m,outline:index(catalog).outlineFor(m.id).filter(e=>!e.parent&&!["import","export","expose"].includes(e.kind))}));
  navSnapshot=catalog;
 }
 return navModules;
}

