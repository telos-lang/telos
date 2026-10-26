import type { TokenRole } from "./semantic-token.ts";

export type GroupRole =
  | "declaration"
  | "genericParameters"
  | "genericParameter"
  | "parameters"
  | "parameter"
  | "result"
  | "whereClause"
  | "constraint"
  | "productComponents"
  | "component"
  | "variantList"
  | "variant"
  | "payload"
  | "typeArguments"
  | "functionType";

export type SignatureElement =
  | { t: "tok"; role: TokenRole; text: string; ref?: string }
  | { t: "gs"; role: GroupRole }
  | { t: "ge" }
  | { t: "br"; flat: string };

export interface FormattedToken {
  role: TokenRole;
  text: string;
  ref?: string;
}

export interface FormattedLine {
  indent: number;
  tokens: FormattedToken[];
  text: string;
}

export type LayoutNode =
  | { type: "token"; role: TokenRole; text: string; ref?: string }
  | { type: "break"; flat: string }
  | { type: "group"; role: GroupRole; children: LayoutNode[] };

/**
 * Parses a flat element stream into a hierarchical group tree.
 */
export function parseElements(elements: SignatureElement[]): LayoutNode[] {
  const root: LayoutNode[] = [];
  const stack: { role: GroupRole; children: LayoutNode[] }[] = [];

  for (const el of elements) {
    if (el.t === "gs") {
      stack.push({ role: el.role, children: [] });
    } else if (el.t === "ge") {
      const top = stack.pop();
      if (!top) {
        throw new Error("Unbalanced GroupEnd in signature elements");
      }
      const groupNode: LayoutNode = {
        type: "group",
        role: top.role,
        children: top.children,
      };
      const parent = stack[stack.length - 1];
      if (parent) {
        parent.children.push(groupNode);
      } else {
        root.push(groupNode);
      }
    } else if (el.t === "tok") {
      const tokNode: LayoutNode = {
        type: "token",
        role: el.role,
        text: el.text,
        ref: el.ref,
      };
      const parent = stack[stack.length - 1];
      if (parent) {
        parent.children.push(tokNode);
      } else {
        root.push(tokNode);
      }
    } else if (el.t === "br") {
      const brNode: LayoutNode = {
        type: "break",
        flat: el.flat,
      };
      const parent = stack[stack.length - 1];
      if (parent) {
        parent.children.push(brNode);
      } else {
        root.push(brNode);
      }
    }
  }

  if (stack.length > 0) {
    throw new Error(`Unbalanced GroupStart in signature elements: ${stack.map((s) => s.role).join(", ")}`);
  }

  return root;
}

/**
 * Computes the flat width of a node or subtree (without breaking).
 */
export function flatWidth(node: LayoutNode): number {
  if (node.type === "token") {
    return node.text.length;
  }
  if (node.type === "break") {
    return node.flat.length;
  }
  let sum = 0;
  for (const child of node.children) {
    sum += flatWidth(child);
  }
  return sum;
}

/**
 * Computes the flat width of a list of nodes.
 */
export function flatWidths(nodes: LayoutNode[]): number {
  let sum = 0;
  for (const n of nodes) {
    sum += flatWidth(n);
  }
  return sum;
}

/**
 * Flattens nodes into tokens using their flat break representations.
 */
export function flattenNodes(nodes: LayoutNode[]): FormattedToken[] {
  const result: FormattedToken[] = [];
  for (const node of nodes) {
    if (node.type === "token") {
      result.push({ role: node.role, text: node.text, ref: node.ref });
    } else if (node.type === "break") {
      if (node.flat.length > 0) {
        result.push({ role: "space", text: node.flat });
      }
    } else {
      result.push(...flattenNodes(node.children));
    }
  }
  return result;
}

class LineBuilder {
  private lines: FormattedLine[] = [];
  private currentIndent: number = 0;
  private currentTokens: FormattedToken[] = [];
  private currentLength: number = 0;
  private indentSize: number;

  constructor(indentSize = 2) {
    this.indentSize = indentSize;
  }

  get currentColumn(): number {
    return this.currentIndent * this.indentSize + this.currentLength;
  }

  appendToken(role: TokenRole, text: string, ref?: string) {
    if (text.length === 0) return;
    this.currentTokens.push({ role, text, ref });
    this.currentLength += text.length;
  }

  newLine(nextIndent: number) {
    if (this.currentTokens.length > 0) {
      const indent = this.currentIndent;
      const tokens = this.currentTokens;
      const indentPrefix = " ".repeat(indent * this.indentSize);
      const lineText = indentPrefix + tokens.map((t) => t.text).join("");

      this.lines.push({
        indent,
        tokens,
        text: lineText,
      });

      this.currentTokens = [];
      this.currentLength = 0;
    }
    this.currentIndent = Math.max(0, nextIndent);
  }

  finish(): FormattedLine[] {
    if (this.currentTokens.length > 0 || this.lines.length === 0) {
      const indent = this.currentIndent;
      const tokens = this.currentTokens;
      const indentPrefix = " ".repeat(indent * this.indentSize);
      const lineText = indentPrefix + tokens.map((t) => t.text).join("");
      this.lines.push({
        indent,
        tokens,
        text: lineText,
      });
    }
    return this.lines;
  }
}

/**
 * Computes flat width from node start until the next break or end.
 */
function widthUntilNextBreak(nodes: LayoutNode[], startIndex: number): number {
  let w = 0;
  for (let i = startIndex; i < nodes.length; i++) {
    const node = nodes[i];
    if (!node || node.type === "break") break;
    w += flatWidth(node);
  }
  return w;
}

/**
 * Wraps a signature according to Wadler/Oppen greedy line breaking.
 *
 * @param elements Flat stream of tokens, groups, and break opportunities
 * @param maxWidth Monospace column width budget
 * @param indentSize Spaces per indent level (default 2)
 */
export function wrapSignature(elements: SignatureElement[], maxWidth: number, indentSize = 2): FormattedLine[] {
  const tree = parseElements(elements);
  const totalFlat = flatWidths(tree);

  // If entire signature fits on one line, return flat
  if (totalFlat <= maxWidth) {
    const tokens = flattenNodes(tree);
    const text = tokens.map((t) => t.text).join("");
    return [{ indent: 0, tokens, text }];
  }

  const builder = new LineBuilder(indentSize);

  function renderFlat(nodes: LayoutNode[]) {
    for (const node of nodes) {
      if (node.type === "token") {
        builder.appendToken(node.role, node.text, node.ref);
      } else if (node.type === "break") {
        if (node.flat.length > 0) {
          builder.appendToken("space", node.flat);
        }
      } else {
        renderFlat(node.children);
      }
    }
  }

  function renderGroup(group: LayoutNode & { type: "group" }, baseIndent: number) {
    const remainingOnLine = maxWidth - builder.currentColumn;
    const groupFlat = flatWidth(group);

    // If group fits flat on current line, render flat
    if (groupFlat <= remainingOnLine) {
      renderFlat(group.children);
      return;
    }

    // Special handling for WhereClause:
    // Once broken, place each constraint on its own line indented at baseIndent + 1
    if (group.role === "whereClause") {
      const whereIndent = baseIndent + 1;
      builder.newLine(whereIndent);

      for (let i = 0; i < group.children.length; i++) {
        const child = group.children[i];
        if (!child) continue;
        if (child.type === "token") {
          builder.appendToken(child.role, child.text, child.ref);
        } else if (child.type === "break") {
          builder.newLine(whereIndent);
        } else if (child.type === "group") {
          renderFlat(child.children);
        }
      }
      return;
    }

    // For parameters / productComponents:
    // Delimited group with break after open and before close
    if (group.role === "parameters" || group.role === "productComponents") {
      const childIndent = baseIndent + 1;
      for (let i = 0; i < group.children.length; i++) {
        const child = group.children[i];
        if (!child) continue;
        if (child.type === "break") {
          if (i === 0) {
            builder.newLine(childIndent);
          } else if (i === group.children.length - 1) {
            builder.newLine(baseIndent);
          } else {
            builder.newLine(childIndent);
          }
        } else if (child.type === "token") {
          builder.appendToken(child.role, child.text, child.ref);
        } else if (child.type === "group") {
          renderGroup(child, childIndent);
        }
      }
      return;
    }

    // Default group breaking:
    // Break direct breaks if necessary to fit in maxWidth
    for (let i = 0; i < group.children.length; i++) {
      const child = group.children[i];
      if (!child) continue;
      if (child.type === "token") {
        builder.appendToken(child.role, child.text, child.ref);
      } else if (child.type === "break") {
        const nextSegmentWidth = widthUntilNextBreak(group.children, i + 1);
        const nextChild = group.children[i + 1];
        const isWhere = nextChild?.type === "group" && nextChild.role === "whereClause";

        // If it is before WhereClause (and group broke), or if next segment exceeds line:
        if (isWhere || builder.currentColumn + child.flat.length + nextSegmentWidth > maxWidth) {
          builder.newLine(baseIndent + 1);
        } else {
          if (child.flat.length > 0) {
            builder.appendToken("space", child.flat);
          }
        }
      } else if (child.type === "group") {
        renderGroup(child, baseIndent);
      }
    }
  }

  for (const node of tree) {
    if (node.type === "token") {
      builder.appendToken(node.role, node.text, node.ref);
    } else if (node.type === "break") {
      builder.newLine(1);
    } else if (node.type === "group") {
      renderGroup(node, 0);
    }
  }

  return builder.finish();
}

/**
 * Convenience helper returning joined text lines.
 */
export function wrapSignatureToText(elements: SignatureElement[], maxWidth: number, indentSize = 2): string {
  const lines = wrapSignature(elements, maxWidth, indentSize);
  return lines.map((l) => l.text).join("\n");
}
