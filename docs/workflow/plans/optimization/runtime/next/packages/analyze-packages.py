"""Analyze just the admitted consumers. Preserve failed package attempts separately."""
from collections import Counter
import csv
import json
from pathlib import Path
import random
import re
from statistics import median

out=Path(__file__).resolve().parent
baseline=out.parent/'priority-0'
A,B='supervised','unrestricted'
keys=['scan','cell','slots']
ids,artifacts,binaries={},{},{}
windows,summary,manifest,events,sites,ops,pairs,deltas=[],[],[],[],[],[],[],[]
rng=random.Random(20261229)


def write(filename,header,rows):
    with (out/filename).open('w') as f:
        w=csv.writer(f,lineterminator='\n')
        w.writerow(header.split())
        w.writerows(rows)


def read(stage):
    data=list(map(json.loads,(out/(stage+'.jsonl')).open()))
    for e in data:
        row=e['row']
        assert e.get('validated') and e['status']==0 and e['stage']==stage
        assert e['binary']==binaries.setdefault(e['mode'],e['binary'])
        assert len(e['units'])==len(e['provider'])==1
        image=(next(iter(e['units'].values())),next(iter(e['provider'].values())))
        assert image==artifacts.setdefault(row,image), (stage,row,image,artifacts[row])
        if stage=='tests':
            assert '1 passed, 0 failed' in e['stdout'] and 'BENCH_CONTROL' not in e['stderr']
            continue
        reg=(e['name'],e['test_id'])
        assert ids.setdefault(row,reg)==reg and e['n']==5 and e['warmup']==3
        assert e['ns']==e['total_ns']/e['n'] and e['wall_ns']>e['total_ns']
        assert f'BENCH_CONTROL {e["policy"]} {e["test_id"]}' in e['stderr'].splitlines()
    return data


def flat(values,prefix=''):
    for k,v in sorted(values.items()):
        if isinstance(v,dict):
            yield from flat(v,prefix+k+'.')
        elif isinstance(v,int):
            yield prefix+k,v


assert [e['row'] for e in read('tests')]==keys
for stage,n in [('aa',2),('pairs',10)]:
    records=read(stage)
    assert len(records)==n*2*len(keys)
    for i,row in enumerate(keys):
        a,b,ratios=[],[],[]
        for index in range(1,n+1):
            x,y=[r for r in records if r['row']==row and r['pair']==index]
            assert (x['position'],y['position'])==(1,2)
            order='AA' if stage=='aa' else 'AB' if (index+i)%2 else 'BA'
            left,right=(y,x) if order=='BA' else (x,y)
            assert left['policy']==A and right['policy']==(A if stage=='aa' else B)
            a.append(left['ns'])
            b.append(right['ns'])
            ratios.append(b[-1]/a[-1])
            windows.append((stage,row,index,order,a[-1],b[-1],ratios[-1]))
        lo,hi='',''
        if n==10:
            distribution=sorted(median(rng.choices(ratios,k=n)) for _ in range(20000))
            lo,hi=distribution[499],distribution[19499]
        items=x['items']
        summary.append((stage,row,n,items,median(a),median(b),median(a)/items,median(b)/items,
                        median(ratios),min(ratios),max(ratios),lo,hi,sum(r<1 for r in ratios)))
        print(stage,row,median(a)/1e6,median(b)/1e6,median(ratios),lo,hi,sum(r<1 for r in ratios))
    print(stage,'wall and measured seconds',sum(e['wall_ns'] for e in records)/1e9,sum(e['total_ns'] for e in records)/1e9)
write('windows.csv','stage row pair order a_ns b_ns ratio',windows)
write('times.csv','stage row pairs items median_a_ns median_b_ns a_ns_item b_ns_item median_ratio minimum maximum lower upper b_faster',summary)
labels={r['after_label'] for r in csv.DictReader((baseline/'labels.csv').open())}
profiles={}
for mode in ('count','mix'):
    ds=read('diagnostic-'+mode)
    assert len(ds)==6
    for r in ds:
        k=(r['row'],r['policy'],mode)
        assert k not in profiles and r['mode']==mode
        profiles[k]=r
for mode,stage in [('time','pairs'),('count','count'),('mix','mix')]:
    assert json.loads((baseline/(stage+'.jsonl')).open().readline())['binary']==binaries[mode]
    print(mode,binaries[mode])
for row in keys:
    manifest.append((row,*ids[row],*artifacts[row]))
    histograms={}
    for policy in (A,B):
        r=profiles[row,policy,'count']
        [d]=[json.loads(s.split(' ',1)[1]) for s in r['stderr'].splitlines() if s.startswith('[runtime-counters-json] ')]
        n=r['n']
        assert d['iterations']==n
        all_fields={**d['vm'],'heap':d['heap']}
        f=all_fields['frame']
        s=all_fields['safepoint']
        h=all_fields['heap']
        ri=all_fields['runtime_intrinsic']
        assert f['dispatch_iterations']==s['check_execution_control_entries']
        assert s['active_execution_control_entries']==(f['dispatch_iterations'] if policy==A else 0)
        assert f['source_returns']==f['source_frame_pushes']==sum(x['pushes'] for x in d['sites'])
        assert f['generated_getter_pushes']==f['generated_getter_returns']==sum(x['pushes'] for x in d['sites'] if x['generated'])
        assert f['transform_heads']==f['denied_controller']+f['transforms_applied']
        assert h['data_allocations']==sum(h['data_descriptor_counts'].values())
        events.extend((row,policy,k,v,v/n,v/n/r['items']) for k,v in flat(all_fields))
        sites.extend((row,policy,x['caller'],x['ip'],x['callee'],x['component'],x['generated'],x['pushes']/n,x['checked']/n) for x in d['sites'])
        text=profiles[row,policy,'mix']['stderr']
        [total]=re.findall(r"opcode histogram: (\d+) instructions retired",text)
        hist=Counter({op:int(val) for op,val in re.findall(r"^ *([A-Za-z]\w*) +(\d+) +[\d.]+%$",text,re.M)})
        assert sum(hist.values())==int(total) and set(hist)<=labels and hist['Return']==f['source_returns']
        assert hist['GetDataComponent']==all_fields['product']['get_data_component']
        assert hist['ConstructData']==all_fields['product']['construct_data']
        histograms[policy]=hist
        ops.extend((row,policy,k,v,v/n) for k,v in hist.items())
        adjacent=re.findall(r"^ *(\w+) -> (\w+) +(\d+) +[\d.]+% of all instrs$",text,re.M)
        assert adjacent and all(p in labels and q in labels for p,q,_ in adjacent)
        pairs.extend((row,policy,p,q,int(v),int(v)/n) for p,q,v in adjacent)
        residual=int(total)-f['dispatch_iterations']-f['producers_bypassed']-ri['branch_fusions']
        assert residual==0,(row,policy,residual)
        deltas.append((row,policy,int(total)/n,f['dispatch_iterations']/n,f['producers_bypassed']/n,ri['branch_fusions']/n,
                       ri['wrapper_policy_denials']/n,ri['wrapper_elisions']/n,residual/n))
        if row=='slots':
            operation=ri['by_operation']['ListLength']
            assert operation['wrapper_elisions']==(n if policy==B else 0)
            assert operation['wrapper_policy_denials']==(n if policy==A else 0)
    print(row,'histogram A minus B',histograms[A]-histograms[B], 'B minus A',histograms[B]-histograms[A])
write('artifacts.csv','row registration test_id consumer_sha256 provider_sha256',manifest)
write('events.csv','row policy field raw per_invocation per_item',events)
write('sites.csv','row policy caller ip callee component generated pushes checked',sites)
write('opcodes.csv','row policy opcode raw per_invocation',ops)
write('adjacent.csv','row policy first second raw per_invocation',pairs)
write('reconciliation.csv','row policy histogram physical bypassed fused wrapper_denied wrapper_elided residual',deltas)
coverage=[]
for line in csv.DictReader((baseline/'coverage.csv').open()):
    witnesses=[f'{row}/{mode}={value:g}' for row,mode,k,_,value,_ in events if k==line['field'] and value]
    coverage.append((line['field'],line['positive'],' '.join(witnesses),bool(witnesses) or line['positive']=='True'))
print('cumulative counter coverage',sum(e[-1] for e in coverage),'of',len(coverage))
write('coverage.csv','field first_campaign new_positive_per_invocation any_witness',coverage)
