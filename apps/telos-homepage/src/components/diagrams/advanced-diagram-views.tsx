import { useState, useEffect, type CSSProperties } from "react";
import { ArrowRight, ArrowDown, RotateCcw, Check, Circle, Play, Pause, ChevronLeft, ChevronRight } from "lucide-react";
import type { DiagramModel } from "@/lib/diagram-model";
import { SemanticCard } from "./primitives";
import { StateTopology } from "./views/state-topology";
import { TypeExpression } from "./primitives/semantic";

type Body<K extends DiagramModel["kind"]> = Extract<DiagramModel,{kind:K}>["body"];

export function SequenceDiagram({ body }: { body: Body<"sequence"> }) {
  const [selected,setSelected]=useState<number|null>(null);
  const [playing,setPlaying]=useState(false);
  const [step,setStep]=useState<number|null>(null);
  const [branches,setBranches]=useState<Record<number,number>>({});
  const alternatives=(body.fragments??[]).flatMap((f,i)=>f.branches?.length?[{f,i}]:[]);
  const admitted=(index:number)=>alternatives.every(({f,i})=>index<f.start||index>f.end||(index>=f.branches![branches[i]??0].start&&index<=f.branches![branches[i]??0].end));
  const steps=body.messages.map((_,i)=>i).filter(admitted);
  const position=step===null?-1:steps.indexOf(step);
  const stepKey=steps.join(",");
  useEffect(()=>{if(!playing)return;const available=stepKey.split(",").map(Number);const timer=setInterval(()=>setStep(v=>{const next=(v===null?-1:available.indexOf(v))+1;if(next>=available.length){setPlaying(false);return available.at(-1)!}return available[next]}),900);return ()=>clearInterval(timer)},[playing,stepKey]);
  const seek=(delta:number)=>{setPlaying(false);setStep(v=>steps[Math.max(0,Math.min(steps.length-1,(v===null?-1:steps.indexOf(v))+delta))])};
  const play=()=>{if(playing){setPlaying(false);return}if(step===null||position===steps.length-1)setStep(steps[0]);setPlaying(true)};
  const chooseBranch=(fragment:number,value:number)=>{setBranches(old=>({...old,[fragment]:value}));setPlaying(false);setStep(null);setSelected(null)};
  const index=new Map(body.participants.map((p,i)=>[p.id,i]));
  const count=body.participants.length;
  return <div className="doc-sequence">
    <div className="doc-sequence-toolbar"><span>Message order ↓</span><span>{body.messages.length} messages · {count} participants</span></div>
    <div className="doc-sequence-playback"><button type="button" aria-label="Previous message" onClick={()=>seek(-1)}><ChevronLeft size={15}/></button><button type="button" aria-label={playing?"Pause trace":"Play trace"} onClick={play}>{playing?<Pause size={15}/>:<Play size={15}/>}</button><button type="button" aria-label="Next message" onClick={()=>seek(1)}><ChevronRight size={15}/></button><button type="button" aria-label="Reset trace" onClick={()=>{setPlaying(false);setStep(null)}}><RotateCcw size={14}/></button><span>{step===null?"Full trace":(position+1)+" / "+steps.length}</span><input aria-label="Trace step" type="range" min={0} max={steps.length-1} value={Math.max(0,position)} onChange={e=>{setPlaying(false);setStep(steps[Number(e.target.value)])}}/></div>
    {alternatives.length>0&&<div className="doc-sequence-branches">{alternatives.map(({f,i})=><label key={i}>{f.label}<select aria-label={f.label} value={branches[i]??0} onChange={e=>chooseBranch(i,Number(e.target.value))}>{f.branches!.map((branch,j)=><option key={j} value={j}>{branch.label}</option>)}</select></label>)}</div>}
    <div className="doc-sequence-scroll">
      <div className="doc-sequence-board" style={{"--participants":count,minWidth:count*148} as CSSProperties}>
        <div className="doc-sequence-participants">{body.participants.map(p=><SemanticCard key={p.id} card={p}/>)}</div>
        <div className="doc-sequence-messages">
          <div className="doc-sequence-lifelines" aria-hidden="true">{body.participants.map(p=><i key={p.id}/>)}</div>
          {body.fragments?.map((f,i)=><div className="doc-sequence-fragment" key={i} data-fragment={f.kind} style={{top:12+f.start*70,height:(f.end-f.start+1)*70}}><span>{f.kind} · {f.label}</span>{f.branches?.map((b,j)=><div key={j} className="doc-sequence-branch" data-active={(branches[i]??0)===j} style={{top:(b.start-f.start)*70,height:(b.end-b.start+1)*70}}><span>{b.label}</span></div>)}</div>)}
          {body.activations?.map((a,i)=><div className="doc-sequence-activation" key={i} style={{left:((index.get(a.participant)!+.5)/count*100)+"%",top:12+a.start*70+32,height:(a.end-a.start)*70+32}}/>)}
          {body.messages.map((message,i)=>{
            const from=index.get(message.from)!,to=index.get(message.to)!;
            const start=Math.min(from,to),end=Math.max(from,to);
            const left=(start+.5)/count*100,width=(end-start)/count*100;
            const forward=from<to;
            return <button type="button" key={i} className="doc-sequence-message" data-message={message.kind} data-step={step===i} data-alternative={!admitted(i)} data-future={step!==null&&i>step} data-selected={selected===i} aria-pressed={selected===i}
              aria-label={`${i+1}. ${body.participants[from].label} to ${body.participants[to].label}: ${message.label}, ${message.kind}`}
              onClick={()=>setSelected(v=>v===i?null:i)}>
              <span className="doc-sequence-number">{String(i+1).padStart(2,"0")}</span>
              <span className="doc-sequence-transfer" style={{left:left+"%",width:width+"%"}}>
                <span className="doc-sequence-label"><TypeExpression value={message.label}/></span>
                <svg aria-hidden="true" viewBox="0 0 100 14" preserveAspectRatio="none"><path d="M0 7H100" vectorEffect="non-scaling-stroke" strokeWidth="1.5" stroke="currentColor" strokeDasharray={message.kind==="call"?undefined:message.kind==="exception"?"2 3":"5 4"}/><path d={forward?"M96 2L100 7L96 12":"M4 2L0 7L4 12"} fill="none" stroke="currentColor" strokeWidth="1.5" vectorEffect="non-scaling-stroke"/></svg>
              </span>
            </button>;
          })}
        </div>
      </div>
    </div>
    <div className="doc-sequence-key"><span><i/>Call</span><span><i data-message="return"/>Return</span><span><i data-message="signal"/>Signal</span><span><i data-message="exception"/>Exception</span></div>
    {selected!==null && <div className="doc-sequence-inspector" aria-live="polite"><strong>{body.messages[selected].label}</strong><span>{body.participants[index.get(body.messages[selected].from)!].label} → {body.participants[index.get(body.messages[selected].to)!].label} · {body.messages[selected].kind}</span>{body.messages[selected].detail&&<span>{body.messages[selected].detail}</span>}</div>}
    <span className="doc-diagram-note">Select a message for its direction and details.</span>
  </div>;
}

export function StateMachineDiagram({body}:{body:Body<"state-machine">}){
  const [current,setCurrent]=useState(body.initial);
  const [trail,setTrail]=useState<number[]>([]);
  const states=new Map(body.states.map(s=>[s.id,s]));
  const allowed=body.transitions.map((transition,i)=>({transition,i})).filter(({transition})=>transition.from===current);
  const take=(i:number)=>{const transition=body.transitions[i];if(transition.from!==current)return;setCurrent(transition.to);setTrail(t=>[...t,i]);};
  const reset=()=>{setCurrent(body.initial);setTrail([]);};
  return <div className="doc-machine">
    <div className="doc-machine-toolbar"><div><span className="doc-diagram-section-label">Explore the model</span><strong aria-live="polite">{states.get(current)!.label}</strong></div><button className="doc-diagram-reset" onClick={reset} type="button"><RotateCcw size={13}/>Reset state</button></div>
    <StateTopology states={body.states} initial={body.initial} transitions={body.transitions} current={current} trail={trail} take={take}/>
    <div className="doc-diagram-section-label">Transitions <span>{allowed.length} available from current state</span></div>
    <div className="doc-machine-transitions">{body.transitions.map((transition,i)=><div className="doc-machine-transition" data-enabled={transition.from===current} key={i}>
      <span className="doc-machine-from">{states.get(transition.from)!.label}</span>
      <button type="button" disabled={transition.from!==current} onClick={()=>take(i)} aria-label={"Follow "+transition.label+" to "+states.get(transition.to)!.label}>
        <strong>{transition.label}</strong><ArrowRight size={15} className="doc-machine-horizontal" aria-hidden="true"/><ArrowDown size={15} className="doc-machine-vertical" aria-hidden="true"/>
        {transition.guard&&<small>Guard: {transition.guard}</small>}
      </button>
      <span className="doc-machine-to">{states.get(transition.to)!.label}</span>
      {transition.effect&&<span className="doc-machine-effect">{transition.effect}</span>}
    </div>)}</div>
    {trail.length>0&&<div className="doc-machine-trail" aria-live="polite"><span>{states.get(body.initial)!.label}</span>{trail.map((t,i)=><span key={i}><ArrowRight size={12}/>{states.get(body.transitions[t].to)!.label}</span>)}</div>}
    <span className="doc-diagram-note">Explore possible transitions; guards are annotations, not evaluated runtime conditions.</span>
  </div>;
}

export function StructuralLanesDiagram({body}:{body:Body<"structural-lanes">}){
  return <div className="doc-lanes">{body.lanes.map(lane=><section className="doc-lane" data-lane={lane.kind} key={lane.label}>
    <header><strong>{lane.label}</strong><span className="doc-lane-kind">{lane.kind}</span></header>
    <div className="doc-lane-cells">{lane.cells.map((cell,i)=><div key={i} className="doc-lane-cell"><span className="doc-lane-index">{lane.kind==="positional"?i:lane.kind==="keyed"?"key":"replay"}</span><SemanticCard card={cell}/></div>)}</div>
  </section>)}</div>;
}
