export type SourceSelector={isAttribute?:boolean;dataForm?:"product"|"sum";selector?:string;typedSelector?:string;qualifiedSelector?:string;canonicalSelector?:string;selectorKind?:string;selectorSignature?:string};
export type SourceEntry=SourceSelector & {id:string;kind:string;name:string;line:number;column?:number;signature:string;parent:string|null;hierarchy?:SourceHierarchy;selectorFamily?:SourceSelectorFamily;conformances?:SourceConformance[]};
export type SourceModule={id:string;package:string;path:string[];name:string;index:boolean;body:string;outline:SourceEntry[];lineCount:number};
export type SourcePackage={id:string;name:string;namespace:string;version:string;status:"preview"|"ready";moduleCount:number};
export type SourceCatalog={mode:"preview"|"published";packages:SourcePackage[];modules:SourceModule[]};
export type ModuleNav=Omit<SourceModule,"body">;
export const sourceUrl=(id:string,line?:number|string)=>"/source/"+id.split("/").map(encodeURIComponent).join("/")+(line?"#"+(typeof line==="number"?"L"+line:encodeURIComponent(line)):"");

export type SourceHierarchyStep={label:string;id?:string;moduleId?:string;line?:number;kind:string;dataForm?:"product"|"sum";role:"instance"|"metaclass"|"tower"|"trait"};
export type SourceHierarchy={instance:SourceHierarchyStep[];metaclass:SourceHierarchyStep[];parallel:number;complete:boolean};
export type SourceSelectorRoute={id:string;moduleId:string;moduleName:string;name:string;kind:string;line:number;column?:number;selector:string;typedSelector?:string;qualifiedSelector?:string;selectorKind?:string;signature:string;owner?:string};
export type SourceSelectorFamily={base:string;side:"instance"|"class"|"module";routes:SourceSelectorRoute[]};
export type SourceConformance={id:string;moduleId:string;moduleName:string;line:number;signature:string;trait:SourceHierarchyStep};
export type SourceTypeGraphNode={id:string;label:string;kind:string;dataForm?:"product"|"sum";group?:string;moduleId?:string;line?:number;source?:string;selected?:boolean};
export type SourceTypeGraphEdge={from:string;to:string;kind:"inherits"|"subtype"|"bottom";label?:string;source?:string};
export type SourceTypeGraph={selected:string;upper:SourceTypeGraphNode[];lower:SourceTypeGraphNode[];nodes:SourceTypeGraphNode[];edges:SourceTypeGraphEdge[];hiddenUpper:number;hiddenLower:number};
export type SourceTarget=SourceSelector & {id:string;moduleId:string;moduleName:string;name:string;kind:string;line:number;column?:number;signature:string;owner?:string;ownerKind?:string;ownerDataForm?:"product"|"sum";hierarchy?:SourceHierarchy;selectorFamily?:SourceSelectorFamily;conformances?:SourceConformance[];typeGraph?:SourceTypeGraph;doc?:{prose:string;tags:{kind:string;subject:string;body:string}[]}};
export type SourceNavigation={links:Record<string,string[]>;targets:Record<string,SourceTarget>};

export type SourceSearchItem=SourceTarget & {lineCount?:number;preview?:string;outline?:(SourceSelector & {name:string;kind:string;line:number})[]};
export type SourceSearchResult={total:number;items:SourceSearchItem[]};
