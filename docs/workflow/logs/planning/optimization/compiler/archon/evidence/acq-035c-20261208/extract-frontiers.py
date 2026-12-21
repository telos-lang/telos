"""Request-return native observations, not a portable authority codec."""
import json, sys, re
from pathlib import Path
e=Path(sys.argv[1]); d={}
for path in sorted((e/'ecom-catalog').glob('*build.json')):
    rows={}
    for s in json.loads(path.read_text())['spans']:
        t=s.get('tags',{})
        if 'acq_exact_native_edges' not in t: continue
        raw=t['acq_exact_native_edges'].splitlines()
        assert len(raw)==int(t['acq_edge_count'])
        assert all(re.search(r'observed=([0-9a-f]{32}) \| current=Some\(QueryFingerprint\(\1\)\)$',line) for line in raw)
        rows.setdefault(t['callable_key'],[]).append({
            'source_digest':t.get('acq_retained_source_digest'),
            'input_fingerprint':t.get('acq_input_fingerprint'),
            'product_fingerprint':t.get('acq_product_fingerprint'),
            'lifecycle':t.get('lifecycle'),
            'request_end_ns':s['start_offset_ns']+s['duration_ns'],
            'nonstructural':int(t['acq_nonstructural_edges']),
            'edges':raw,
        })
    assert len(rows)==3
    for rs in rows.values(): rs.sort(key=lambda r:r['request_end_ns'])
    d[path.name]=rows
a,b=[d[k] for k in sorted(d)]
for k in a:
    x,y=a[k][-1],b[k][-1]
    diffs={field:x[field]==y[field] for field in ('source_digest','input_fingerprint','product_fingerprint')}
    key=lambda s:s.split(' | observed=')[0]
    xedges,yedges={key(s):s for s in x['edges']},{key(s):s for s in y['edges']}
    diffs.update(native_keys_equal=xedges.keys()==yedges.keys(),native_edges_equal=xedges==yedges,
        native_keys_removed=sorted(xedges.keys()-yedges.keys()),native_keys_added=sorted(yedges.keys()-xedges.keys()),
        changed_fingerprints=sorted(k for k in xedges.keys()&yedges.keys() if xedges[k]!=yedges[k]))
    print(k, 'edges',len(x['edges']),'nonstructural',x['nonstructural'],json.dumps(diffs))
(e/'exact-native-frontiers.json').write_text(json.dumps(d,indent=2)+'\n')
