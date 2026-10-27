import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import React from "react";
import { Window } from "happy-dom";
import type { ApiSymbol, Reference, Span } from "../src/schema/api-docs";

const dom = new Window({ url: "http://localhost" });
Object.defineProperties(globalThis, {
  window: { configurable: true, value: dom },
  document: { configurable: true, value: dom.document },
  navigator: { configurable: true, value: dom.navigator },
  HTMLElement: { configurable: true, value: dom.HTMLElement },
  SVGElement: { configurable: true, value: dom.SVGElement },
  Node: { configurable: true, value: dom.Node },
  Event: { configurable: true, value: dom.Event },
  MouseEvent: { configurable: true, value: dom.MouseEvent },
  KeyboardEvent: { configurable: true, value: dom.KeyboardEvent },
  CSS: { configurable: true, value: dom.CSS },
  getComputedStyle: { configurable: true, value: dom.getComputedStyle.bind(dom) },
  requestAnimationFrame: { configurable: true, value: dom.requestAnimationFrame.bind(dom) },
  cancelAnimationFrame: { configurable: true, value: dom.cancelAnimationFrame.bind(dom) },
  IS_REACT_ACT_ENVIRONMENT: { configurable: true, writable: true, value: true },
});

const { act, cleanup, fireEvent, render, screen, within } = await import("@testing-library/react");
const userEvent = (await import("@testing-library/user-event")).default;
const { ApiBasePathContext, ReferencesContext, SemanticSignature } = await import("../src/components/docs/semantic/semantic-signature");
const { MemberList } = await import("../src/components/docs/member-list");
const { SymbolPage } = await import("../src/components/docs/symbol-page");
const TypeSystemExplorer = (await import("../src/components/docs/type-system")).default;
const { graphSchema, memberSchema } = await import("../src/schema/api-docs");

beforeEach(() => {
  document.body.innerHTML = "";
});

afterEach(() => {
  cleanup();
});

const delay = (ms: number) => act(async () => new Promise((resolve) => setTimeout(resolve, ms)));

const externalReference: Reference = {
  id: "external-type",
  displayName: "ExternalType",
  qualifiedName: "third.party.ExternalType",
  kind: "class",
  state: "external",
};

test("semantic signature keeps independent type targets, wraps at group breaks, and exposes external references to keyboard users", async () => {
  const typeSpans: Span[] = [
    { kind: "groupStart", group: "declaration", text: "" },
    { kind: "type", text: "Container display", target: "container-identity" },
    { kind: "punctuation", text: "<" },
    { kind: "type", text: "Argument display", target: "argument-identity" },
    { kind: "punctuation", text: ">" },
    { kind: "groupStart", group: "parameters", text: "" },
    { kind: "break", text: ", " },
    ...Array.from({ length: 10 }, (_, index) => ({ kind: "type", text: `LongArgument${index}` }) satisfies Span),
    { kind: "groupEnd", text: "" },
    { kind: "groupEnd", text: "" },
  ];
  render(
    <ApiBasePathContext.Provider value="">
      <ReferencesContext.Provider value={new Map([[externalReference.id, externalReference]])}>
        <SemanticSignature signature={typeSpans} />
        <SemanticSignature signature={[{ kind: "type", text: "ExternalType", ref: externalReference.id }]} />
      </ReferencesContext.Provider>
    </ApiBasePathContext.Provider>,
  );

  assert.equal(screen.getByRole("link", { name: "Container display" }).getAttribute("href"), "/api/container-identity");
  assert.equal(screen.getByRole("link", { name: "Argument display" }).getAttribute("href"), "/api/argument-identity");
  const signature = document.querySelector("code")!;
  assert.ok(signature.querySelectorAll(":scope > span.block").length > 1, "the group break should wrap the long signature");

  const atom = screen.getByText("ExternalType", { selector: "span[tabindex='0']" });
  assert.equal(atom.tagName, "SPAN");
  assert.equal(atom.getAttribute("href"), null);
  assert.equal(atom.getAttribute("tabindex"), "0");
  const describedBy = atom.getAttribute("aria-describedby");
  assert.ok(describedBy);
  const tooltip = document.getElementById(describedBy)!;
  assert.equal(tooltip.getAttribute("role"), "tooltip");

  const user = userEvent.setup();
  await user.tab();
  assert.equal(document.activeElement, screen.getByRole("link", { name: "Container display" }));
  await user.tab();
  assert.equal(document.activeElement, screen.getByRole("link", { name: "Argument display" }));
  await user.tab();
  assert.equal(document.activeElement, atom, "Tab must reach the external reference without a local route");
  await delay(140);
  assert.equal(tooltip.hidden, false, "keyboard focus opens the reference card");
  fireEvent.keyDown(atom, { key: "Escape" });
  assert.equal(tooltip.hidden, true, "Escape closes the reference card");
  fireEvent.focus(atom);
  await delay(140);
  fireEvent.blur(atom);
  assert.equal(tooltip.hidden, true, "blur closes the reference card");
  fireEvent.mouseEnter(atom.parentElement!);
  await delay(140);
  assert.equal(tooltip.hidden, false, "pointer hover opens the reference card");
  fireEvent.mouseLeave(atom.parentElement!);
  assert.equal(tooltip.hidden, true, "pointer leave closes the reference card");
});

test("stored field DOM exposes semantic mutability and type provenance without parsing its signature", () => {
  const field = memberSchema.parse({
    identityKey: "field:state",
    id: "Example#state",
    anchor: "field-state",
    group: "fields",
    kind: "field",
    side: "instance",
    mutability: "mutable",
    typeProvenance: "compilerInferred",
    name: "state",
    signature: [{ kind: "identifier", text: "state" }, { kind: "punctuation", text: ": " }, { kind: "type", text: "Int" }],
    examples: [],
  });
  render(<MemberList id="storage" title="Storage" members={[field]} />);

  const row = document.querySelector("[data-member-kind='field']")!;
  assert.equal(row.getAttribute("data-mutability"), "mutable");
  assert.equal(row.getAttribute("data-type-provenance"), "compilerInferred");
  assert.equal(within(row as HTMLElement).getByText("Mutable instance field · Compiler inferred").textContent, "Mutable instance field · Compiler inferred");
});

test("variant payload members render under their typed Variant parent and keep addressable anchors", () => {
  const variant = memberSchema.parse({
    identityKey: "variant:Case",
    id: "universe.Example#Case:variant",
    anchor: "Case:variant",
    group: "variants",
    kind: "variant",
    name: "Case",
    signature: [{ kind: "identifier", text: "Case" }],
  });
  const field = memberSchema.parse({
    identityKey: "variantField:Case:value",
    parentEntityKey: variant.identityKey,
    id: "universe.Example#Case.value:variantField",
    anchor: "Case.value:variantField",
    group: "fields",
    kind: "variantField",
    name: "value",
    signature: [{ kind: "parameter", text: "value" }, { kind: "punctuation", text: ": " }, { kind: "type", text: "Int" }],
  });
  const symbol = {
    identityKey: "declaration:Example",
    id: "universe.Example",
    module: ["universe"],
    name: "Example",
    kind: "data",
    shape: { kind: "dataSum" },
    typeParams: [],
    signature: [{ kind: "identifier", text: "Example" }],
    summary: "",
    body: "",
    params: [],
    typeParamDocs: [],
    raises: [],
    members: [variant, field],
    examples: [],
    seeAlso: [],
    relationships: [],
  } as ApiSymbol;
  render(<SymbolPage symbol={symbol} links={{
    basePath: "",
    get: () => undefined,
    references: new Map(),
    relationships: [],
    symbol: (id, className, children) => <a href={`/api/${id}`} className={className}>{children}</a>,
    module: (_path, className, children) => <a href="/modules/universe" className={className}>{children}</a>,
  }} />);

  const variantRow = document.getElementById(variant.anchor)!;
  const fieldAnchor = document.getElementById(field.anchor)!;
  assert.ok(variantRow.contains(fieldAnchor), "the payload anchor belongs to the rendered variant");
  assert.equal(fieldAnchor.querySelector("code")?.textContent, "value: Int");
  assert.ok(screen.getByRole("link", { name: "Link to value payload" }));
});

test("type-system nodes are tab reachable, arrows move focus, and Enter/Space select visibly", async () => {
  const node = (id: string, kind: "class" | "metaclass") => ({
    id,
    identityKey: `identity:${id}`,
    kind,
    displayName: id,
    qualifiedName: `universe.${id}`,
    module: ["universe"],
    package: "universe",
  });
  const graph = graphSchema.parse({
    nodes: [node("Base", "class"), node("Child", "class"), node("ChildMeta", "metaclass")],
    edges: [
      { kind: "inherits", source: "Child", target: "Base", sourceEntityKey: "identity:Child", targetEntityKey: "identity:Base" },
      { kind: "metaclassOf", source: "Child", target: "ChildMeta", sourceEntityKey: "identity:Child", targetEntityKey: "identity:ChildMeta" },
    ],
    modes: ["object"],
  });
  render(<TypeSystemExplorer graph={graph} state={{ mode: "object", depth: 0 }} onState={() => {}} hrefFor={(id) => `/api/${id}`} />);

  const user = userEvent.setup();
  let focused = document.activeElement;
  for (let index = 0; index < 20 && !focused?.hasAttribute("data-node"); index++) {
    await user.tab();
    focused = document.activeElement;
  }
  assert.equal(focused?.getAttribute("data-node"), "Base", "Tab reaches the first graph node");
  assert.match(focused?.getAttribute("class") ?? "", /focus-visible/, "keyboard focus has a visible outline rule");
  await user.keyboard("{ArrowDown}");
  assert.equal(document.activeElement?.getAttribute("data-node"), "Child");
  await user.keyboard("{Enter}");
  assert.equal(screen.getByRole("button", { name: /Child, class/ }).getAttribute("aria-pressed"), "true");
  await user.keyboard("{ArrowDown}");
  assert.equal(document.activeElement?.getAttribute("data-node"), "ChildMeta");
  await user.keyboard(" ");
  assert.equal(screen.getByRole("button", { name: /ChildMeta, metaclass/ }).getAttribute("aria-pressed"), "true");
});
