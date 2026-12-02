/** The validated v1 documentation model, shared with visuals/tooling/render.py. */
export type DiagramTone = "class" | "metaclass" | "data" | "value" | "shape" | "trait" | "protocol" | "callable" | "static" | "neutral" | "family" | "method" | "evidence" | "object";
export type DiagramCard = { label: string; kind?: DiagramTone; detail?: string };
export type DiagramGroup = DiagramCard & { members: DiagramCard[] };
export type DiagramTree = DiagramCard & { id: string; children?: DiagramTree[] };
export type DiagramStage = DiagramCard & { input: string; output: string };
export type DiagramRelation = "superclass" | "class-of" | "conformance" | "subtype" | "equality" | "forwarding" | "dependency" | "invocation";
export type DiagramRankedNode = DiagramCard & { id: string; rank: number };
export type DiagramEdge = { from: string; to: string; kind: DiagramRelation };
export type DiagramCell = { label: string; status?: "neutral" | "selected" | "conditional" | "rejected" };
export type DiagramInput = { id: string; label: string; kind?: DiagramTone; members: string[] };
export type DiagramSourceLink = { element: string; path: string; line: number; text: string };
export type IdentifiedCard = DiagramCard & { id: string };
export type Coordinate = IdentifiedCard & { type: string };
export type Declaration = IdentifiedCard & { sections: { label: string; members: IdentifiedCard[] }[] };
export type TraceFragment = { kind: "alt" | "opt" | "loop" | "exception"; start: number; end: number; label: string; branches?:{label:string;start:number;end:number}[] };
export type DiagramNavigation = {element:string;kind:"atlas";target:string} | {element:string;kind:"api";bundle:string;package_id:string;symbol_id:string;identity_key:string;member_id?:string;anchor?:string};
type Envelope = { navigation?:DiagramNavigation[]; source_links?: DiagramSourceLink[]; version: 1; id: string; title: string; description: string; sources: string[]; scope: "specification" | "source-backed" | "illustrative" | "editorial" };
export type SequenceParticipant = DiagramCard & { id: string };
export type SequenceMessage = { from: string; to: string; label: string; kind: "call" | "return" | "signal" | "exception"; detail?: string };
export type MachineState = DiagramCard & { id: string; terminal?: boolean };
export type MachineTransition = { from: string; to: string; label: string; guard?: string; effect?: string };
export type Lane = { label: string; kind: "positional" | "keyed" | "replay"; cells: DiagramCard[] };
export type DiagramModel = Envelope & (
  | { kind:"coordinate-map"; body:{ source_label:string; target_label:string; source:Coordinate[]; target:Coordinate[]; mappings:{from:string;to:string;label?:string}[] } }
  | { kind:"declaration-map"; body:{ declarations:Declaration[] } }
  | { kind:"dispatch-resolution"; body:{ axes:{label:string;values:string[]}[]; cases:{id:string;label:string;args:string[];candidates:{id:string;status:"selected"|"applicable"|"excluded"|"ambiguous";reason:string}[]}[]; routes:IdentifiedCard[] } }
  | { kind:"authority-boundary"; body:{ boundaries:{id:string;label:string;detail?:string;members:IdentifiedCard[]}[]; grants:{from:string;to:string;label:string;status:"admitted"|"denied"|"conditional"}[] } }
  | { kind:"derivation"; body:{ premises:IdentifiedCard[]; rule:string; conclusion:IdentifiedCard; obligations?:string[] } }
  | { kind:"evaluation-phases"; body:{ phases:{label:string;steps:IdentifiedCard[]}[]; transfers:{from:string;to:string;label:string}[] } }
  | { kind:"storage-graph"; body:{ nodes:IdentifiedCard[]; references:{from:string;to:string;label:string}[] } }
  | { kind: "sequence"; body: { participants: SequenceParticipant[]; messages: SequenceMessage[]; activations?: {participant:string;start:number;end:number}[]; fragments?: TraceFragment[] } }
  | { kind: "state-machine"; body: { states: MachineState[]; initial: string; transitions: MachineTransition[] } }
  | { kind: "type-lattice"; body: { nodes: DiagramRankedNode[]; relations: DiagramEdge[] } }
  | { kind: "structural-lanes"; body: { lanes: Lane[] } }
  | { kind: "organization-map" | "anatomy"; body: { groups: DiagramGroup[] } }
  | { kind: "hierarchy"; body: { root: DiagramTree; edge_label: string } }
  | { kind: "parallel-hierarchy"; body: { left_label: string; right_label: string; pairs: { left: DiagramCard; right: DiagramCard }[]; vertical_relation: "superclass"; horizontal_relation: DiagramRelation; closure?: string[] } }
  | { kind: "relation-graph"; body: { nodes: DiagramRankedNode[]; relations: DiagramEdge[] } }
  | { kind: "pipeline"; body: { stages: DiagramStage[]; connections: { kind: "equal" | "mismatch" | "illustrative" }[] } }
  | { kind: "matrix"; body: { row_axis: string; column_axis: string; columns: string[]; rows: { label: string; cells: DiagramCell[] }[] } }
  | { kind: "composition"; body: { inputs: DiagramInput[]; result: { label: string; members: { from: string; label: string }[] } } }
);
export const relationLabels: Record<DiagramRelation, string> = {
  superclass: "is", "class-of": "class-of", conformance: "|=", subtype: "<:", equality: "==", forwarding: "forward", dependency: "requires", invocation: "call",
};
