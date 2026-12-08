"""Compare live observed frontier identities at final Ready return."""
import json,sys,re
from pathlib import Path
e=Path(sys.argv[1])
old=e.parent/'acq-035c-20261208'/'exact-native-frontiers.json'
prior=json.loads(old.read_text())
runs={}
for p in sorted((e/'ecom').glob('*build.json')):
    rows={}
    for s in json.loads(p.read_text())['spans']:
        t=s.get('tags',{})
        if 'acq_exact_native_edges' not in t:continue
        raw=t['acq_exact_native_edges'].splitlines()
        assert len(raw)==int(t['acq_edge_count'])
        assert all(re.search(r'observed=([0-9a-f]{32}) \| current=Some\(QueryFingerprint\(\1\)\)$',x) for x in raw)
        rows.setdefault(t['callable_key'],[]).append(dict(source_digest=t.get('acq_retained_source_digest'), input_fingerprint=t.get('acq_input_fingerprint'),product_fingerprint=t.get('acq_product_fingerprint'),request_end_ns=s['start_offset_ns']+s['duration_ns'],nonstructural=int(t['acq_nonstructural_edges']),edges=raw))
    assert len(rows)==3
    for rs in rows.values():rs.sort(key=lambda r:r['request_end_ns'])
    runs[p.name]=rows
assert len(runs)==2
def diff(runs):
    # Explicit cold then edited; glob ordering can put E1 before W1.
    w=next(v for k,v in runs.items() if k.startswith('W1'))
    e=next(v for k,v in runs.items() if k.startswith('E1'))
    assert w.keys()==e.keys()
    def keys(r):return {s.split(' | observed=')[0]:s for s in r['edges']}
    out={}
    for k in w:
        a,b=w[k][-1],e[k][-1]
        x,y=keys(a),keys(b)
        out[k]=dict(edge_count_cold=len(x),edge_count_edit=len(y),source_equal=a['source_digest']==b['source_digest'],input_equal=a['input_fingerprint']==b['input_fingerprint'],product_equal=a['product_fingerprint']==b['product_fingerprint'],removed=sorted(x.keys()-y.keys()),added=sorted(y.keys()-x.keys()),changed=sorted(k for k in x.keys()&y.keys() if x[k]!=y[k]))
    return out
before,after=diff(prior),diff(runs)
for k,d in after.items():
    print(k)
    print("  before changed",before[k]['changed'])
    print("  after",json.dumps(d))
(e/'frontier-comparison.json').write_text(json.dumps(dict(before=before,after=after),indent=2)+'\n')
(e/'exact-native-frontiers.json').write_text(json.dumps(runs,indent=2)+'\n')
