import {cn} from "@/lib/utils";
import type {ComponentProps} from "react";

export function Card({className,...props}:ComponentProps<"div">){
 return <div className={cn("rounded-xl border border-border bg-card text-card-foreground",className)} {...props}/>
}
export function Badge({className,...props}:ComponentProps<"span">){
 return <span className={cn("inline-flex items-center rounded-md border border-border bg-muted/40 px-2 py-0.5 text-[11px] font-medium leading-5",className)} {...props}/>
}
