import {useId} from "react";
import {documentRelationStyle} from "@/lib/semantic-graph/relations";
import {RelationMarker} from "../semantic-graph/relation-markers";
import { relationLabels, type DiagramCard, type DiagramRelation } from "@/lib/diagram-model";

export { SemanticNode as SemanticCard } from "./primitives/semantic";

export function Relation({ kind, direction = "right", label }: { kind: DiagramRelation; direction?: "up" | "down" | "right" | "left"; label?: string }) {
  const vertical = direction === "up" || direction === "down";
  const reverse = direction === "up" || direction === "left";
  const style=documentRelationStyle(kind);
  const marker="doc-inline-"+useId().replace(/[^a-zA-Z0-9_-]/g,"");
  return <div className="doc-diagram-relation" data-relation={kind} data-direction={direction} data-head={style.head} style={{color:style.color}}>
    <svg aria-hidden="true" viewBox={vertical ? "0 0 24 38" : "0 0 64 24"} preserveAspectRatio="none">
      {style.head!=="none"&&<RelationMarker id={marker} style={style} background="var(--diagram-canvas)"/>}
      <g transform={reverse?(vertical?"rotate(180 12 19)":"rotate(180 32 12)"):undefined}>
        <path d={vertical?"M12 0V36":"M0 12H62"} fill="none" stroke="currentColor" strokeWidth="1.5" strokeDasharray={style.dash} markerEnd={style.head==="none"?undefined:"url(#"+marker+")"}/>
      </g>
    </svg>
    <span>{label ?? relationLabels[kind]}</span>
  </div>;
}
