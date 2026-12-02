import type {DiagramRankedNode,DiagramEdge,MachineState,MachineTransition} from "@/lib/diagram-model";

// Stable barycentric sweeps preserve author-supplied ranks while reducing crossings.
export function orderedRanks(nodes:DiagramRankedNode[],edges:DiagramEdge[]){
 const levels=Array.from({length:Math.max(...nodes.map(n=>n.rank))+1},(_,rank)=>nodes.filter(n=>n.rank===rank));
 const neighbors=new Map(nodes.map(n=>[n.id,edges.flatMap(e=>e.from===n.id?[e.to]:e.to===n.id?[e.from]:[])]));
 const reorder=(rank:number,peer:number)=>{
  const order=new Map(levels[peer].map((n,i)=>[n.id,i]));
  const score=(n:DiagramRankedNode,i:number)=>{const positions=neighbors.get(n.id)!.filter(id=>order.has(id)).map(id=>order.get(id)!);return positions.length?positions.reduce((a,b)=>a+b,0)/positions.length:i};
  levels[rank]=levels[rank].map((n,i)=>({n,i,score:score(n,i)})).sort((a,b)=>a.score-b.score||a.i-b.i).map(x=>x.n);
 };
 for(let i=0;i<3;i++){for(let r=1;r<levels.length;r++)reorder(r,r-1);for(let r=levels.length-2;r>=0;r--)reorder(r,r+1);}
 return levels;
}
export {traceEdges} from "../../../lib/semantic-graph/traversal.ts";
export function stateRanks(states:MachineState[],initial:string,edges:MachineTransition[]){
 const ranks=new Map<string,number>([[initial,0]]),queue=[initial];
 while(queue.length){const from=queue.shift()!;for(const edge of edges.filter(e=>e.from===from)){if(!ranks.has(edge.to)){ranks.set(edge.to,ranks.get(from)!+1);queue.push(edge.to)}}}
 return Array.from({length:Math.max(...ranks.values())+1},(_,rank)=>states.filter(s=>ranks.get(s.id)===rank));
}
export function roundedOrthogonal(a:{x:number;y:number},b:{x:number;y:number},mid:number){
 const dx=b.x-a.x,dy=b.y-a.y;
 if(Math.abs(dx)<8)return "M"+a.x+" "+a.y+" L"+b.x+" "+b.y;
 const radius=Math.min(9,Math.abs(dx)/2,Math.abs(mid-a.y)/2,Math.abs(b.y-mid)/2),sx=Math.sign(dx),sy=Math.sign(dy);
 return "M"+a.x+" "+a.y+" V"+(mid-sy*radius)+" Q"+a.x+" "+mid+" "+(a.x+sx*radius)+" "+mid+" H"+(b.x-sx*radius)+" Q"+b.x+" "+mid+" "+b.x+" "+(mid+sy*radius)+" V"+b.y;
}
