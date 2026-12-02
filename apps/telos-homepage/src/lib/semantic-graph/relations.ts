export type RelationHead="triangle"|"chevron"|"filled"|"class-object"|"membership"|"application"|"double-chevron"|"alias"|"none";
export type RelationStyle={color:string;label:string;head:RelationHead;dash?:string};
export const ATLAS_RELATIONS:Record<string,RelationStyle> = {
  inherits:{color:"var(--edge-inherits)",label:"Inherits",head:"triangle"},
  subtype:{color:"var(--edge-subtype)",label:"Subtype <: ",head:"chevron"},
  bottom:{color:"var(--edge-bottom)",label:"Bottom bound",head:"chevron",dash:"1 5"},
  "class-value":{color:"var(--edge-class-value)",label:"Class value ∈",head:"membership",dash:"1 4"},
  "application-of":{color:"var(--edge-application-of)",label:"Application of",head:"application",dash:"6 4"},
  "class-of":{color:"var(--edge-class-of)",label:"Class of",head:"class-object",dash:"8 3 1 3"},
  conforms:{color:"var(--edge-conforms)",label:"Conforms",head:"triangle",dash:"6 4"},
  requires:{color:"var(--edge-requires)",label:"Requires",head:"chevron",dash:"9 5"},
  blanket:{color:"var(--edge-blanket)",label:"Blanket evidence",head:"double-chevron",dash:"3 3"},
  "alias-of":{color:"var(--edge-alias-of)",label:"Alias of",head:"alias",dash:"8 3 1 3"},
  "value-of":{color:"var(--edge-class-value)",label:"Value of",head:"membership",dash:"6 2 1 2"},
  contract:{color:"var(--edge-requires)",label:"Contract relation",head:"chevron",dash:"4 3 1 3"},
  deferred:{color:"var(--edge-bottom)",label:"Deferred witness",head:"double-chevron",dash:"1 5"}
};


// Documentation vocabulary is kept stable on disk. Only presentation aliases
// are mapped; no new edges or semantic conclusions are inferred.
export const DOCUMENT_RELATIONS={
 superclass:"inherits", "class-of":"class-of", conformance:"conforms",
 subtype:"subtype", dependency:"requires"
} as const;
export type DocumentRelation="superclass"|"class-of"|"conformance"|"subtype"|"equality"|"forwarding"|"dependency"|"invocation";
export function documentRelationStyle(kind:DocumentRelation):RelationStyle{
 const mapped=DOCUMENT_RELATIONS[kind as keyof typeof DOCUMENT_RELATIONS];
 if(mapped)return ATLAS_RELATIONS[mapped];
 switch(kind){
  case "equality":return {color:"var(--diagram-data)",label:"==",head:"none"};
  case "forwarding":return {color:"var(--diagram-callable)",label:"forward",head:"double-chevron",dash:"6 4"};
  case "invocation":return {color:"var(--diagram-neutral)",label:"call",head:"filled"};
  default:throw Error("Unknown document relationship "+kind);
 }
}
