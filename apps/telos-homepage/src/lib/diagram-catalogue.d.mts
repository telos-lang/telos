import type {Snapshot} from "./model";
import type {DiagramModel,DiagramNavigation} from "./diagram-model";
export type DiagramCatalogueEntry={id:string;model:DiagramModel;asset:string;modelPath:string;sourcePages:string[];navigation:DiagramNavigation[];placements:{id:string;title:string}[]};
export function diagramCatalogue(snapshot:Snapshot):DiagramCatalogueEntry[];
export function relatedDiagrams(entry:DiagramCatalogueEntry,entries:DiagramCatalogueEntry[]):{id:string;title:string;sharedSources:string[];sharedAtlas:string[]}[];
export function searchDiagrams(entries:DiagramCatalogueEntry[],query:string,kind?:string,scope?:string):DiagramCatalogueEntry[];
