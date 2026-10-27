import { Badge } from "~/components/ui/badge";
import type { Member } from "~/schema/api-docs";
import { ApiSignature } from "./api-signature";
import { DocumentationBody } from "./documentation-body";

/** One group of members, separated by rules rather than cards (spec §14). */
export function MemberList({ id, title, members }: { id: string; title: string; members: Member[] }) {
  return (
    <section id={id} aria-labelledby={`${id}-h`} className="mt-10">
      <h2 id={`${id}-h`} className="mb-1 border-b pb-2 text-xl font-semibold tracking-tight">
        {title} <span className="text-sm font-normal text-muted-foreground">{members.length}</span>
      </h2>
      <ul className="divide-y">
        {members.map((member) => (
          <li key={member.anchor} id={member.anchor} className="group py-4">
            <div className="flex flex-wrap items-center gap-2">
              {/* The signature carries its own type links, and an anchor may not contain one; the permalink is a sibling. */}
              <div className="min-w-0 flex-1">
                <ApiSignature signature={member.signature} />
              </div>
              <a href={`#${member.anchor}`} className="text-muted-foreground opacity-0 hover:text-foreground focus:opacity-100 group-hover:opacity-100" aria-label={`Link to ${member.name}`}>#</a>
              {member.deprecated && <Badge variant="warning">deprecated</Badge>}
            </div>
            {member.deprecated && <p className="mt-2 text-sm text-amber-700 dark:text-amber-300">Deprecated: {member.deprecated}</p>}
            {member.summary && <p className="mt-1.5 text-sm text-muted-foreground">{member.summary}</p>}
            {member.body && <div className="mt-2 text-sm"><DocumentationBody>{member.body}</DocumentationBody></div>}
            {member.params.length > 0 && (
              <dl className="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
                {member.params.map((param) => (
                  <div key={param.name} className="contents">
                    <dt className="font-mono text-[13px]">{param.name}</dt>
                    <dd className="text-muted-foreground">{param.description}</dd>
                  </div>
                ))}
              </dl>
            )}
            {member.returns && <p className="mt-2 text-sm"><span className="font-medium">Returns</span> <span className="text-muted-foreground">{member.returns}</span></p>}
          </li>
        ))}
      </ul>
    </section>
  );
}
