import json, os
S = os.environ["S"]
T = "class Probe { Self.check(_ s: {S}) -> {T} { s } }\n"
rows = []
def add(key, probe, gate, desc, src, multi=False):
    rows.append({"file": key.split("_")[0] + "-rows.md", "probe": probe, "title": desc, "gate": gate, "n": 0,
                 "key": key, "src": src, "line": 0, "multi": multi})
def sub(s, t):
    return T.replace("{S}", s).replace("{T}", t)

# LS-01 pack matrix
ls01 = [
 ("Pack<Int, Int>", "Pack<*: Int>"), ("Pack<Int, x: Int>", "Pack<***: Any>"), ("Pack<*: Int>", "Pack<***: Any>"),
 ("Pack<*: Int>", "Pack<Int>"), ("Pack<x: Int, y: Int>", "Pack<y: Int, x: Int>"),
 ("Pack<x: Int, y: Int>", "Pack<x: Int, **: Int>"), ("Pack<x: Int, y: Int>", "Pack<y: Int, **: Int>"),
 ("Pack<Int>", "Pack<*: ...>"), ("Pack<***: ...>", "Pack<***: Any>"), ("Pack<Int>", "Pack<Number>"),
 ("Pack<*: Int>", "Pack<**: Int>")]
for i, (s, t) in enumerate(ls01, 1):
    add(f"LS01-{i:02d}", "LS-01", "C, dev check", f"{s} <: {t}", sub(s, t))
# LS-02 tuple parity (mapping Pack<...> -> tuple spelling)
ls02 = [
 ("(Int, Int)", "(*: Int)"), ("(Int, x: Int)", "(*: Any, **: Any)"), ("(*: Int)", "(*: Any, **: Any)"),
 ("(*: Int)", "(Int,)"), ("(x: Int, y: Int)", "(y: Int, x: Int)"), ("(x: Int, y: Int)", "(x: Int, **: Int)"),
 ("(x: Int, y: Int)", "(y: Int, **: Int)"), ("(Int,)", "(*: ...)"), ("(*: ..., **: ...)", "(*: Any, **: Any)"),
 ("(Int,)", "(Number,)"), ("(*: Int)", "(**: Int)")]
for i, (s, t) in enumerate(ls02, 1):
    add(f"LS02-{i:02d}", "LS-02", "C, dev check", f"{s} <: {t}", sub(s, t))
# LS-03 subtype rows
ls03 = [("(*: Any)", "(*: ...)"), ("(*: ...)", "(*: Any)"), ("{ **: Any }", "{ ... }"), ("{ ... }", "{ **: Any }"),
        ("{ ... }", "{ x?: Any, ... }"), ("{ **: Any }", "{ x?: Any, ... }")]
for i, (s, t) in enumerate(ls03, 1):
    add(f"LS03-{i:02d}", "LS-03", "C, dev check", f"{s} <: {t}", sub(s, t))
# LS-04 record triples: check A<:B, B<:C, A<:C
ls04 = [("{}", "{x?: Int}", "{x?: Int, ...}"), ("{x: Int}", "{x?: Int}", "{x?: Number}"),
        ("{x: Int, **: String}", "{**: Int | String}", "{x?: Int | String, ...}"),
        ("{x: Int, y: String}", "{x: Int, ...}", "{...}"), ("{x: Int}", "{x: Int, ...}", "{x: Int, y?: String, ...}")]
for i, (a, b, c) in enumerate(ls04, 1):
    add(f"LS04-{i:02d}a", "LS-04", "C, dev check", f"{a} <: {b}", sub(a, b))
    add(f"LS04-{i:02d}b", "LS-04", "C, dev check", f"{b} <: {c}", sub(b, c))
    add(f"LS04-{i:02d}c", "LS-04", "C, dev check", f"{a} <: {c}", sub(a, c))
# TP-01 spread source matrix (check + run)
tp = [("*", "(1, 2)"), ("*", "()"), ("*", "[1, 2]"), ("*", "Pack(1, 2)"), ("**", "(x: 1)"), ("**", "{x: 1}"),
      ("**", "Map { x: 1 }"), ("**", "Pack(x: 1)"), ("***", "(1, x: 2)"), ("***", "()"), ("***", "Pack(1, x: 2)"), ("***", "[1]")]
for i, (m, src) in enumerate(tp, 1):
    prog = ("class C {\n  pos(*xs: Dynamic) -> Int { xs.size }\n  lab(**xs: Dynamic) -> Int { xs.size }\n"
            "  all(***xs: Dynamic) -> Int { xs.size }\n}\n")
    call = {"*": f"C.new().pos(*{src})", "**": f"C.new().lab(**{src})", "***": f"C.new().all(***{src})"}[m]
    add(f"TP01-{i:02d}", "TP-01", "C, dev check and dev run", f"{m} from {src}", prog + f"System.print({call})\n")
# NV-04 Unit identity rows (setup, S, T)
nv = [("", "Tuple<>", "Unit"), ("", "()", "Unit"),
      ("type T<*P> = Tuple<*P>\n", "T<>", "Unit"), ("type Q<*P> = Pack<*P>\n", "Q<>", "Unit"),
      ("type Q<*P> = Pack<*P>\n", "Q<>", "Pack<>"), ("", "Unit", "(*: Int)"), ("", "Unit", "(...)"),
      ("", "Pack<>", "Pack<*: Int>"), ("", "{}", "Unit"), ("", "Unit", "{ ... }")]
for i, (setup, s, t) in enumerate(nv, 1):
    add(f"NV04-{i:02d}", "NV-04", "C, dev check", f"{s} <: {t}", setup + sub(s, t))
# II-04 Pack surface, one file per expression
ii = ["Pack(1, 2).size", "Pack(1, 2).isEmpty", "Pack(1, 2).count", "Pack(1, 2).contains(1)",
      "Pack(1, 2).startsWith(Pack(1))", "Pack(1, 2).filter(|x| { x > 1 })", "Pack(1, 2).each(|x| { System.print(x) })"]
for i, e in enumerate(ii, 1):
    add(f"II04-{i:02d}", "II-04", "C, dev run", e, f"System.print({e})\n")
add("II04-08", "II-04", "C, dev run", "for v in Pack(1, 2)", "for v in Pack(1, 2) { System.print(v) }\n")
# PS-01/02 etc are blocks already; II-02 is a block.
json.dump(rows, open(S + "/rowblocks.json", "w"), indent=1)
print(len(rows), "row blocks")
