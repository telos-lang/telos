"use client";

import * as CheckboxPrimitive from "@radix-ui/react-checkbox";
import { Check, Minus } from "lucide-react";
import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

// Shadcn-style primitive with the application's own color and focus tokens.
export function Checkbox({className,...props}:ComponentProps<typeof CheckboxPrimitive.Root>){
  return <CheckboxPrimitive.Root
    className={cn("peer inline-flex size-4 shrink-0 items-center justify-center rounded-[5px] border border-border bg-card text-primary-foreground transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:opacity-50 data-[state=checked]:border-primary data-[state=checked]:bg-primary data-[state=indeterminate]:border-primary data-[state=indeterminate]:bg-primary",className)}
    {...props}>
    <CheckboxPrimitive.Indicator className="group/indicator flex items-center justify-center">
      <Check className="size-3 stroke-[2.5] group-data-[state=indeterminate]/indicator:hidden"/>
      <Minus className="hidden size-3 stroke-[2.5] group-data-[state=indeterminate]/indicator:block"/>
    </CheckboxPrimitive.Indicator>
  </CheckboxPrimitive.Root>;
}
