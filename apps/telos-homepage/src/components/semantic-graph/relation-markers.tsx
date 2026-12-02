import {useId} from "react";
import {ATLAS_RELATIONS as RELATIONS,type RelationStyle,type RelationHead} from "@/lib/semantic-graph/relations";

// All glyphs point right in local coordinates; SVG markers orient them along
// the terminal tangent of the directed spline. Hollow heads mask the shaft.
export function RelationGlyph({head,color,background="var(--canvas)"}:{head:RelationHead;color:string;background?:string}){
 const props={stroke:color,strokeWidth:1.6,strokeLinecap:"round" as const,strokeLinejoin:"round" as const};
 const hollow=background;
 switch(head){
  case "none":return null;
  case "triangle":return <path d="M3 1 L14 6 L3 11 Z" fill={hollow} {...props}/>;
  case "chevron":return <path d="M7 1.5 L14 6 L7 10.5" fill="none" {...props}/>;
  case "filled":return <path d="M4 1.5 L14 6 L4 10.5 Z" fill={color} {...props}/>;
  case "class-object":return <><circle cx="3.5" cy="6" r="2.5" fill={color}/><path d="M8 2 L14 6 L8 10" fill="none" {...props}/></>;
  case "membership":return <><circle cx="3.5" cy="6" r="2.5" fill={hollow} {...props}/><path d="M8 2 L14 6 L8 10" fill="none" {...props}/></>;
  case "application":return <><rect x="1" y="3.5" width="5" height="5" rx=".8" fill={hollow} {...props}/><path d="M8 2 L14 6 L8 10" fill="none" {...props}/></>;
  case "double-chevron":return <path d="M1 2 L7 6 L1 10 M8 2 L14 6 L8 10" fill="none" {...props}/>;
  case "alias":return <path d="M1 3.5 H6 M1 8.5 H6 M8 2 L14 6 L8 10" fill="none" {...props}/>;
 }
}
export const fallbackRelation:RelationStyle={color:"var(--edge-bottom)",label:"Relationship",head:"chevron"};
export function useRelationMarkerId(){
 return "semantic-head-"+useId().replace(/[^a-zA-Z0-9_-]/g,"");
}
export function RelationMarker({id,style,background}:{id:string;style:RelationStyle;background?:string}){
 return <defs><marker id={id} data-relation-head={style.head} viewBox="0 0 16 12" markerWidth="16" markerHeight="12" refX="14.8" refY="6" markerUnits="userSpaceOnUse" orient="auto" overflow="visible"><RelationGlyph head={style.head} color={style.color} background={background}/></marker></defs>;
}
// The same head and stroke pattern as the canvas, not a separate icon vocabulary.
export function RelationSwatch({kind,reverse=false}:{kind:string;reverse?:boolean}){
 const style=RELATIONS[kind]??fallbackRelation;
 return <svg className="atlas-relation-swatch" data-relation-swatch={kind} viewBox="0 0 44 14" width="44" height="14" aria-hidden="true">
  <g transform={reverse?"translate(44 0) scale(-1 1)":undefined}>
   <path d="M1 7 H42" fill="none" stroke={style.color} strokeWidth="1.65" strokeLinecap="round" strokeDasharray={style.dash}/>
   <g transform="translate(28 1)"><RelationGlyph head={style.head} color={style.color}/></g>
  </g>
 </svg>;
}
