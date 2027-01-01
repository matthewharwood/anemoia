"""Exact material projections on the selected acyclic routes. No game state or drop rates."""
from collections import Counter
from fractions import Fraction as Q
from functools import lru_cache

from types import SimpleNamespace

def export(folder,writecsv,b):
    idx={r['name']:r for r in b['monsters']}
    roots=[n for n,r in idx.items() if not r['depth']]
    odds={(tuple(sorted((r['parent_a'],r['parent_b']))),r['offspring']):Q(r['weight'],r['total'])
          for r in b['keeper_odds']}
    # Independent draws are taken from the chapter pool. An alternate result is set aside.
    @lru_cache(None)
    def cost(n):
        m=idx[n]
        if not m['depth']:
            return SimpleNamespace(stock=Counter({n:1}),expected=Counter({n:Q(1)}),tries=Q(0),
                                   rolls=0,once=Q(1),held=1,visits=0)
        a,z=m['source_a'],m['source_b']
        assert max(idx[a]['depth'],idx[z]['depth'])+1==m['depth']
        v=m['path']=='Visit'
        p=Q(1) if v else odds[tuple(sorted((a,z))),n]
        x,y=cost(a),cost(z)
        assert not x.visits and not y.visits and 0<p<=1
        materials=x.expected+y.expected
        return SimpleNamespace(stock=x.stock+y.stock,
            expected=Counter({k:f/p for k,f in materials.items()}),
            tries=(x.tries+y.tries+int(not v))/p,rolls=x.rolls+y.rolls+int(not v),
            once=x.once*y.once*p,held=2 if v else 1,visits=int(v))
    entries=[]
    parts=[]
    for n,m in idx.items():
        c=cost(n)
        assert sum(c.stock.values())==c.rolls+c.held
        assert c.tries>=c.rolls and sum(c.expected.values())>=sum(c.stock.values())
        pieces=', '.join(f'{c.stock[k]} × {k}' for k in roots if c.stock[k])
        one=c.once
        entries.append(dict(name=n,element=m['element'],tier=m['tier'],starting=sum(c.stock.values()),
            expected_starts=float(sum(c.expected.values())),crosses=c.rolls,expected_crosses=float(c.tries),
            first_try=float(one),first_try_fraction=str(one),kept=c.held,visits=c.visits,
            distinct_roots=len(c.stock),root_list=pieces,chapter_access=m['availability']))
        for r in roots:
            pieces=c.stock[r]
            if pieces:
                parts.append(dict(name=n,root_name=r,count=pieces,expected_count=float(c.expected[r])))
    scenarios=[]
    for s in b['keeper_slot']:
        a,z,n=s['parent_a'],s['parent_b'],s['offspring']
        if not any(q['source']=='Chapter' and (a,z)==(q['parent_a'],q['parent_b']) for q in b['keeper_rule']):continue
        ts=[q for q in b['chapter_power'] if q['name']==n]
        ct=sum((a,z)==(q['parent_a'],q['parent_b']) for q in b['keeper_slot'])
        for t in ts:
            joint=Q(1,ct*len(ts))
            scenarios.append(dict(parent_a=a,parent_b=z,species_slot=s['slot'],offspring=n,
                talent_slot=t['slot'],talent=t['talent'],chance_fraction=str(joint),chance=float(joint)))
    for a,z in {(r['parent_a'],r['parent_b']) for r in scenarios}:
        assert sum(Q(r['chance_fraction']) for r in scenarios if (a,z)==(r['parent_a'],r['parent_b']))==1
    assert len(scenarios)==19 and len(roots)==24 and len(entries)==80
    a=cost('Aster')
    assert sum(a.stock.values())==12 and sum(a.expected.values())==13 and a.tries==Q(21,2)
    assert a.once==Q(2,3) and cost('Russet').once==Q(1,2)
    writecsv(folder/'route_costs.csv',entries)
    writecsv(folder/'root_requirements.csv',parts)
    writecsv(folder/'chapter_draws.csv',scenarios)
