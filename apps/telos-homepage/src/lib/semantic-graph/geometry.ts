export type Point={x:number;y:number};
export type GraphRect=Point & {id:string;width:number;height:number};
export type GraphEdge={from:string;to:string;points:Point[]};
export type GraphQuality={overlappingPairs:number;sharedLength:number;crossings:number;obstacleHits:number};
export const close=(a:number,b:number)=>Math.abs(a-b)<.1;
export const same=(a:Point,b:Point)=>close(a.x,b.x)&&close(a.y,b.y);

export function simplify(points:Point[]):Point[]{
  const clean:Point[]=[];
  for(const p of points){
    if(clean.length&&same(clean.at(-1)!,p))continue;
    const a=clean.at(-2),b=clean.at(-1);
    if(a&&b&&((close(a.x,b.x)&&close(b.x,p.x))||(close(a.y,b.y)&&close(b.y,p.y)))&&
      (b.x-a.x)*(p.x-b.x)+(b.y-a.y)*(p.y-b.y)>=0)clean.pop();
    clean.push(p);
  }
  return clean;
}

export type Segment={a:Point;b:Point};
export function segments(points:Point[]):Segment[]{return points.slice(1).map((b,i)=>({a:points[i],b}));}
const between=(v:number,a:number,b:number)=>v>Math.min(a,b)+.1&&v<Math.max(a,b)-.1;
export function overlap(a:Segment,b:Segment){
  const ah=close(a.a.y,a.b.y),bh=close(b.a.y,b.b.y),av=close(a.a.x,a.b.x),bv=close(b.a.x,b.b.x);
  if(ah&&bh&&close(a.a.y,b.a.y))return Math.max(0,Math.min(Math.max(a.a.x,a.b.x),Math.max(b.a.x,b.b.x))-Math.max(Math.min(a.a.x,a.b.x),Math.min(b.a.x,b.b.x)));
  if(av&&bv&&close(a.a.x,b.a.x))return Math.max(0,Math.min(Math.max(a.a.y,a.b.y),Math.max(b.a.y,b.b.y))-Math.max(Math.min(a.a.y,a.b.y),Math.min(b.a.y,b.b.y)));
  return 0;
}
export function crossing(a:Segment,b:Segment){
  if(close(a.a.y,a.b.y)&&close(b.a.x,b.b.x))return between(b.a.x,a.a.x,a.b.x)&&between(a.a.y,b.a.y,b.b.y);
  if(close(a.a.x,a.b.x)&&close(b.a.y,b.b.y))return between(a.a.x,b.a.x,b.b.x)&&between(b.a.y,a.a.y,a.b.y);
  return false;
}
export function hits(s:Segment,r:{x:number;y:number;width:number;height:number},pad=0){
  const l=r.x-pad,t=r.y-pad,h=r.x+r.width+pad,v=r.y+r.height+pad;
  if(close(s.a.y,s.b.y))return s.a.y>t+.1&&s.a.y<v-.1&&Math.min(s.a.x,s.b.x)<h-.1&&Math.max(s.a.x,s.b.x)>l+.1;
  if(close(s.a.x,s.b.x))return s.a.x>l+.1&&s.a.x<h-.1&&Math.min(s.a.y,s.b.y)<v-.1&&Math.max(s.a.y,s.b.y)>t+.1;
  return true;
}
export function measure(nodes:GraphRect[],edges:GraphEdge[]):GraphQuality{
  let overlappingPairs=0,sharedLength=0,crossings=0,obstacleHits=0;
  for(let i=0;i<edges.length;i++){
    const e=edges[i],ss=segments(e.points);
    for(const n of nodes)if(n.id!==e.from&&n.id!==e.to&&ss.some(s=>hits(s,n)))obstacleHits++;
    for(let j=0;j<i;j++){
      let length=0;
      for(const a of ss)for(const b of segments(edges[j].points)){length+=overlap(a,b);if(crossing(a,b))crossings++}
      if(length>.1){overlappingPairs++;sharedLength+=length}
    }
  }
  return {overlappingPairs,sharedLength:Math.round(sharedLength*10)/10,crossings,obstacleHits};
}


export function exactSegmentHits(a:Point,b:Point,r:{x:number;y:number;width:number;height:number}){
 if(a.x===b.x)return a.x>r.x&&a.x<r.x+r.width&&Math.min(a.y,b.y)<r.y+r.height&&Math.max(a.y,b.y)>r.y;
 if(a.y===b.y)return a.y>r.y&&a.y<r.y+r.height&&Math.min(a.x,b.x)<r.x+r.width&&Math.max(a.x,b.x)>r.x;
 return true;
}
export function simplifyExact(points:Point[]){
 const result:Point[]=[];
 const distance=(a:Point,b:Point)=>Math.abs(a.x-b.x)+Math.abs(a.y-b.y);
 for(const p of points){
  const a=result.at(-2),b=result.at(-1);
  if(b&&b.x===p.x&&b.y===p.y)continue;
  if(a&&b&&((a.x===b.x&&b.x===p.x)||(a.y===b.y&&b.y===p.y))&&distance(a,b)+distance(b,p)===distance(a,p))result.pop();
  result.push(p);
 }
 return result;
}
