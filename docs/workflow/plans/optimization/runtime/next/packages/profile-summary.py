"""Aggregate named stack groups. Each cell keeps its own sample count and policy."""
import csv
from pathlib import Path
import json
import re

out=Path(__file__).resolve().parent
primary=out.parent/'priority-0'
paths={'pricing':primary,**{key:out/'profiles'/key for key in ('scan','cell','slots')}}
lines=[]
for key,path in paths.items():
    policies=('supervised','unrestricted')
    def groups(file):
        rows=list(csv.DictReader((path/(file+'.csv')).open()))
        return {policy:{row.get('group',row.get('subject')):row for row in rows if row['policy']==policy}
                for policy in policies}
    parts,work=groups('stack-partition'),groups('stack-work')
    ids=[]
    for policy in policies:
        part,w=parts[policy],work[policy]
        info=json.loads((path/('sample-'+policy+'.json')).read_text())
        assert info['status']==info['sample_status']==0
        assert info['start_margin_ns']>0 and info['end_margin_ns']>0
        assert '1 passed, 0 failed' in info['stdout']
        [ident]=re.findall('BENCH_CONTROL '+policy+' ([a-f0-9]+)',info['stderr'])
        assert ident in info['stdout']
        ids.append((ident,info['sha256'],info.get('artifact')))
        n=int(w['typing_union']['samples'])
        assert sum(int(x['hits']) for x in part.values())==n
        def hits(name):
            return int(part.get(name,{}).get('hits',0))
        assert int(w['typing_union']['hits'])==hits('metadata_predicate')+hits('conformance_resolution')
        row=[key,policy,n,hits('metadata_predicate'),hits('conformance_resolution')]
        row.extend(int(w[name][column]) for name,column in [
            ('typing_union','hits'),('identity','hits'),('layout','hits'),('inherent_domain','hits'),
            ('receiver_type','outside_two_typing_paths'),('clone_union','outside_two_typing_paths'),
            ('allocator','hits'),('allocator','outside_two_typing_paths')])
        print(key,policy,n,*[round(v*100/n,2) for v in row[3:]])
        lines.append(row)
    assert ids[0]==ids[1]
with (out/'profile-summary.csv').open('w') as f:
    table=csv.writer(f,lineterminator='\n')
    table.writerow('row policy samples predicate conformance typing_union identity layout inherent_domain receiver_outside clones_outside allocator allocator_outside'.split())
    table.writerows(lines)
