"""Secondary measurements use the same ten matched processes per arm."""
from statistics import median
from collections import defaultdict
import random
from observations import OUT, ROWS, S, U, validated, write


def summarize():
    seed=random.Random(20261230)
    metrics=('wall_ns','max_rss_bytes','peak_bytes','outside_ns')
    rows=[]
    for stage in ('pairs','repeat'):
        if not (OUT/(stage+'.jsonl')).exists():
            continue
        events=validated(stage)
        for e in events:
            e['outside_ns']=e['wall_ns']-e['total_ns']
        for key in ROWS:
            for policy in (S,U):
                bypair=defaultdict(dict)
                for e in events:
                    if (e['row'],e['policy'])==(key,policy):
                        bypair[e['pair']][e['arm']]=e
                if not bypair:
                    continue
                assert set(bypair)==set(range(1,11))
                for metric in metrics:
                    a=[p['before'][metric] for p in bypair.values()]
                    b=[p['after'][metric] for p in bypair.values()]
                    ratios=[y/x for x,y in zip(a,b)]
                    dist=sorted(median(seed.choices(ratios,k=10)) for _ in range(20000))
                    rows.append([stage,key,policy,metric,median(a),median(b),median(b)/median(a),median(ratios),
                                 dist[499],dist[19499],sum(v>1 for v in ratios),min(a),max(a),min(b),max(b)])
    write('secondary.csv','stage row policy metric before after ratio_of_medians paired_ratio low high larger before_min before_max after_min after_max',rows)


if __name__=='__main__':
    summarize()
