#!/usr/bin/env python3
"""Report admission and callable import identity from detailed ACQ-020 spans.

Equal portable context is a reuse candidate, not evidence of native lineage
compatibility or authorization to bypass admission.
"""
import argparse
import collections
import json
from pathlib import Path

SET = 'artifact.admission.set'
DECODE = 'artifact.admission.decode'
GEN = 'artifact.admission.semantic_generation'
CALL = 'artifact.semantic_import.callable_analyses'
UNIVERSE = 'universe_artifact.section_validation'


def analyze(path, strict):
    report = json.loads(path.read_text())
    spans = report['spans']
    by_id = {s['id']: s for s in spans}
    assert len(by_id) == len(spans), 'duplicate span IDs'
    def ancestry(s):
        seen = {s['id']}
        while s.get('parent_id') is not None:
            s = by_id[s['parent_id']]
            assert s['id'] not in seen, 'cyclic ancestry'
            seen.add(s['id'])
            yield s
    def parent(s, phase):
        return next((p for p in ancestry(s) if p['phase'] == phase), None)
    def tags(s):
        return s.get('tags', {}) if s else {}
    rows = []
    summary = collections.defaultdict(lambda: dict(decodes=0, decode_ms=0., stages=0, stage_ms=0., imports=0, import_ms=0.))
    candidate_groups = collections.defaultdict(list)
    full_groups = collections.defaultdict(list)
    for s in sorted(spans, key=lambda s: s['start_offset_ns']):
        phase = s['phase']
        if phase not in (DECODE, GEN, CALL):
            continue
        a = parent(s, SET)
        g = s if phase == GEN else parent(s, GEN)
        u = parent(s, UNIVERSE)
        at, gt, ut, st = tags(a), tags(g), tags(u), tags(s)
        digest = st.get('artifact_digest') or gt.get('artifact_digest') or ut.get('artifact_digest')
        if strict and s['outcome'] == 'success':
            assert digest, f'missing artifact identity for {phase} {s["id"]}'
            if phase == CALL:
                assert (g is not None and a is not None) or u is not None, f'unattributed import {s["id"]}'
                assert 'callable_records' in st and 'expression_records' in st, f'missing import counts {s["id"]}'
        key = digest or '<unattributed>'
        ms = s['duration_ns'] / 1e6
        count_key, time_key = {DECODE: ('decodes', 'decode_ms'), GEN: ('stages', 'stage_ms'), CALL: ('imports', 'import_ms')}[phase]
        summary[key][count_key] += 1
        summary[key][time_key] += ms
        row = dict(id=s['id'], phase=phase, outcome=s['outcome'], elapsed_ms=ms, artifact_digest=digest,
                   package=gt.get('package') or st.get('package') or ('Universe' if u else None),
                   admission_id=a['id'] if a else None, publishing_digest=at.get('publishing_digest'),
                   universe_digest=at.get('universe_digest') or ut.get('artifact_digest'),
                   ordered_package_prefix=gt.get('ordered_package_prefix'),
                   input_order=at.get('input_order'), admission_order=at.get('admission_order'),
                   limits=at.get('limits') or ut.get('limits'), project_claims=at.get('project_claims'),
                   type_count_before=gt.get('type_count_before'), static_count_before=gt.get('static_count_before'),
                   generation_tags=gt, span_tags=st,
                   ancestry=list(reversed([p['phase'] for p in ancestry(s)])))
        rows.append(row)
        if phase == CALL and g and s['outcome'] == 'success':
            candidate = tuple(row[k] for k in ('artifact_digest', 'universe_digest', 'ordered_package_prefix', 'limits', 'type_count_before', 'static_count_before'))
            candidate_groups[candidate].append(row)
            full_groups[candidate + tuple(row[k] for k in ('publishing_digest', 'input_order', 'admission_order', 'project_claims'))].append(row)
    def groups(d):
        return [dict(import_span_ids=[r['id'] for r in rs], artifact_digest=rs[0]['artifact_digest'],
                     import_ms=sum(r['elapsed_ms'] for r in rs), later_import_ms=sum(r['elapsed_ms'] for r in rs[1:]))
                for rs in d.values() if len(rs) > 1]
    sets = [dict(id=s['id'], elapsed_ms=s['duration_ns']/1e6, outcome=s['outcome'], tags=tags(s)) for s in spans if s['phase'] == SET]
    return dict(report=str(path), admission_sets=sets, by_artifact=dict(summary), rows=rows,
                matching_portable_prefix_candidates=groups(candidate_groups), matching_full_tag_context_candidates=groups(full_groups))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('reports', nargs='+', type=Path)
    p.add_argument('--check', action='store_true')
    args = p.parse_args()
    print(json.dumps([analyze(path, args.check) for path in args.reports], indent=2))


if __name__ == '__main__':
    main()
