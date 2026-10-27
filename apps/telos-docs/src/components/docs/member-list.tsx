import { Badge } from "~/components/ui/badge";
import type { Member } from "~/schema/api-docs";
import { elide, fieldNote, needsSelfReceiver, VARIANT_ELISION_THRESHOLD } from "~/lib/sections";
import { SemanticSignature } from "./semantic/semantic-signature";
import { DocumentationBody } from "./documentation-body";
import { DocumentationDirectives } from "./documentation-directives";
import { DocumentationExamples } from "./documentation-examples";

/** One group of members, separated by rules rather than cards (spec §14). */
export function MemberList({ id, title, members, selfReceiver = false }: { id: string; title: string; members: Member[]; selfReceiver?: boolean }) {
  const { shown, folded } = id === "variants" ? elide(members, VARIANT_ELISION_THRESHOLD) : { shown: members, folded: [] };
  return (
    <section id={id} aria-labelledby={`${id}-h`} className="mt-10">
      <h2 id={`${id}-h`} className="mb-1 border-b pb-2 text-xl font-semibold tracking-tight">
        {title} <span className="text-sm font-normal text-muted-foreground">{members.length}</span>
      </h2>
      <ul className="divide-y">{shown.map((member) => <MemberRow key={member.anchor} member={member} selfReceiver={selfReceiver} />)}</ul>
      {folded.length > 0 && (
        <details className="group/fold border-t">
          <summary className="cursor-pointer py-3 text-sm text-primary hover:underline">Show {folded.length} more {folded.length === 1 ? "variant" : "variants"}</summary>
          <ul className="divide-y">{folded.map((member) => <MemberRow key={member.anchor} member={member} selfReceiver={selfReceiver} />)}</ul>
        </details>
      )}
    </section>
  );
}

function MemberRow({ member, selfReceiver }: { member: Member; selfReceiver: boolean }) {
  return (
    <li id={member.anchor} data-member-kind={member.kind} data-dispatch-side={member.side} data-mutability={member.mutability} data-type-provenance={member.typeProvenance} className="group py-4">
      <div className="flex flex-wrap items-center gap-2">
        {/* The signature carries its own type links, and an anchor may not contain one; the permalink is a sibling. */}
        <div className="flex min-w-0 flex-1 items-baseline">
          {selfReceiver && needsSelfReceiver(member) && <span className="font-mono text-[13px] text-muted-foreground">Self.</span>}
          <div className="min-w-0 flex-1">
            <SemanticSignature signature={member.signature} />
          </div>
        </div>
        <a href={`#${member.anchor}`} className="text-muted-foreground opacity-0 hover:text-foreground focus:opacity-100 group-hover:opacity-100" aria-label={`Link to ${member.name}`}>#</a>
        {member.flags.abstract && <Badge>abstract</Badge>}
        {member.flags.final && <Badge>final</Badge>}
        {member.flags.native && <Badge>native</Badge>}
        {member.flags.primitive && <Badge>primitive</Badge>}
        {member.deprecated && <Badge variant="warning">deprecated</Badge>}
      </div>
      {fieldNote(member) && <p className="mt-1 text-xs text-muted-foreground opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">{fieldNote(member)}</p>}
      {member.deprecated && <p className="mt-2 text-sm text-amber-700 dark:text-amber-300">Deprecated: {member.deprecated}</p>}
      {member.summary && <p className="mt-1.5 text-sm text-muted-foreground">{member.summary}</p>}
      {member.body && <div className="mt-2 text-sm"><DocumentationBody>{member.body}</DocumentationBody></div>}
      <DocumentationDirectives params={member.params} typeParamDocs={member.typeParamDocs} returns={member.returns} raises={member.raises} seeAlso={member.seeAlso} />
      {member.examples.length > 0 && <div className="mt-3"><DocumentationExamples examples={member.examples} title="Examples" /></div>}
    </li>
  );
}
