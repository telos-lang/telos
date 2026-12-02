import type {SVGProps} from "react";

/** Two orthogonal strokes: a compact, monochrome T. */
export function TelosMark(props:SVGProps<SVGSVGElement>){
 return <svg viewBox="0 0 32 32" fill="none" aria-hidden="true" {...props}>
   <path d="M4 5h24v6H19v16h-6V11H4z" fill="currentColor"/>
   <path d="M22 21h6v6h-6z" fill="currentColor"/>
 </svg>
}
