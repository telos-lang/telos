import type {SourceModule} from "./source-model";
import type {DiagramModel} from "./diagram-model";
export type SourceDiagram={owner:string;ownerLine:number;name:string;kind:string;part:number;totalParts:number;memberCount:number;model:Extract<DiagramModel,{kind:"declaration-map"}>};
export function projectSourceDiagrams(module:SourceModule):{diagrams:SourceDiagram[];skipped:{entry:string;reason:string}[]};
