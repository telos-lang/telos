import { Badge } from "~/components/ui/badge";
import type { Member } from "~/schema/api-docs";
import { ApiSignature } from "./api-signature";
import { DocumentationBody } from "./documentation-body";
import { SymbolKind } from "./symbol-kind";

export const GROUPS: { id: Member["group"]; title: string }[] = [
  { id: "variants", title: "Variants" },
  { id: "fields", title: "Fields" },
  { id: "components", title: "Components" },
  { id: "constructors", title: "Constructors" },
  { id: "methods", title: "Methods" },
  { id: "operators", title: "Operators" },
  { id: "associatedTypes", title: "Associated types" },
  { id: "conformances", title: "Conformances" },
  { id: "bindings", title: "Bindings" },
  { id: "staticCases", title: "Static domains and cases" },
  { id: "typeMembers", title: "Type members" },
];

/** Display sections in order. Methods split by side, so instance and class methods are separate sections. */
export function memberSections(members: Member[]) {
  const sections = GROUPS.flatMap((group) => {
    if (group.id !== "methods") return [{ id: group.id as string, title: group.title, members: members.filter((member) => member.group === group.id) }];
    return [
      { id: "instanceMethods", title: "Instance methods", members: members.filter((member) => member.group === "methods" && member.side !== "class") },
      { id: "classMethods", title: "Class methods", members: members.filter((member) => member.group === "methods" && member.side === "class") },
    ];
  });
  return sections.filter((section) => section.members.length > 0);
}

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
              <a href={`#${member.anchor}`} className="min-w-0 flex-1" aria-label={`Link to ${member.name}`}>
                <ApiSignature signature={member.signature} />
              </a>
              {member.side && <Badge variant="outline">{member.side}</Badge>}
              <SymbolKind kind={member.kind} />
              {member.deprecated && <Badge variant="warning">deprecated</Badge>}
            </div>
            {member.deprecated && <p className="mt-2 text-sm text-amber-700 dark:text-amber-300">Deprecated: {member.deprecated}</p>}
            {member.summary ? <p className="mt-1.5 text-sm text-muted-foreground">{member.summary}</p> : <p className="mt-1.5 text-sm italic text-muted-foreground/70">Undocumented.</p>}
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
