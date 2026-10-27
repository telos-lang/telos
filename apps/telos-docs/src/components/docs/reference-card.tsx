import { useId, useRef, useState, type ReactNode } from "react";
import type { Reference, Span } from "~/schema/api-docs";
import { cn } from "~/lib/utils";

/** Plain text of a compact signature; the card never nests links inside the focusable atom. */
const plain = (spans: readonly Span[]) => spans.map((span) => span.text).join("");

/** The kind line of a card: `class`, or `external class` for a target the bundle does not publish. */
export function kindLine(reference: Reference): string {
  const kind = reference.kind.replace(/([A-Z])/g, " $1").toLowerCase();
  return reference.state === "local" ? kind : `${reference.state} ${kind}`;
}

/** The body of a hover card: names, kind, one-line relation, summary and compact signature (spec 03 §8). */
export function ReferenceCardBody({ reference }: { reference: Reference }) {
  return (
    <>
      <p className="font-mono text-sm font-semibold">{reference.displayName}</p>
      <p className="font-mono text-xs text-muted-foreground">{reference.qualifiedName}</p>
      <p className="mt-1 text-xs uppercase tracking-wide text-muted-foreground">
        {kindLine(reference)}
        {reference.package && ` · ${reference.package}`}
      </p>
      {reference.relationLine && <p className="mt-1 text-xs">{reference.relationLine}</p>}
      {reference.summary && <p className="mt-2 text-sm">{reference.summary}</p>}
      {reference.compactSignature && reference.compactSignature.length > 0 && (
        <code className="mt-2 block whitespace-pre-wrap break-words font-mono text-xs text-muted-foreground">{plain(reference.compactSignature)}</code>
      )}
    </>
  );
}

/**
 * A focusable atom with a hover card. The card opens on pointer hover and on keyboard focus, closes
 * on leave, blur and Escape, and is tied to the atom with `aria-describedby`. Without Radix (OQ-8)
 * the primitive is this small component; it positions with CSS only.
 */
export function ReferenceHoverCard({ reference, className, children }: { reference: Reference; className?: string; children: (props: { "aria-describedby": string; onFocus: () => void; onBlur: () => void; onKeyDown: (event: React.KeyboardEvent) => void }) => ReactNode }) {
  const [open, setOpen] = useState(false);
  const [at, setAt] = useState<{ left: number; top: number }>({ left: 0, top: 0 });
  const anchor = useRef<HTMLSpanElement>(null);
  const id = useId();
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const show = () => {
    clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      // Fixed placement escapes the signature block's horizontal scroll container.
      const rect = anchor.current?.getBoundingClientRect();
      if (rect) setAt({ left: Math.max(8, Math.min(rect.left, window.innerWidth - 296)), top: rect.bottom + 4 });
      setOpen(true);
    }, 120);
  };
  const hide = () => {
    clearTimeout(timer.current);
    setOpen(false);
  };
  return (
    <span ref={anchor} className={cn("inline-block", className)} onMouseEnter={show} onMouseLeave={hide}>
      {children({
        "aria-describedby": id,
        onFocus: show,
        onBlur: hide,
        onKeyDown: (event) => {
          if (event.key === "Escape") hide();
        },
      })}
      <span id={id} role="tooltip" hidden={!open} style={{ left: at.left, top: at.top }} className="fixed z-50 w-72 whitespace-normal rounded-lg border bg-popover p-3 text-left font-sans text-popover-foreground shadow-md">
        <ReferenceCardBody reference={reference} />
      </span>
    </span>
  );
}
