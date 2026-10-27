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
  assert.ok(!/<a [^>]*>\s*<ApiSignature/.test(list), "ApiSignature is nested in an <a>");
});
