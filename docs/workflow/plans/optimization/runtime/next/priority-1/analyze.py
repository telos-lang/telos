"""Compute same-policy before/after comparisons from whole process pairs."""
from collections import Counter
import json
import random
from statistics import median
from observations import OUT, ROWS, S, U, unique, validated, write


def compare(label, rng, selected):
    aa,ab = ('aa','pairs') if label=='main' else (label+'-aa',label)
    summaries,windows,resources = [],[],[]
    times,controls = validated(ab),validated(aa)
    assert len(times)==40*len(selected) and len(controls)==8*len(selected)
    for row in selected:
        for policy in (S,U):
            group=[e for e in times if e['row']==row and e['policy']==policy]
            calibration=[e for e in controls if e['row']==row and e['policy']==policy]
            sides={arm:[e for e in group if e['arm']==arm] for arm in ('before','after')}
            vals=[[e['ns'] for e in g] for g in sides.values()]
            assert all(len(x)==10 for x in vals)
            def ratios(events, same):
                data=[]
                for i in range(0,len(events),2):
                    x,y=events[i:i+2]
                    assert (x['position'],y['position'])==(1,2) and x['pair']==y['pair']==1+i//2
                    order=''.join('A' if e['arm']=='before' else 'B' for e in (x,y))
                    assert order in (['AA'] if same else ['AB','BA'])
                    a,b=(y,x) if order=='BA' else (x,y)
                    r=b['ns']/a['ns']
                    data.append((order,r))
                    windows.append([x['stage'],row,policy,x['pair'],order,a['ns'],b['ns'],r,
                                    a['wall_ns'],b['wall_ns'],a['max_rss_bytes'],b['max_rss_bytes'],
                                    a['load'][0],b['load'][0]])
                return data
            noise=[r for _,r in ratios(calibration,True)]
            orders=ratios(group,False)
            assert len(noise)==2 and Counter(o for o,_ in orders)=={'AB':5,'BA':5}
            for i,(order,_) in enumerate(orders,1):
                first=(i+list(selected).index(row)+(label=='repeat')+(policy==U))%2
                assert order==('AB' if first else 'BA')
            raw=[r for _,r in orders]
            estimate=median(raw)
            dist=sorted(median(rng.choices(raw,k=len(raw))) for _ in range(20000))
            lo,hi=dist[499],dist[19499]
            means=[median(side) for side in vals]
            a,b=[v/1e6 for v in means]
            pct=100*(estimate-1)
            spread=max(abs(v-1) for v in noise)
            faster=sum(v<1 for v in raw)
            summaries.append([label,row,policy,ROWS[row][2],a,b,*[v/ROWS[row][2] for v in means],
                              estimate,pct,lo,hi,min(raw),max(raw),faster,sum(v>1 for v in raw),
                              *[median(r for o,r in orders if o==k) for k in ['AB','BA']],*noise,spread])
            print(f'{label:6s} {row:11s} {policy:12s} {a:9.3f} {b:9.3f} {pct:+6.2f}% [{lo:.4f},{hi:.4f}] {faster:2d}/10   AA {noise[0]:.4f},{noise[1]:.4f}')
            for arm,g in sides.items():
                resources.append([label,row,policy,arm,
                    *[median(e[field] for e in g) for field in ('wall_ns','total_ns','max_rss_bytes','peak_bytes')],
                    median(e['wall_ns']-e['total_ns'] for e in g),
                    max(e['max_rss_bytes'] for e in g), min(e['ns'] for e in g),max(e['ns'] for e in g),
                    median(e['load'][0] for e in g)])
    return summaries,windows,resources


def main():
    rng=random.Random(20261229)
    summary,windows,resources=compare('main',rng,ROWS)
    stages=['aa','pairs']
    if (OUT/'repeat.jsonl').is_file():
        label,selected='repeat',list(ROWS)
        stages+=[label+'-aa',label]
        assert list(dict.fromkeys(e['row'] for e in validated(label)))==selected
        extra=compare(label,rng,selected)
        for table,rows in zip((summary,windows,resources),extra):
            table.extend(rows)
    write('times.csv','session row policy items before_ms after_ms before_ns_per_item after_ns_per_item ratio delta_percent low high min max faster slower ab_ratio ba_ratio aa1 aa2 aa_max_abs_change',summary)
    write('windows.csv','stage row policy pair order baseline_ns comparison_ns ratio baseline_wall_ns comparison_wall_ns baseline_rss comparison_rss baseline_load comparison_load',windows)
    write('resources.csv','session row policy arm median_wall_ns median_measured_ns median_max_rss_bytes median_peak_bytes median_outside_timer_ns largest_max_rss_bytes min_mean_ns max_mean_ns median_load',resources)
    all_rows=[e for stage in stages for e in validated(stage)]
    bins={arm:unique(e['binary'] for e in all_rows if e['arm']==arm) for arm in ('before','after')}
    assert bins['before']!=bins['after']
    inventory=[]
    for row in ROWS:
        group=[e for e in all_rows if e['row']==row]
        fields='test_id unit unit_bytes lock provider provider_bytes'.split()
        inventory.append([row,len(group),*[unique(e.get(k) for e in group) for k in fields]])
    write('artifacts.csv','row processes '+' '.join(fields),inventory)
    print('Binaries',bins)
    print(len(all_rows),'successful timing and repeat-control processes,',len(windows),'pairs')


if __name__=='__main__':
    main()
