export type InspectorEdge={id:string;label:string;target:string;role:string};
export type InspectorNode={kind:string;label:string;preview:string;children:InspectorEdge[];note?:string;source?:{path:string;line:number;text:string}};
export type InspectorModel={version:1;id:string;title:string;description:string;scope:string;root:string;sources:string[];nodes:Record<string,InspectorNode>};
