export type EndpointEdge={from:string;to:string};
export type TraceMode="direct"|"upstream"|"downstream"|"both";
// Directed traversals preserve input edge order and terminate on cycles.
export function traceEdges<E extends EndpointEdge>(edges:readonly E[],id:string,mode:TraceMode):E[]{
 if(mode==="direct")return edges.filter(e=>e.from===id||e.to===id);
 const visited=new Set<E>();
 for(const direction of mode==="both"?["upstream","downstream"]:[mode]){
  const seen=new Set([id]),queue=[id];
  const adjacency=new Map<string,E[]>();
  for(const edge of edges){const key=direction==="upstream"?edge.to:edge.from;const list=adjacency.get(key)??[];list.push(edge);adjacency.set(key,list);}
  for(let i=0;i<queue.length;i++){
   for(const edge of adjacency.get(queue[i])??[]){
    visited.add(edge);
    const peer=direction==="upstream"?edge.from:edge.to;
    if(!seen.has(peer)){seen.add(peer);queue.push(peer);}
   }
  }
 }
 return edges.filter(e=>visited.has(e));
}
// Exactly N undirected hops, unlike an in-place sweep whose result depends on edge order.
export function neighbourhood(edges:readonly EndpointEdge[],anchor:string|null,depth:number):Set<string>{
 const seen=new Set<string>(anchor?[anchor]:[]);
 let frontier=[...seen];
 for(let i=0;i<depth&&frontier.length;i++){
  const current=new Set(frontier),next=new Set<string>();
  for(const e of edges){if(current.has(e.from)&&!seen.has(e.to))next.add(e.to);if(current.has(e.to)&&!seen.has(e.from))next.add(e.from);}
  for(const id of next)seen.add(id);
  frontier=[...next];
 }
 return seen;
}
