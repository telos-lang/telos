"""Check saved build identities, workload results and comparison structure."""
import csv
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from observations import OUT, ROWS, S, U, records, validated, unique

assert __debug__
file='telos-core/src/typing/runtime_conformance.rs'
def manifest(arm):
    return {x['path']:x['sha256'] for x in csv.DictReader((OUT/('inputs-'+arm+'.csv')).open())}

def inv(name):
    return json.loads((OUT/'inventory'/(name+'.json')).read_text())


def verify(live=False):
    a,b = manifest('before'),manifest('after')
    assert a.keys()==b.keys() and [p for p in a if a[p]!=b[p]]==[file]
    if live:
        assert sha256(Path(file).read_bytes()).hexdigest()==b[file]
        subprocess.run(['git','apply','--reverse','--check',OUT/'implementation.patch'],check=True)
        subprocess.run(['git','diff','--check','HEAD','--',file],check=True)
        subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true','--check',file],check=True)
    print(len(a),'build inputs. Only',file,'changed.')
    guests=json.loads((OUT/'guest-inputs.json').read_text())
    assert guests['artifacts/universe.telosc']==a['artifacts/universe.telosc']
    tests={}
    for key in ('lib','core'):
        s=(OUT/('focused-'+key+'.txt')).read_text()
        assert b[file] in s
        [n]=re.findall(r'test result: ok. (\d+) passed; 0 failed;',s)
        tests[key]=int(n)
        assert tests[key]>0
    print('Rust tests',tests)
    release={}
    for arm in ('before','after','probe'):
        s=(OUT/('build-'+arm+'.txt')).read_text()
        release[arm]=unique(re.findall(r'^([0-9a-f]{64})  \S+/bin/'+arm+'$',s,re.M))
        if arm!='probe':
            assert manifest(arm)[file] in s and 'Finished `release` profile' in s
    assert len(set(release.values()))==3
    assert unique(e['binary'] for e in validated('differential'))==release['probe']
    full=[]
    for arm in ('before','after'):
        [attempt]=records('full-'+arm)
        assert attempt['binary']==release[arm] and attempt['status']==1
        assert 'prototype 367 instruction 105 has invalid Tuple projection authority' in attempt['stderr']
        assert 'BENCH_CONTROL' not in attempt['stderr']
        full.append(attempt['stderr'].splitlines()[:3])
        tests=validated('test-'+arm)
        assert [x['row'] for x in tests]==['generic','scan','cell','slots','enterprise']
        assert sum(x['passed'] for x in tests)==85
        parity=validated('parity-'+arm)
        assert [(x['row'],x['policy']) for x in parity]==[(r,p) for r in ('fiscal','enterprise','stress') for p in (S,U)]
        assert all(x['binary']==release[arm] for x in tests+parity)
        print(arm,'85 guest tests and 6 assertion windows. Full Ecom failed before execution.')
    assert full[0]==full[1]
    for key in ('test','parity'):
        def outcome(arm):
            return [(e['row'],e['policy'],e['unit'],e['lock'],e.get('provider'),e.get('test_id'),e.get('passed')) for e in validated(key+'-'+arm)]
        assert outcome('before')==outcome('after')
    base=inv('parity-before-end-before')
    assert base==inv('parity-after-end-after')
    count=0
    for stage in ('aa','pairs','repeat-aa','repeat'):
        events=validated(stage)
        assert all(e['binary']==release[e['arm']] for e in events)
        assert all(e['kind']=='bench' for e in events)
        if stage.endswith('aa'):
            assert all(e['arm']=='before' for e in events)
        for arm in set(e['arm'] for e in events):
            for when in ('start','end'):
                assert inv('-'.join([stage,when,arm]))==base,(stage,when,arm)
        count+=len(events)
    print(count,'timing windows with matching builds and unchanged inventories of',len(base),'guest artifacts and locks')
    profiles=[]
    for arm in ('before','after'):
        link=(OUT/('link-'+arm+'.txt')).read_text()
        for policy in (S,U):
            sample=json.loads((OUT/'profiles'/arm/('sample-'+policy+'.json')).read_text())
            assert sample['status']==sample['sample_status']==0
            assert min(sample['start_margin_ns'],sample['end_margin_ns'])>0
            assert sample['sha256'] in link and release[arm] in link and sample['sha256']!=release[arm]
            profiles.append((sample['test_id'],sample['artifact'],sample['guest']))
    assert all(x==profiles[0] for x in profiles)
    print(len(profiles),'in-window diagnostic samples with identical guest and provider')


if __name__=='__main__':
    verify('--live' in sys.argv)
