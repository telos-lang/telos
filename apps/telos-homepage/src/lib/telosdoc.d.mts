import type {CodeToken} from "./telos-highlight.mjs";
export type TelosDocTag={kind:string;authored:string;subject:string;body:string;line:number};
export type TelosDocBlock={start:number;end:number;marker:string;indent:number;prose:string;tags:TelosDocTag[]};
export const directiveOrder:string[];
export function parseTelosDoc(text:string):{prose:string;tags:TelosDocTag[]};
export function documentationBlocks(rows:CodeToken[][]):TelosDocBlock[];
export function remarkSemanticReferences(): (tree:any,file:any)=>void;
