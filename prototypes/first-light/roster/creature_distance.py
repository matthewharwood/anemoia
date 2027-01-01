"""Identity-blind field traits and elemental family cohesion are separate measurements."""
import itertools, random, statistics as stats
from rules import DATA, read

KEYS='HADMWS'
SCORES=(112,93,77,61,46,31)
STATS='hp attack defense special_attack special_defense speed'.split()
def vector(order):
    assert sorted(order)==sorted(KEYS)
    return tuple(SCORES[order.index(k)] for k in KEYS)

def affinity():
    es={e['element']:{e['advantage_a'],e['advantage_b']} for e in read('elements')}
    assert len(es)==8 and all(len(v)==2 and k not in v and v<=es.keys() for k,v in es.items())
    assert all(sum(k in v for v in es.values())==2 for k in es)
    assert not any(k in es[v] for k in es for v in es[k])
    def shift(a,b):
        return int(b in es[a])-int(a in es[b])
    return {a:{b:shift(a,b) for b in es} for a in es}

def response(row,es):
    return tuple(max(-1,min(1,es[a][row['element']]+es[a][row['secondary']])) for a in es)
def types(r):
    e=affinity()
    d=response(r,e)
    return {k:', '.join(t for i,t in enumerate(e) if d[i]==v) or 'None' for k,v in [('weak_to',1),('resists',-1)]}
def blocks(a,b):
    # 144 points per block. Maximum L1 score between permutations = 288.
    return tuple(sum(a[f]!=b[f] for f in fs)*(144//len(fs)) for fs in (
        ('form','gait'),('activity','social','nature'),('role','range')))
def l1(x,y):
    return sum(abs(a-b) for a,b in zip(x,y))
def profiles():
    return {r['key']:r for r in read('creature_cues')}

def optimise(seed=1743,restarts=12):
    """Finite deterministic local search. Only ranks 3 to 6 can move."""
    rows=profiles()
    ids=list(rows)
    rng=random.Random(seed)
    candidates={k:[r['order'][:2]+''.join(q) for q in itertools.permutations(r['order'][2:])] for k,r in rows.items()}
    vectors={p:vector(p) for v in candidates.values() for p in v}
    matrix={a:{b:l1(x,y)//2 for b,y in vectors.items()} for a,x in vectors.items()}
    fixed={i:{j:sum(blocks(rows[i],rows[j])) for j in ids if i!=j} for i in ids}
    # Reserve an extra 36/576 of margin for pairs inside the same family.
    tax={i:{j:36*int(rows[i]['element']==rows[j]['element']) for j in fixed[i]} for i in ids}
    best=None
    for n in range(restarts):
        p={k:rows[k]['order'] if n==0 else rng.choice(candidates[k]) for k in ids}
        for sweep in range(12):
            rng.shuffle(ids)
            changed=0
            for i in ids:
                a=p[i]
                used={v for k,v in p.items() if k!=i}
                neighbours=[(base-tax[i][j],p[j]) for j,base in fixed[i].items()]
                def grade(s):
                    m=matrix[s]
                    return sorted(base+m[v] for base,v in neighbours),-l1(vectors[s],vectors[rows[i]['order']])
                new=max((c for c in candidates[i] if c not in used),key=grade)
                p[i]=new
                changed+=int(new!=a)
            if not changed:break
        scores=sorted(fixed[a][b]+matrix[p[a]][p[b]]-tax[a][b] for a,b in itertools.combinations(ids,2))
        if best is None or scores>best[0]:
            best=scores,p.copy()
    assert len(set(best[1].values()))==len(ids)
    return best[1]

def audit(rows,final):
    entries=[]
    es=affinity()
    for a,b in itertools.combinations(rows,2):
        x,y=rows[a],rows[b]
        body,behaviour,actions=blocks(x,y)
        before,after=[l1(vector(orders[a]),vector(orders[b]))/288 for orders in
                      ({a:x['order'],b:y['order']},final)]
        raw=(body+behaviour+actions)/144
        identity=(raw+after)/4
        same=x['element']==y['element']
        profile=l1(response(x,es),response(y,es))/16
        mixed=.68*identity+.16*(not same)+.16*profile
        entries.append(dict(a=a,b=b,within='Yes' if same else 'No',body=body/144,habits=behaviour/144,
                            tactics=actions/144,stats=after,baseline=(raw+before)/4,individual=identity,
                            without_stats=raw/3,matchups=profile,combined=mixed))
    assert len(entries)==3160
    assert sum(r['within']=='Yes' for r in entries)==360
    d={(r['a'],r['b']):r for r in entries}
    def compare(k,j):
        return d.get((k,j)) or d[j,k]
    summaries=[]
    for family in [*es,'All families','Between families','All pairs']:
        if family in es:subset=[p for p in entries if rows[p['a']]['element']==rows[p['b']]['element']==family]
        elif family=='All pairs':subset=entries
        else:subset=[p for p in entries if p['within']==('Yes' if family=='All families' else 'No')]
        closest=min(subset,key=lambda s:s['individual'])
        summaries.append(dict(family=family,pairs=len(subset),a=closest['a'],b=closest['b'],
             first_min=min(p['baseline'] for p in subset),final_min=closest['individual'],
             median=stats.median(p['individual'] for p in subset),low_decile=stats.quantiles([p['individual'] for p in subset],n=10,method='inclusive')[0],
             no_stats_min=min(p['without_stats'] for p in subset),affinity_median=stats.median(p['matchups'] for p in subset),
             combined_median=stats.median(p['combined'] for p in subset)))
    near=[]
    for k,r in rows.items():
        friends=[t for t in rows if t!=k and rows[t]['element']==r['element']]
        j=min(friends,key=lambda y:compare(k,y)['individual'])
        def silhouette(metric):
            dist=lambda keys:stats.mean(compare(k,y)[metric] for y in keys)
            a=dist(friends)
            b=min(dist([t for t in rows if rows[t]['element']==f]) for f in es if f!=r['element'])
            return (b-a)/max(a,b,1e-9)
        near.append(dict(key=k,neighbour=j,gap=compare(k,j)['individual'],
                         raw_silhouette=silhouette('individual'),family_silhouette=silhouette('combined')))
    return entries,summaries,near

if __name__=='__main__':
    final=optimise()
    pairs,summary,near=audit(profiles(),final)
    print('\n'.join(str(r) for r in summary[-3:]))
    print('Mean silhouette before and after affinity terms',*[stats.mean(v[k] for v in near) for k in ('raw_silhouette','family_silhouette')])
    (DATA/'stat_orders.psv').write_text('key|priority\n'+''.join(k+'|'+final[k]+'\n' for k in profiles()),encoding='utf-8')
