"""Literal audit of every flat column, separate from the designed distance measures."""
from collections import Counter
from itertools import combinations
from math import comb, log2, fsum, sqrt
import re

def counts(tab, fields, records):
    for d in fields:
        f=d['field']
        c=Counter(r[f] for r in records if r[f] is not None)
        n=sum(c.values())
        assert len(c)==d['distinct_values'] and n==d['populated'],(tab,f)
        comparable=comb(n,2)
        matches=sum(comb(v,2) for v in c.values())
        yield dict(tab=tab,letter=d['letter'],field=f,heading=d['heading'],type_name=d['type_name'],
            populated=n,nulls=len(records)-n,distinct=len(c),singletons=sum(v==1 for v in c.values()),
            largest_group=max(c.values()),entropy_bits=-fsum(v/n*log2(v/n) for v in c.values()) or 0,
            comparable_pairs=comparable,equal_pairs=matches,different_pairs=comparable-matches,
            match_rate=matches/comparable if comparable else None)

def literal(tab, fields, records, totals):
    checks=Counter()
    for a,b in combinations(records,2):
        # Neither two nulls nor one absent observation count as an agreement or a difference.
        common=[d['field'] for d in fields if a[d['field']] is not None and b[d['field']] is not None]
        shared=[f for f in common if a[f]==b[f]]
        checks.update(shared)
        assert common
        yield dict(tab=tab,first=a['name'],second=b['name'],compared=len(common),
            omitted_nulls=len(fields)-len(common),equal=len(shared),different=len(common)-len(shared),
            fraction_equal=len(shared)/len(common),same_fields=', '.join(shared))
    assert all(checks[r['field']]==r['equal_pairs'] for r in totals if r['tab']==tab)

def writing(records):
    """Flag recycled language in authored field notes. Do not score copied plate or chapter prose."""
    stop=set(('the a an and of to in that it is are at on she her as for he him with his by their your this they '
              'from one up or be you out has each when was but can under if into around every before after '
              'its then end first next until between them two round ally allies move gains take per target').split())
    terms=lambda s:re.findall(r'[^\W\d_]{3,}',s.casefold())
    stop.update(w for r in records for w in terms(r['name']))
    docs=[Counter(w for w in terms(' '.join(r[f] for f in ('tell','move','effect','answer','place','lure'))) if w not in stop) for r in records]
    freq=Counter(w for d in docs for w in d)
    vs=[]
    for d in docs:
        t={w:(1+log2(n))*(1+log2((len(docs)+1)/(freq[w]+1))) for w,n in d.items()}
        z=sqrt(fsum(v*v for v in t.values()))
        assert z
        vs.append({w:v/z for w,v in t.items()})
    results=[]
    for (i,x),(j,y) in combinations(enumerate(vs),2):
        a,b=records[i],records[j]
        common=sorted(((x[w]*y[w],w) for w in x.keys()&y.keys()),reverse=True)
        results.append(dict(first=a['name'],second=b['name'],same_family=int(a['element']==b['element']),
            cosine=fsum(v for v,w in common),terms=', '.join(w for v,w in common[:6])))
    return sorted(results,key=lambda r:-r['cosine'])

def export(folder,writecsv,people,beasts):
    columns,rows=[],[]
    for tab,fields,records in [('Roster',people['dictionary'],people['roster']),
                              ('Monsters',beasts['monster_dictionary'],beasts['monsters'])]:
        assert list(records[0])==[d['field'] for d in fields]
        columns.extend(counts(tab,fields,records))
        rows.extend(literal(tab,fields,records,columns))
    prose=writing(beasts['monsters'])
    assert len(columns)==247 and len(rows)==3790 and len(prose)==3160
    assert sum(r['compared'] for r in rows)==sum(r['comparable_pairs'] for r in columns)
    assert sum(r['different'] for r in rows)==sum(r['different_pairs'] for r in columns)
    writecsv(folder/'field_coverage.csv',columns)
    writecsv(folder/'equality_pairs.csv',rows)
    writecsv(folder/'creature_prose.csv',prose)
    print('Literal audit:',len(columns),'fields,',len(rows),'pairs,',sum(r['compared'] for r in rows),'comparisons excluding nulls')
