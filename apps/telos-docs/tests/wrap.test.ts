import test from "node:test";
import assert from "node:assert/strict";
import { wrapSignature, wrapSignatureToText, type SignatureElement } from "../src/components/docs/semantic/wrap.ts";

export const constrainedNewElements: SignatureElement[] = [
  { t: "gs", role: "declaration" },
  { t: "tok", role: "member", text: "new" },
  { t: "tok", role: "punctuation", text: "(" },
  { t: "gs", role: "parameters" },
  { t: "br", flat: "" },
  { t: "gs", role: "parameter" },
  { t: "tok", role: "parameter", text: "_" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "parameter", text: "upstream" },
  { t: "tok", role: "punctuation", text: ":" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "typeParameter", text: "I" },
  { t: "ge" }, // parameter 1
  { t: "tok", role: "punctuation", text: "," },
  { t: "br", flat: " " },
  { t: "gs", role: "parameter" },
  { t: "tok", role: "parameter", text: "_" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "parameter", text: "mapper" },
  { t: "tok", role: "punctuation", text: ":" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "punctuation", text: "(" },
  { t: "tok", role: "punctuation", text: "<" },
  { t: "tok", role: "typeParameter", text: "I" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "keyword", text: "as" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "nominalType", text: "Iterator" },
  { t: "tok", role: "punctuation", text: ">::" },
  { t: "tok", role: "member", text: "Item" },
  { t: "tok", role: "punctuation", text: ")" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "operator", text: "->" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "typeParameter", text: "U" },
  { t: "ge" }, // parameter 2
  { t: "br", flat: "" },
  { t: "ge" }, // parameters
  { t: "tok", role: "punctuation", text: ")" },
  { t: "br", flat: " " },
  { t: "gs", role: "result" },
  { t: "tok", role: "operator", text: "->" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "receiver", text: "Self" },
  { t: "ge" }, // result
  { t: "br", flat: " " },
  { t: "gs", role: "whereClause" },
  { t: "tok", role: "keyword", text: "where" },
  { t: "tok", role: "space", text: " " },
  { t: "gs", role: "constraint" },
  { t: "tok", role: "typeParameter", text: "I" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "operator", text: "|=" },
  { t: "tok", role: "space", text: " " },
  { t: "tok", role: "nominalType", text: "Iterator" },
  { t: "ge" }, // constraint
  { t: "ge" }, // whereClause
  { t: "ge" }, // declaration
];

test("AT-UI-1: Short signature stays on one line", () => {
  const shortSig: SignatureElement[] = [
    { t: "gs", role: "declaration" },
    { t: "tok", role: "member", text: "next" },
    { t: "tok", role: "punctuation", text: "()" },
    { t: "tok", role: "space", text: " " },
    { t: "tok", role: "operator", text: "->" },
    { t: "tok", role: "space", text: " " },
    { t: "tok", role: "nominalType", text: "Option" },
    { t: "tok", role: "punctuation", text: "<" },
    { t: "tok", role: "typeParameter", text: "Item" },
    { t: "tok", role: "punctuation", text: ">" },
    { t: "ge" },
  ];

  const lines = wrapSignature(shortSig, 80);
  assert.equal(lines.length, 1);
  assert.equal(lines[0]?.text, "next() -> Option<Item>");
});

test("AT-UI-1: Width 120 keeps constrained new on one line", () => {
  const text = wrapSignatureToText(constrainedNewElements, 120);
  assert.equal(
    text,
    "new(_ upstream: I, _ mapper: (<I as Iterator>::Item) -> U) -> Self where I |= Iterator",
  );
});

test("AT-UI-1: Width 80 breaks whereClause onto new line", () => {
  const lines = wrapSignature(constrainedNewElements, 80);
  assert.equal(lines.length, 2);
  assert.equal(
    lines[0]?.text,
    "new(_ upstream: I, _ mapper: (<I as Iterator>::Item) -> U) -> Self",
  );
  assert.equal(lines[1]?.text, "  where I |= Iterator");
});

test("AT-UI-1: Width 50 breaks parameters and whereClause onto separate lines", () => {
  const lines = wrapSignature(constrainedNewElements, 50);
  assert.equal(lines.length, 5);
  assert.equal(lines[0]?.text, "new(");
  assert.equal(lines[1]?.text, "  _ upstream: I,");
  assert.equal(lines[2]?.text, "  _ mapper: (<I as Iterator>::Item) -> U");
  assert.equal(lines[3]?.text, ") -> Self");
  assert.equal(lines[4]?.text, "  where I |= Iterator");
});

test("AT-UI-1: WhereClause with multiple constraints places each constraint on its own line when broken", () => {
  const multiConstraint: SignatureElement[] = [
    { t: "gs", role: "declaration" },
    { t: "tok", role: "member", text: "process" },
    { t: "tok", role: "punctuation", text: "()" },
    { t: "br", flat: " " },
    { t: "gs", role: "whereClause" },
    { t: "tok", role: "keyword", text: "where" },
    { t: "tok", role: "space", text: " " },
    { t: "gs", role: "constraint" },
    { t: "tok", role: "typeParameter", text: "I" },
    { t: "tok", role: "space", text: " " },
    { t: "tok", role: "operator", text: "|=" },
    { t: "tok", role: "space", text: " " },
    { t: "tok", role: "nominalType", text: "Iterator" },
    { t: "ge" },
    { t: "br", flat: ", " },
    { t: "gs", role: "constraint" },
    { t: "tok", role: "typeParameter", text: "U" },
    { t: "tok", role: "space", text: " " },
    { t: "tok", role: "operator", text: "|=" },
    { t: "tok", role: "space", text: " " },
    { t: "tok", role: "nominalType", text: "Display" },
    { t: "ge" },
    { t: "ge" }, // whereClause
    { t: "ge" }, // declaration
  ];

  // Flat fits in 80: "process() where I |= Iterator, U |= Display" (44 chars)
  const flatText = wrapSignatureToText(multiConstraint, 60);
  assert.equal(flatText, "process() where I |= Iterator, U |= Display");

  // At width 30: whereClause must break and each constraint must be on its own line
  const brokenLines = wrapSignature(multiConstraint, 30);
  assert.equal(brokenLines.length, 3);
  assert.equal(brokenLines[0]?.text, "process()");
  assert.equal(brokenLines[1]?.text, "  where I |= Iterator");
  assert.equal(brokenLines[2]?.text, "  U |= Display");
});
