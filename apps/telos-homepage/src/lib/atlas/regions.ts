import type {AtlasNode} from "../model";

export const UNIFIED_TOWER = "Unified tower";

// A connected introduction to the nominal hierarchy, class objects, proper
// types and trait evidence. Specialist layers remain independently selectable.
export const DEFAULT_ATLAS_LAYERS = [
  "Nominal tower",
  "Metaclass chains",
  "Type forms",
  "Type lattice",
  "Capabilities",
] as const;

export function initialAtlasLayers(nodes:readonly AtlasNode[],initialFocus?:string):Set<string>{
  const available=new Set(nodes.map(n=>n.group));
  const selected=new Set<string>(DEFAULT_ATLAS_LAYERS.filter(group=>available.has(group)));
  const focused=nodes.find(n=>n.id===initialFocus);
  if(focused)selected.add(focused.group);
  return selected;
}

const unifiedGroups=new Set(["Nominal tower","Metaclass chains","Type forms","Type lattice"]);

// The unified-tower projection is a finite selection of the nominal tower and proper-type
// lattice. Unapplied type families, traits and Dynamic are intentionally outside
// the proper-type projection; they remain available in their own views.
export function inAtlasRegion(node:AtlasNode, region:string):boolean {
  if(region==="all")return true;
  if(region===UNIFIED_TOWER)return unifiedGroups.has(node.group)&&node.kind!=="type-family";
  if(region==="Type forms")return node.group==="Type forms"||node.group==="Type lattice";
  if(region==="Type lattice")return node.group==="Type lattice"||(node.group==="Type forms"&&node.kind==="type")||node.id==="any"||node.id==="object"||node.id==="value"||node.id==="int"||node.id==="string"||node.id==="data"||node.id==="number";
  return node.group===region;
}
