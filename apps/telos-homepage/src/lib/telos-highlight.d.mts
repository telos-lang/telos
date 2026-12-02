export type CodeToken={text:string;role:string};
export function highlightTelos(source:string):CodeToken[];
export function tokenLines(source:string,enabled?:boolean):CodeToken[][];
