import type {SourceTarget} from "./source-model";
export function rankSourceSearch<T extends SourceTarget>(items:T[],query:string,activeModule?:string,mode?:"symbols"|"files",limit?:number):{total:number;items:T[]};
