import {useId,useMemo} from "react";
import type {MachineState,MachineTransition} from "@/lib/diagram-model";
import {stateRanks} from "../layout/graph-layout";
import {routeGraph,routePath} from "../layout/obstacle-router";
import {TypeExpression} from "../primitives/semantic";

export function StateTopology({states,initial,transitions,current,trail,take}:{states:MachineState[];initial:string;transitions:MachineTransition[];current:string;trail:number[];take:(i:number)=>void}){
 const levels=stateRanks(states,initial,transitions),cw=184,ch=58,gap=72,rh=148,pad=62;
 const w=Math.max(450,Math.max(...levels.map(l=>l.length))*(cw+gap)+pad*2-gap);
 const h=46+(levels.length-1)*rh+ch+42;
 const pos=new Map<string,{x:number;y:number;rank:number}>();
 levels.forEach((l,r)=>l.forEach((s,i)=>pos.set(s.id,{x:(w-(l.length*cw+(l.length-1)*gap))/2+i*(cw+gap),y:46+r*rh,rank:r})));
 const marker=useId().replace(/:/g,"");
 const start=pos.get(initial)!;
 const geometry=useMemo(()=>routeGraph(states.map(s=>({...pos.get(s.id)!,id:s.id,width:cw,height:ch})),transitions.map((t,i)=>({id:String(i),from:t.from,to:t.to,label:t.label})),w,h),[states,transitions,initial,w,h]);
 return <div className="doc-state-topology-scroll"><div className="doc-state-topology" style={{width:w,height:h}}><svg width={w} height={h} aria-hidden="true"><defs><marker id={marker} markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M1 1L7 4L1 7" fill="none" stroke="context-stroke"/></marker></defs>
  <circle cx={start.x+cw/2} cy={16} r={5} fill="currentColor"/><path d={`M${start.x+cw/2} 22 V${start.y}`} stroke="currentColor" markerEnd={"url(#"+marker+")"}/>
  {transitions.map((t,i)=>{const route=geometry.routes[i];
   return <g key={i} data-from={t.from} data-to={t.to} data-path={trail.includes(i)} data-enabled={t.from===current}><path d={routePath(route.points,true)} data-route={JSON.stringify(route.points)} markerEnd={"url(#"+marker+")"} className="doc-state-edge"/>{route.label&&<g transform={"translate("+route.label.x+" "+route.label.y+")"}><rect x={-route.labelWidth/2} y={-10} width={route.labelWidth} height={20} rx={5} className="doc-state-edge-label"/><text y={3.5} textAnchor="middle">{t.label}</text></g>}</g>
  })}
 </svg>{states.map(s=>{const p=pos.get(s.id)!;return <div key={s.id} data-node-id={s.id} className="doc-state-topology-node" style={{left:p.x,top:p.y,width:cw,height:ch}} data-current={s.id===current} data-terminal={!!s.terminal}><TypeExpression value={s.label}/><small>{s.terminal?"Terminal":s.id===current?"Current state":"State"}</small></div>})}</div>
  <div className="doc-diagram-note">Select an available transition below to explore the highlighted path.</div>
 </div>;
}
