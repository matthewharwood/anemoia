"""Optional. Search over 24 lower-ability orders per person plus whole-calendar swaps.
The published assignments are inputs to build.py, so the ordinary build is stdlib only.
"""
import argparse, random
from itertools import permutations
import numpy as np
from distance import *

def search(n):
    rows=load_data(False)
    source=by(read('adventurers'),'person_id')
    N=len(rows)
    assert N==36
    fixed=np.eye(N)*100.
    block=scores(rows)
    for (i,j),b in block.items():
        fixed[i,j]=fixed[j,i]=fsum(v for k,v in b.items() if k not in ('calendar','abilities'))
    orders=[]
    for r in rows:
        orig=source[r['person_id']]['priorities'].lower().split()
        orders.append([tuple(orig[:2])+q for q in permutations(orig[2:])])
    raw=np.array([[15,14,13,12,10,8][p.index(ab)] for os in orders for p in os for ab in ABILITIES]).reshape(N,24,6)
    allpairs=np.abs(raw[:,:,None,None,:]-raw[None,None,:,:,:]).sum(axis=4)/42
    ceiling=fixed+allpairs.max(axis=(1,3))
    a,b=np.unravel_index(ceiling.argmin(),ceiling.shape)
    best=float(ceiling[a,b])
    print('Conditional ceiling',rows[a]['name'],rows[b]['name'],round(best/9,6),round((best+1)/10,6))
    rng=random.Random(4127)
    indexes=list(range(N))
    idx=np.arange(N)
    tri=np.triu_indices(N,1)
    def quality(matrix):
        return tuple(np.round(np.sort(matrix[tri]),10))
    bestscore=None
    checks=0
    for start in range(n):
        cur=np.zeros(N,dtype=int)
        if start: cur[:]=[rng.randrange(24) for _ in idx]
        for sweep in range(60):
            changed=0
            rng.shuffle(indexes)
            for i in indexes:
                # Diagonal is constant and not a comparison.
                vals=fixed[i][None,:]+allpairs[i][:,idx,cur]
                same=(vals==fixed[i][None,:])
                same[:,i]=False
                vals[np.any(same,axis=1)]=-1
                vals[:,i]=100.
                choose=int(np.lexsort(-np.round(np.sort(vals,axis=1)[:,::-1].T,10))[0])
                checks+=24
                if choose!=cur[i]:changed+=1
                cur[i]=choose
            if not changed:break
        core=fixed+allpairs[idx[:,None],cur[:,None],idx[None,:],cur[None,:]]
        quality0=quality(core)
        if bestscore is None or quality0>bestscore:
            bestscore=quality0
            winner=cur.copy()
            static=core.copy()
    print('Ability choices checked',checks,'core floor',round(bestscore[0]/9,6))
    dates=np.array([r['day_of_year'] for r in rows])
    worlds=np.array([r['planet'] for r in rows])
    spread=np.abs(dates[:,None]-dates[None,:])
    days=np.minimum(spread,365-spread)/364
    planets=(worlds[:,None]!=worlds[None,:])*.5
    x,y=tri
    partners=np.broadcast_to(idx,(len(x),N)).copy()
    partners[np.arange(len(x)),x]=y
    partners[np.arange(len(x)),y]=x
    # Score the complete 630-neighbourhood of day, planet and joint exchanges.
    # Entries involving neither endpoint are constant. Affected endpoints count
    # their mutual pair twice, but its difference under any such swap is zero.
    def full(d,p): return static+days[np.ix_(d,d)]+planets[np.ix_(p,p)]
    champion=None
    moves=0
    comparisons=0
    for start in range(n):
        d=idx.copy()
        p=idx.copy()
        if start:
            rng.shuffle(d)
            rng.shuffle(p)
        for beta in [10,32,110]:
            for cycle in range(160):
                mat=full(d,p)
                old=np.exp((mat.min()-mat)*beta).sum(axis=1)
                trial=(0.,0,0)
                for mask in (1,2,3):
                    ad=d[partners] if mask&1 else np.broadcast_to(d,partners.shape)
                    ap=p[partners] if mask&2 else np.broadcast_to(p,partners.shape)
                    def mass(left,right):
                        part=static[left]+days[d[right if mask&1 else left,None],ad]+planets[p[right if mask&2 else left,None],ap]
                        return np.exp((mat.min()-part)*beta).sum(axis=1)
                    gain=old[x]+old[y]-mass(x,y)-mass(y,x)
                    k=gain.argmax()
                    comparisons+=len(x)
                    if gain[k]>trial[0]:
                        trial=(gain[k],int(k),mask)
                if trial[0]<1e-12:break
                _,k,mask=trial
                u,v=x[k],y[k]
                if mask&1:d[u],d[v]=d[v],d[u]
                if mask&2:p[u],p[v]=p[v],p[u]
                moves+=1
        sc=quality(full(d,p))
        if champion is None or sc>champion:
            champion=sc
            dp=d.copy()
            pp=p.copy()
    print('Calendar exchanges tested',comparisons,'taken',moves,'floor',round(champion[0]/10,6))
    return [dict(person_id=r['person_id'],priorities=' '.join(orders[i][winner[i]]).upper(),
                 birthday_month=rows[dp[i]]['birthday_month'],birthday_day=rows[dp[i]]['birthday_day'],
                 planet=rows[pp[i]]['planet']) for i,r in enumerate(rows)]

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--starts',type=int,default=16)
    parser.add_argument('--write',action='store_true')
    args=parser.parse_args()
    assignments=search(args.starts)
    if args.write:
        with (DATA/'assignments.psv').open('w',encoding='utf-8',newline='') as f:
            w=csv.DictWriter(f,fieldnames=list(assignments[0]),delimiter='|',lineterminator='\n')
            w.writeheader()
            w.writerows(assignments)
        diagnostic()
