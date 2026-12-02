/** Deterministic orthogonal routing around fixed card geometry.
 *  Coordinates are layout pixels, independent of viewport zoom.
 */
import {exactSegmentHits as segmentHits,simplifyExact as simplify,segments,type Point,type GraphRect as Rect,type Segment} from "../../../lib/semantic-graph/geometry.ts";
export {exactSegmentHits as segmentHits} from "../../../lib/semantic-graph/geometry.ts";
export type {Point,GraphRect as Rect} from "../../../lib/semantic-graph/geometry.ts";
export type Side="north"|"south"|"west"|"east";
export type Link={id:string;from:string;to:string;label:string};
export type Route={id:string;points:Point[];label:Point|null;labelWidth:number};
export type RoutedGraph={width:number;height:number;routes:Route[]};
const CLEAR=10, PAD=30;
const same=(a:Point,b:Point)=>a.x===b.x&&a.y===b.y;
const distance=(a:Point,b:Point)=>Math.abs(a.x-b.x)+Math.abs(a.y-b.y);
const normal:Record<Side,Point>={north:{x:0,y:-1},south:{x:0,y:1},west:{x:-1,y:0},east:{x:1,y:0}};
const expand=(r:Rect,p:number)=>({...r,x:r.x-p,y:r.y-p,width:r.width+2*p,height:r.height+2*p});
const inside=(p:Point,r:Rect)=>p.x>r.x&&p.x<r.x+r.width&&p.y>r.y&&p.y<r.y+r.height;
function congestion(a:Point,b:Point,used:Segment[]){
 let cost=0;
 for(const s of used){
  if(a.y===b.y&&s.a.y===s.b.y&&Math.abs(a.y-s.a.y)<8)cost+=Math.max(0,Math.min(Math.max(a.x,b.x),Math.max(s.a.x,s.b.x))-Math.max(Math.min(a.x,b.x),Math.min(s.a.x,s.b.x)))*1.6;
  else if(a.x===b.x&&s.a.x===s.b.x&&Math.abs(a.x-s.a.x)<8)cost+=Math.max(0,Math.min(Math.max(a.y,b.y),Math.max(s.a.y,s.b.y))-Math.max(Math.min(a.y,b.y),Math.min(s.a.y,s.b.y)))*1.6;
  else if(a.y===b.y&&s.a.x===s.b.x&&s.a.x>Math.min(a.x,b.x)&&s.a.x<Math.max(a.x,b.x)&&a.y>Math.min(s.a.y,s.b.y)&&a.y<Math.max(s.a.y,s.b.y))cost+=30;
  else if(a.x===b.x&&s.a.y===s.b.y&&a.x>Math.min(s.a.x,s.b.x)&&a.x<Math.max(s.a.x,s.b.x)&&s.a.y>Math.min(a.y,b.y)&&s.a.y<Math.max(a.y,b.y))cost+=30;
 }
 return cost;
}
class Heap{
 values:{id:number;f:number;g:number}[]=[];
 push(v:{id:number;f:number;g:number}){const a=this.values;let i=a.length;a.push(v);while(i>0){const p=(i-1)>>1;if(a[p].f<=v.f)break;a[i]=a[p];i=p;}a[i]=v;}
 pop(){const a=this.values,root=a[0],last=a.pop()!;if(a.length){let i=0;while(i*2+1<a.length){let j=i*2+1;if(j+1<a.length&&a[j+1].f<a[j].f)j++;if(a[j].f>=last.f)break;a[i]=a[j];i=j;}a[i]=last;}return root;}
}
function search(start:Point,end:Point,obstacles:Rect[],width:number,height:number,used:Segment[]):Point[]{
 const xs=[...new Set([PAD/2,width-PAD/2,start.x,end.x,...obstacles.flatMap(r=>[r.x,r.x+r.width])])].sort((a,b)=>a-b);
 const ys=[...new Set([PAD/2,height-PAD/2,start.y,end.y,...obstacles.flatMap(r=>[r.y,r.y+r.height])])].sort((a,b)=>a-b);
 // Add free-space midlines for independent tracks, without increasing the grid unboundedly.
 const augment=(v:number[])=>[...v,...v.slice(1).flatMap((n,i)=>n-v[i]>=24?[Math.round((n+v[i])/2)]:[])].sort((a,b)=>a-b);
 const X=augment(xs),Y=augment(ys),cols=X.length,rows=Y.length;
 const pts=Y.flatMap(y=>X.map(x=>({x,y}))),valid=pts.map(p=>!obstacles.some(r=>inside(p,r)));
 const idx=(p:Point)=>Y.indexOf(p.y)*cols+X.indexOf(p.x);
 const origin=idx(start),target=idx(end),size=pts.length*3;
 const dist=new Float64Array(size).fill(Infinity),prev=new Int32Array(size).fill(-1);
 const heap=new Heap();dist[origin*3]=0;heap.push({id:origin*3,g:0,f:distance(start,end)});
 const cache=new Map<number,{to:number;direction:number;cost:number}[]>();
 const neighbors=(v:number)=>{
  const known=cache.get(v);if(known)return known;
  const list:{to:number;direction:number;cost:number}[]=[];
  const x=v%cols,y=Math.floor(v/cols);
  for(const [dx,dy] of [[1,0],[-1,0],[0,1],[0,-1]]){
   const nx=x+dx,ny=y+dy;if(nx<0||ny<0||nx>=cols||ny>=rows)continue;
   const to=ny*cols+nx;if(!valid[to]||obstacles.some(r=>segmentHits(pts[v],pts[to],r)))continue;
   list.push({to,direction:dx?1:2,cost:distance(pts[v],pts[to])+congestion(pts[v],pts[to],used)});
  }
  cache.set(v,list);return list;
 };
 while(heap.values.length){
  const q=heap.pop();if(q.g!==dist[q.id])continue;
  const v=Math.floor(q.id/3),direction=q.id%3;
  if(v===target){const out:Point[]=[];let at=q.id;while(at>=0){out.push(pts[Math.floor(at/3)]);at=prev[at];}return simplify(out.reverse());}
  for(const n of neighbors(v)){const id=n.to*3+n.direction,g=q.g+n.cost+(direction&&direction!==n.direction?22:0);if(g>=dist[id])continue;dist[id]=g;prev[id]=q.id;heap.push({id,g,f:g+distance(pts[n.to],end)});}
 }
 throw new Error("No obstacle-free diagram route between ports");
}
function sides(a:Rect,b:Rect):[Side,Side]{
 if(a.id===b.id)return ["east","north"];
 if(a.y===b.y)return a.x<b.x?["east","west"]:["west","east"];
 return a.y<b.y?["south","north"]:["north","south"];
}
function port(r:Rect,side:Side,index:number,count:number):Point{
 const horizontal=side==="north"||side==="south",span=horizontal?r.width:r.height;
 const offset=(index-(count-1)/2)*Math.min(24,(span-24)/Math.max(1,count-1));
 return horizontal?{x:r.x+r.width/2+offset,y:r.y+(side==="south"?r.height:0)}:{x:r.x+(side==="east"?r.width:0),y:r.y+r.height/2+offset};
}
function overlaps(a:Rect,b:Rect){return a.x<b.x+b.width&&a.x+a.width>b.x&&a.y<b.y+b.height&&a.y+a.height>b.y;}
function labelPosition(ps:Point[],w:number,rects:Rect[],labels:Rect[],width:number,height:number,others:Segment[]){
 let best:{p:Point;r:Rect;cost:number}|null=null;
 const options=segments(ps).sort((a,b)=>distance(b.a,b.b)-distance(a.a,a.b));
 for(const {a,b} of options){
  for(const t of [.5,.35,.65,.2,.8]){
   const x=a.x+(b.x-a.x)*t,y=a.y+(b.y-a.y)*t;
   // Offset vertical-track labels so they do not cover the connection itself.
   for(const dx of a.x===b.x?[w/2+7,-w/2-7,0]:[0]){
    const p={x:x+dx,y},r={id:"label",x:p.x-w/2,y:p.y-10,width:w,height:20};
    if(r.x<2||r.y<2||r.x+r.width>width-2||r.y+r.height>height-2)continue;
    if(rects.some(b=>overlaps(r,expand(b,5)))||labels.some(b=>overlaps(r,expand(b,4))))continue;
    const cost=others.filter(s=>segmentHits(s.a,s.b,expand(r,3))).length;
    if(cost===0){labels.push(r);return p;}
    if(!best||cost<best.cost)best={p,r,cost};
   }
  }
 }
 if(best){labels.push(best.r);return best.p;}
 return null; // relationship inventory preserves the complete text.
}
export function routeGraph(rects:Rect[],links:Link[],width:number,height:number):RoutedGraph{
 const byId=new Map(rects.map(r=>[r.id,r])),obstacles=rects.map(r=>expand(r,CLEAR));
 const requests=new Map<string,{key:string;peer:Rect}[]>();
 const plans=links.map(link=>{
  const a=byId.get(link.from)!,b=byId.get(link.to)!,[sa,sb]=sides(a,b);
  const ak=a.id+":"+sa,bk=b.id+":"+sb;
  for(const [k,key,peer] of [[ak,link.id+":from",b],[bk,link.id+":to",a]] as const){const list=requests.get(k)??[];list.push({key,peer});requests.set(k,list);}
  return {link,a,b,sa,sb,ak,bk};
 });
 for(const [key,list] of requests){const horizontal=key.endsWith(":north")||key.endsWith(":south");list.sort((a,b)=>(horizontal?a.peer.x-b.peer.x:a.peer.y-b.peer.y)||a.key.localeCompare(b.key));}
 const endpoint=(r:Rect,side:Side,key:string,id:string)=>{const list=requests.get(key)!;const p=port(r,side,list.findIndex(x=>x.key===id),list.length);const n=normal[side];return {p,escape:{x:p.x+n.x*CLEAR,y:p.y+n.y*CLEAR}}};
 const used:Segment[]=[],labels:Rect[]=[],routes:Route[]=[];
 for(const {link,a,b,sa,sb,ak,bk} of plans){
  const from=endpoint(a,sa,ak,link.id+":from"),to=endpoint(b,sb,bk,link.id+":to");
  const points=simplify([from.p,...search(from.escape,to.escape,obstacles,width,height,used),to.p]);
  const labelWidth=Math.max(28,link.label.length*7+16);
  routes.push({id:link.id,points,label:null,labelWidth});used.push(...segments(points));
 }
 // Place labels only after all routes are available; avoid other labels and cards.
 for(const r of routes)r.label=labelPosition(r.points,r.labelWidth,rects,labels,width,height,routes.filter(other=>other!==r).flatMap(other=>segments(other.points)));
 return {width,height,routes};
}
export function routePath(points:Point[],round=false){
 if(!points.length)return "";
 let d="M"+points[0].x+" "+points[0].y;
 for(let i=1;i<points.length;i++){
  const a=points[i-1],b=points[i],c=points[i+1];
  if(round&&c){
   // Radius is less than the routing clearance, including at obstacle corners.
   const r=Math.min(5,distance(a,b)/2,distance(b,c)/2);
   const p={x:b.x+(a.x-b.x)*r/distance(a,b),y:b.y+(a.y-b.y)*r/distance(a,b)},q={x:b.x+(c.x-b.x)*r/distance(b,c),y:b.y+(c.y-b.y)*r/distance(b,c)};
   d+=" L"+p.x+" "+p.y+" Q"+b.x+" "+b.y+" "+q.x+" "+q.y;
  }else d+=" L"+b.x+" "+b.y;
 }
 return d;
}
