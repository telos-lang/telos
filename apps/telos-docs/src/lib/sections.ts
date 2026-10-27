import type { ApiSymbol, Member } from "~/schema/api-docs";
import { relatedIds } from "./relationships.ts";

/** A rendered member section; the TOC is derived from the same list, so the two cannot disagree. */
export interface MemberSection {
  id: string;
  title: string;
  members: Member[];
}

export interface TocEntry {
  id: string;
  label: string;
}

/** Every section the page can show, keyed by id. Methods split by side. */
const SECTION_TITLES: Record<string, string> = {
  variants: "Variants",
  fields: "Fields",
  storage: "Storage",
  classStorage: "Class-side storage",
  components: "Components",
  constructors: "Constructors",
  instanceMethods: "Instance methods",
  classMethods: "Class methods",
  operators: "Operators",
  associatedTypes: "Associated types",
  requirements: "Requirements",
  conformances: "Conformances",
  bindings: "Bindings",
  staticCases: "Static domains and cases",
  typeMembers: "Type members",
};

/** The first-to-last order of sections for each declaration shape (spec 05 §10, §10.1). */
const ORDER: Record<"class" | "trait" | "sum" | "product" | "other", string[]> = {
  class: ["storage", "classStorage", "constructors", "instanceMethods", "classMethods", "operators", "associatedTypes", "components", "variants", "conformances", "bindings", "staticCases", "typeMembers"],
  trait: ["associatedTypes", "requirements", "operators", "conformances", "bindings", "staticCases", "typeMembers", "fields", "components", "variants", "constructors", "classMethods"],
  sum: ["variants", "instanceMethods", "classMethods", "operators", "associatedTypes", "conformances", "bindings", "staticCases", "typeMembers", "fields", "components", "constructors"],
  product: ["components", "constructors", "instanceMethods", "classMethods", "operators", "associatedTypes", "conformances", "bindings", "staticCases", "typeMembers", "fields", "variants"],
  other: ["variants", "fields", "classStorage", "components", "constructors", "instanceMethods", "classMethods", "operators", "associatedTypes", "conformances", "bindings", "staticCases", "typeMembers"],
};

type Shape = keyof typeof ORDER;

/** The page shape of a symbol, from its kind and the members it carries. */
export function shapeOf(symbol: Pick<ApiSymbol, "shape">): Shape {
  switch (symbol.shape.kind) {
    case "class": return "class";
    case "trait": return "trait";
    case "dataSum": return "sum";
    case "dataProduct": return "product";
    default: return "other";
  }
}

/** Which section a member belongs in on a page of the given shape. */
function sectionOf(member: Member, shape: Shape): string {
  if (member.group === "methods") {
    if (shape === "trait") return "requirements";
    return member.side === "class" ? "classMethods" : "instanceMethods";
  }
  if (member.group === "fields") return shape === "class" ? "storage" : "fields";
  if (member.group === "classFields") return "classStorage";
  return member.group;
}

/** Nonempty sections only, in the order of the symbol's shape. */
export function memberSections(symbol: Pick<ApiSymbol, "kind" | "shape" | "members">): MemberSection[] {
  const shape = shapeOf(symbol);
  const buckets = new Map<string, Member[]>();
  for (const member of symbol.members) {
    // Data declarations already contain their components/variants in the formatted source shape.
    // Keep their documentation attached to that declaration instead of creating duplicate lists.
    if (symbol.shape.kind === "dataSum" || symbol.shape.kind === "dataProduct") {
      if (["variants", "components", "fields"].includes(member.group)) continue;
    }
    const id = sectionOf(member, shape);
    buckets.set(id, [...(buckets.get(id) ?? []), member]);
  }
  const order = ORDER[shape];
  // Anything a shape's list does not name still renders, after the named sections.
  const ids = [...order.filter((id) => buckets.has(id)), ...[...buckets.keys()].filter((id) => !order.includes(id))];
  return ids.map((id) => ({ id, title: SECTION_TITLES[id] ?? id, members: buckets.get(id)! }));
}

const PROVENANCE: Record<NonNullable<Member["typeProvenance"]>, string | undefined> = {
  declared: undefined,
  compilerInferred: "Compiler inferred",
  trustedNative: "Trusted native signature",
  generated: "Compiler generated",
  unknown: "Type unknown",
  dynamic: "Dynamic",
};

/** The hover note of a stored field: its mutability, then where its type came from (AT-STOR-3/4). */
export function fieldNote(member: Partial<Pick<Member, "kind" | "mutability" | "typeProvenance" | "side">>): string | undefined {
  if (member.kind !== "field" || member.side === "class" || !member.mutability) return undefined;
  const base = member.mutability === "mutable" ? "Mutable instance field" : "Immutable instance field";
  const provenance = member.typeProvenance ? PROVENANCE[member.typeProvenance] : undefined;
  return provenance ? `${base} · ${provenance}` : base;
}

/** A sum with more variants than this shows the first ones and folds the rest (spec 05 §10, AT-DATA-4). */
export const VARIANT_ELISION_THRESHOLD = 8;

/** Splits `members` into the visible head and the folded remainder; nothing folds at or under `threshold`. */
export function elide<T>(members: readonly T[], threshold: number): { shown: T[]; folded: T[] } {
  return members.length > threshold ? { shown: members.slice(0, threshold), folded: members.slice(threshold) } : { shown: [...members], folded: [] };
}

/** Whether a member is shown with a `Self.` receiver on a class page: class-side callables only (AT-SIDE-2). */
export const needsSelfReceiver = (member: Partial<Pick<Member, "side" | "kind">>): boolean => member.side === "class" && (member.kind === "method" || member.kind === "constructor");

/** Whether a page has a hierarchy section: a class or metaclass with a superclass chain. */
export const hasHierarchy = (
  symbol: Pick<ApiSymbol, "kind" | "identityKey" | "relationships">,
  relationships: readonly ApiSymbol["relationships"][number][] = symbol.relationships,
): boolean => {
  if (symbol.kind !== "class" && symbol.kind !== "metaclass") return false;
  if (relationships.some((edge) => edge.kind === "inherits" && edge.sourceEntityKey === symbol.identityKey)) return true;
  if (symbol.kind !== "class") return false;
  const metaclass = relationships.find((edge) => edge.kind === "metaclassOf" && edge.sourceEntityKey === symbol.identityKey)?.targetEntityKey;
  return Boolean(metaclass && relationships.some((edge) => edge.kind === "inherits" && edge.sourceEntityKey === metaclass));
};

/** The right-hand TOC: an entry for every section the page renders and none for an absent one. */
export function tocEntries(symbol: ApiSymbol, sections: MemberSection[], relationships: readonly ApiSymbol["relationships"][number][] = symbol.relationships): TocEntry[] {
  return [
    { id: "overview", label: "Overview" },
    ...sections.map((section) => ({ id: section.id, label: section.title })),
    ...(hasHierarchy(symbol, relationships) ? [{ id: "hierarchy", label: "Hierarchy" }] : []),
    ...(relatedIds(symbol, relationships, "inherits", "incoming").length ? [{ id: "subclasses", label: "Subclasses" }] : []),
    ...(relatedIds(symbol, relationships, "conformsTo", "incoming").length ? [{ id: "implemented-by", label: "Implemented by" }] : []),
    ...(symbol.examples.length ? [{ id: "examples", label: "Examples" }] : []),
  ];
}
