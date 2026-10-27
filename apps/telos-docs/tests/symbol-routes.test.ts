import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const route = (name: string) => readFileSync(new URL(`../src/routes/${name}`, import.meta.url), "utf8");

test("AT-UI-7: both symbol routes are thin adapters over SymbolPage", () => {
  for (const name of ["api.$symbol.tsx", "packages.$package.$version.api.$symbol.tsx"]) {
    const source = route(name);
    assert.match(source, /from "~\/components\/docs\/symbol-page"/, `${name} must import SymbolPage`);
    assert.ok(!/<article|<h1|MemberList|PageToc|DocumentationBody/.test(source), `${name} defines page body markup`);
    assert.ok(source.split("\n").length < 50, `${name} is not a thin adapter`);
  }
});

test("a member row never wraps its signature in an anchor (signatures carry their own links)", () => {
  const list = readFileSync(new URL("../src/components/docs/member-list.tsx", import.meta.url), "utf8");
  assert.ok(!/<a [^>]*>\s*<SemanticSignature/.test(list), "SemanticSignature is nested in an <a>");
});

test("AT-REF-1 (source gate): signature atoms with a reference are focusable cards tied by aria-describedby", () => {
  const signature = readFileSync(new URL("../src/components/docs/semantic/semantic-signature.tsx", import.meta.url), "utf8");
  const token = readFileSync(new URL("../src/components/docs/semantic/semantic-token.ts", import.meta.url), "utf8");
  const card = readFileSync(new URL("../src/components/docs/reference-card.tsx", import.meta.url), "utf8");
  assert.match(signature, /SemanticToken/);
  assert.match(token, /ReferenceHoverCard/);
  assert.match(token, /tabIndex: 0/, "an unlinked reference atom must be focusable");
  assert.match(card, /aria-describedby/);
  assert.match(card, /onFocus/);
  assert.match(card, /Escape/);
});

test("signatures wrap through wrap.ts and the bundle carries layout spans", () => {
  const signature = readFileSync(new URL("../src/components/docs/semantic/semantic-signature.tsx", import.meta.url), "utf8");
  assert.match(signature, /wrapSignature\(/);
  const schema = readFileSync(new URL("../src/schema/api-docs.ts", import.meta.url), "utf8");
  for (const kind of ["groupStart", "groupEnd", "break"]) assert.ok(schema.includes(`"${kind}"`), kind);
});

test("E1: the explorer is a lazy chunk, so the entry bundle carries no graph layout code", () => {
  for (const name of ["type-system.tsx", "packages.$package.$version.type-system.tsx"]) {
    const source = route(name);
    assert.match(source, /lazy\(\(\) => import\("~\/components\/docs\/type-system"\)\)/, name);
    assert.ok(!/graph-layout/.test(source), `${name} imports the layout eagerly`);
  }
});
