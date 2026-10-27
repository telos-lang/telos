import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { ALL_TOKEN_ROLES, tokenRoleClass } from "../src/components/docs/semantic/semantic-token-roles.ts";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const cssPath = path.resolve(__dirname, "../src/styles.css");
const cssContent = fs.readFileSync(cssPath, "utf-8");

function oklchToRgb(l: number, c: number, h: number): [number, number, number] {
  const rad = (h * Math.PI) / 180;
  const a = c * Math.cos(rad);
  const b = c * Math.sin(rad);

  const l_ = l + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = l - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = l - 0.0894841775 * a - 1.2914855480 * b;

  const l3 = l_ * l_ * l_;
  const m3 = m_ * m_ * m_;
  const s3 = s_ * s_ * s_;

  const rLinear = +4.0767434090 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3;
  const gLinear = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3;
  const bLinear = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3;

  return [rLinear, gLinear, bLinear];
}

function relLuminance(l: number, c: number, h: number): number {
  const [r, g, b] = oklchToRgb(l, c, h);
  return 0.2126 * Math.max(0, r) + 0.7152 * Math.max(0, g) + 0.0722 * Math.max(0, b);
}

function contrast(y1: number, y2: number): number {
  const max = Math.max(y1, y2);
  const min = Math.min(y1, y2);
  return (max + 0.05) / (min + 0.05);
}

function parseOklchVariables(content: string, selector: ":root" | ".dark"): Map<string, [number, number, number]> {
  const map = new Map<string, [number, number, number]>();
  const blockRegex = selector === ":root" ? /:root\s*\{([^}]+)\}/ : /\.dark\s*\{([^}]+)\}/;
  const match = content.match(blockRegex);
  if (!match || !match[1]) return map;

  const varRegex = /(--syntax-[\w-]+):\s*oklch\(\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)\s*\)/g;
  let varMatch: RegExpExecArray | null;
  while ((varMatch = varRegex.exec(match[1])) !== null) {
    const varName = varMatch[1];
    const lStr = varMatch[2];
    const cStr = varMatch[3];
    const hStr = varMatch[4];
    if (varName && lStr && cStr && hStr) {
      map.set(varName, [parseFloat(lStr), parseFloat(cStr), parseFloat(hStr)]);
    }
  }
  return map;
}

test("AT-UI-4: Every token role has a class mapping in semantic-token", () => {
  for (const role of ALL_TOKEN_ROLES) {
    assert.ok(role in tokenRoleClass, `Role ${role} missing from tokenRoleClass`);
    if (role !== "space") {
      assert.ok(tokenRoleClass[role].length > 0, `Role ${role} must have utility classes`);
    }
  }
});

test("AT-UI-2: No --syntax-* variable resolves to the error hue range in either theme", () => {
  const lightVars = parseOklchVariables(cssContent, ":root");
  const darkVars = parseOklchVariables(cssContent, ".dark");

  assert.ok(lightVars.size >= 11, `Expected at least 11 syntax variables in :root, found ${lightVars.size}`);
  assert.ok(darkVars.size >= 11, `Expected at least 11 syntax variables in .dark, found ${darkVars.size}`);

  // Error hue range in OKLCH is red / orange-red, hue in [10, 55] with chroma > 0.04
  for (const [name, [l, c, h]] of lightVars) {
    if (c > 0.04) {
      assert.ok(
        h < 10 || h > 55,
        `Variable ${name} in light mode has hue ${h} (chroma ${c}), falling into error hue range [10, 55]`,
      );
    }
  }

  for (const [name, [l, c, h]] of darkVars) {
    if (c > 0.04) {
      assert.ok(
        h < 10 || h > 55,
        `Variable ${name} in dark mode has hue ${h} (chroma ${c}), falling into error hue range [10, 55]`,
      );
    }
  }
});

test("AT-UI-3: Every --syntax-* colour meets WCAG AA contrast (>= 4.5:1) against code background", () => {
  const lightVars = parseOklchVariables(cssContent, ":root");
  const darkVars = parseOklchVariables(cssContent, ".dark");

  // Code background is --muted:
  // in light: oklch(0.965 0.004 260)
  // in dark: oklch(0.23 0.01 260)
  const lightCodeBgY = relLuminance(0.965, 0.004, 260);
  const darkCodeBgY = relLuminance(0.23, 0.01, 260);

  for (const [name, [l, c, h]] of lightVars) {
    const y = relLuminance(l, c, h);
    const cr = contrast(y, lightCodeBgY);
    assert.ok(
      cr >= 4.5,
      `Variable ${name} in light mode fails WCAG AA: contrast is ${cr.toFixed(2)}:1 (< 4.5:1)`,
    );
  }

  for (const [name, [l, c, h]] of darkVars) {
    const y = relLuminance(l, c, h);
    const cr = contrast(y, darkCodeBgY);
    assert.ok(
      cr >= 4.5,
      `Variable ${name} in dark mode fails WCAG AA: contrast is ${cr.toFixed(2)}:1 (< 4.5:1)`,
    );
  }
});
