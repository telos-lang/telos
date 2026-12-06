#!/usr/bin/env python3
"""Diagnostic ARM64 Mach-O comparison of the actual stripped M6 interpreter.

Locate the baseline region by bytecode fetch/dispatch, then compare the layout
arm at a unique matching prologue. A report is not a proof of semantic identity:
external PC-relative references need review, including data and callees.
"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess


def function_starts(path):
    out = subprocess.check_output(["xcrun", "llvm-objdump", "--macho", "--function-starts", str(path)], text=True)
    return [int(line, 16) for line in out.splitlines() if re.fullmatch(r"[0-9a-fA-F]{16}", line)]


class Image:
    def __init__(self, path):
        self.path = Path(path)
        self.data = self.path.read_bytes()
        magic, cpu, _, _, ncmds, _, _, _ = struct.unpack_from("<8I", self.data)
        if (magic, cpu) != (0xfeedfacf, 0x0100000c):
            raise ValueError("requires a thin little-endian ARM64 Mach-O")
        self.segments = []
        off = 32
        for _ in range(ncmds):
            cmd, size = struct.unpack_from("<II", self.data, off)
            if cmd == 0x19:  # LC_SEGMENT_64
                name, vmaddr, vmsize, fileoff, filesize = struct.unpack_from("<16s4Q", self.data, off + 8)
                self.segments.append((name.rstrip(b"\0").decode(), vmaddr, filesize, fileoff))
            off += size
        self.starts = function_starts(self.path)

    def read(self, address, size):
        for _, start, length, offset in self.segments:
            if start <= address and address + size <= start + length:
                i = offset + address - start
                return self.data[i:i+size]
        raise ValueError(f"unmapped file range {address:#x}+{size:#x}")

    def region(self, start):
        i = self.starts.index(start)
        return self.read(start, self.starts[i+1] - start)

    def sha256(self):
        return hashlib.sha256(self.data).hexdigest()


def signed(value, bits):
    return value - (1 << bits) if value & (1 << (bits-1)) else value


def normalized(word, pc, start, end):
    """Keep local branch distances, register operands, opcodes and immediates.

    Only mask ADRP page displacements and external direct B/BL displacements.
    The caller separately records every relocated reference. No arbitrary ADD,
    load, or conditional-branch immediate is erased.
    """
    if word & 0x9f000000 == 0x90000000:
        imm = ((word >> 5) & 0x7ffff) << 2 | ((word >> 29) & 3)
        return word & 0x9f00001f, ("adrp", (pc & ~0xfff) + (signed(imm, 21) << 12))
    if word & 0x7c000000 == 0x14000000:
        target = pc + (signed(word & 0x3ffffff, 26) << 2)
        if not start <= target < end:
            return word & 0xfc000000, ("external_bl" if word & 0x80000000 else "external_b", target)
    return word, None


def words(data):
    return [x[0] for x in struct.iter_unpack("<I", data)]


def dispatch_table(image, start, offset, count):
    # This baseline's compiler emits ADRP/ADD/ADR/LDRH/ADD/BR. Verify
    # the precise register/dataflow pattern rather than guessing table bytes.
    pc = start + offset
    adrp, add, adr, ldrh, scale, branch = words(image.read(pc, 24))
    if (adrp & 0x9f00001f != 0x9000000a or add & 0xffc003ff != 0x9100014a
            or adr & 0x9f00001f != 0x10000008
            or (ldrh, scale, branch) != (0x78797949, 0x8b090908, 0xd61f0100)):
        raise ValueError(f"unexpected dispatch sequence at {pc:#x}")
    _, page = normalized(adrp, pc, start, start+len(image.region(start)))[1]
    table = page + ((add >> 10) & 0xfff)
    imm = ((adr >> 5) & 0x7ffff) << 2 | ((adr >> 29) & 3)
    origin = pc + 8 + signed(imm,21)
    entries = list(struct.unpack(f"<{count}H", image.read(table, count*2)))
    relative_targets = [origin-start+4*entry for entry in entries]
    if not all(0 <= target < len(image.region(start)) for target in relative_targets):
        raise ValueError("dispatch table target outside interpreter")
    return {"table_address":hex(table),"origin":hex(origin),"count":count,"relative_targets":relative_targets}


def compare(base, layout, start, other=None, dispatch_offset=None, opcode_count=None):
    left = base.region(start)
    prefix = left[:64]
    candidates = [p for p in layout.starts if layout.read(p, len(prefix)) == prefix] if other is None else [other]
    if len(candidates) != 1:
        raise ValueError(f"expected unique matching interpreter prologue, found {len(candidates)}: {[hex(p) for p in candidates]}")
    other = candidates[0]
    right = layout.region(other)
    a, b = words(left), words(right)
    # Alignment padding may trail a function, not occur in its body.
    while a and a[-1] == 0xd503201f:
        a.pop()
    while b and b[-1] == 0xd503201f:
        b.pop()
    differences, refs = [], []
    for i, (x, y) in enumerate(zip(a, b)):
        nx, rx = normalized(x, start+i*4, start, start+len(a)*4)
        ny, ry = normalized(y, other+i*4, other, other+len(b)*4)
        if nx != ny or (rx is None) != (ry is None) or (rx and ry and rx[0] != ry[0]):
            differences.append({"offset": hex(i*4), "base": hex(x), "layout": hex(y)})
        if rx or ry:
            refs.append({"offset": hex(i*4), "base": rx, "layout": ry})
    external = [r for r in refs if r['base'] and r['layout'] and r['base'][0].startswith('external') and r['layout'][0].startswith('external')]
    forward, reverse = collections.defaultdict(set), collections.defaultdict(set)
    for r in external:
        x, y = r['base'][1], r['layout'][1]
        forward[x].add(y)
        reverse[y].add(x)
    inconsistent = any(len(v) != 1 for v in (*forward.values(), *reverse.values()))
    tables = None
    if dispatch_offset is not None:
        ta = dispatch_table(base,start,dispatch_offset,opcode_count)
        tb = dispatch_table(layout,other,dispatch_offset,opcode_count)
        tables = {"base":ta,"layout":tb,"relative_targets_match":ta["relative_targets"]==tb["relative_targets"]}
    return {"base_sha256": base.sha256(), "layout_sha256": layout.sha256(),
            "base_start": hex(start), "layout_start": hex(other), "displacement_bytes": other-start,
            "base_mod64": start%64, "layout_mod64": other%64,
            "base_body_words": len(a), "layout_body_words": len(b),
            "normalized_difference_count": len(differences), "differences": differences,
            "external_reference_mapping_inconsistent": inconsistent, "relocated_references": refs,
            "normalized_body_match": len(a)==len(b) and not differences and not inconsistent,
            "dispatch_tables": tables,
            "disclaimer": "Diagnostic only: validate relocated data/callee identities and dispatch tables before classifying layout as inert."}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--base", type=Path, required=True)
    ap.add_argument("--layout", type=Path, required=True)
    ap.add_argument("--base-start", type=lambda x:int(x,0), required=True)
    ap.add_argument("--layout-start", type=lambda x:int(x,0))
    ap.add_argument("--dispatch-offset", type=lambda x:int(x,0))
    ap.add_argument("--opcode-count",type=int)
    ap.add_argument("--output", type=Path, required=True)
    args = ap.parse_args()
    if (args.dispatch_offset is None) != (args.opcode_count is None) or (args.opcode_count is not None and args.opcode_count <= 0):
        ap.error("provide --dispatch-offset and a positive --opcode-count together")
    report = compare(Image(args.base), Image(args.layout), args.base_start, args.layout_start, args.dispatch_offset, args.opcode_count)
    with args.output.open("x") as out:
        json.dump(report,out,indent=2)
    print({k:v for k,v in report.items() if k not in ('differences','relocated_references','dispatch_tables')})
    if report['dispatch_tables']:
        print('dispatch relative targets match:', report['dispatch_tables']['relative_targets_match'])
    if not report['normalized_body_match'] or (report['dispatch_tables'] and not report['dispatch_tables']['relative_targets_match']):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
