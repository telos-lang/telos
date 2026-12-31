"""Validate each successful record before interpreting its counters or times."""
import csv
import json
from pathlib import Path
from run import BENCH, MARKER, OUT, ROWS, S, U


def write(name, columns, rows):
    with (OUT/name).open('w') as f:
        w = csv.writer(f,lineterminator='\n')
        w.writerow(columns.split())
        w.writerows(rows)


def records(log):
    return [json.loads(line) for line in (OUT/(log+'.jsonl')).read_text().splitlines()]


def unique(items):
    [value] = set(items)
    return value


def previous():
    result = {}
    for source in ('../priority-0/pairs','../packages/pairs'):
        for e in records(source):
            assert e['validated']
            if 'artifact' in e:
                data = (e['test_id'], e['artifact'], None)
                [row] = [k for k,(_,case,_) in ROWS.items() if case==e['row']]
            else:
                row = e['row']
                data = (e['test_id'],unique(e['units'].values()),unique(e['provider'].values()))
            assert result.setdefault(row,data)==data
    assert set(result)==set(ROWS)
    return result


def validated(stage):
    ref = previous()
    events = records(stage)
    for e in events:
        assert e['stage']==stage and e.get('validated') and e['status']==0
        row,policy,kind = e['row'],e['policy'],e['kind']
        assert policy in (S,U)
        path,case,count = ROWS[row]
        assert case==e['case'] and count==e['items']
        if kind=='test':
            assert e['passed']==(81 if row=='enterprise' else 1)
            assert str(e['passed'])+' passed, 0 failed' in e['stdout']
            assert not MARKER.findall(e['stderr'])
            continue
        [(name,per,n,w,d,ident)] = BENCH.findall(e['stdout'])
        assert case+'()' in name and name==e['name'] and '1 passed, 0 failed' in e['stdout']
        assert int(w)==e['warmup']==3 and int(n)==e['n']==5
        assert int(d)==e['total_ns']<=e['wall_ns'] and int(d)>0
        assert e['ns']==int(d)/5 and int(per)==int(d)//5
        assert e['test_id']==ident and MARKER.findall(e['stderr'])==[(policy,ident)]
        for prefix in ('[runtime-counters-json]','[identity-probe]'):
            assert (prefix in e['stderr'])==(kind=='probe')
        assert 'opcode histogram:' not in e['stderr']
        if kind!='parity':
            # P0 times are not observations here. Bind the guest to its historical executable.
            assert (ident,e['unit'],e.get('provider'))==ref[row], (row,ref[row],e['unit'],e.get('provider'))
    return events


def payload(e,tag):
    [obj] = [json.loads(i.split(' ',1)[1]) for i in e['stderr'].splitlines() if i.startswith('['+tag+'] ')]
    return obj


def counters(e):
    r = payload(e,'runtime-counters-json')
    assert r['iterations']==e['n']
    vm,h = r['vm'],r['heap']
    assert vm['frame']['dispatch_iterations']==vm['safepoint']['check_execution_control_entries']
    assert (vm['safepoint']['active_execution_control_entries']>0)==(e['policy']==S)
    assert vm['frame']['source_frame_pushes']==vm['frame']['source_returns']==sum(s['pushes'] for s in r['sites'])
    assert h['data_allocations']==sum(h['data_descriptor_counts'].values())
    # Elapsed collection time varies across processes. Retain it in the original record.
    del h['gc_total_ns']
    r['sites'].sort(key=lambda x:json.dumps(x,sort_keys=True))
    return r


def differential():
    events = validated('differential')
    assert len(events)==len(ROWS)*4 and unique(e['binary'] for e in events)
    fields = 'entered no_method first first_none artifact_authority snapshot metadata_projected metadata_error metadata_empty qualifying'.split()
    table=[]
    for row in ROWS:
        for policy in (S,U):
            a,b = [e for e in events if (e['row'],e['policy'])==(row,policy)]
            assert a['arm']=='shadow' and b['arm']=='reuse' and a['lock']==b['lock']
            x,y = (payload(e,'identity-probe') for e in (a,b))
            assert not x['reuse'] and y['reuse']
            assert all(x[k]==y[k] for k in fields)
            assert x['entered']==x['no_method']+x['first']
            assert x['first']==x['snapshot']+x['metadata_projected']+x['metadata_error']+x['metadata_empty']
            assert x['snapshot']==x['qualifying']==x['second']==y['reused']
            assert x['mismatches']==y['mismatches']==x['reused']==y['second']==0
            assert x['second_none']<=x['first_none'] and y['second_none']==0
            old,new=counters(a),counters(b)
            assert old==new,(row,policy,[k for k in old if old[k]!=new[k]])
            n=a['n']
            h=old['heap']
            v=old['vm']
            table.append([row,policy,n,*[x[k] for k in fields],x['second_none'],x['mismatches'],
                          x['first']+x['second'],y['first']+y['second'],y['reused'],x['second']/n,
                          v['frame']['dispatch_iterations']/n,v['frame']['source_frame_pushes']/n,
                          h['total_allocations']/n,h['total_estimated_bytes']/n,h['gc_collections'],len(old['sites'])])
            print(row,policy,'conversions per invocation',(x['first']+x['second'])/n,'->',y['first']/n,
                  'mismatches',x['mismatches'],'absent',x['first_none'],'identical counters and sites')
    write('work.csv','row policy n '+' '.join(fields)+' second_none mismatches before after reused removed_per_invocation dispatches_per_invocation pushes_per_invocation allocations_per_invocation bytes_per_invocation collections sites',table)
    print('Shadow comparisons',sum(t[12] for t in table),'over',len(table),'measured windows')


if __name__=='__main__':
    differential()
