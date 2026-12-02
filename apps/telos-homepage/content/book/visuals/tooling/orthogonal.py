"""Portable orthogonal routes through free space around rectangular diagram cards."""
from heapq import heappop, heappush

CLEAR = 10

def route_cards(cards, edges, width, height):
    # cards: id -> (x,y,w,h), edges: (from,to,label)
    obstacles=[(x-CLEAR,y-CLEAR,x+w+CLEAR,y+h+CLEAR) for x,y,w,h in cards.values()]
    used=[];labels=[];result=[]
    top=max(15,min(y for _,y,_,_ in cards.values())-30)
    def hits(a,b,r):
        l,t,h,v=r
        if a[0]==b[0]:return l<a[0]<h and min(a[1],b[1])<v and max(a[1],b[1])>t
        if a[1]==b[1]:return t<a[1]<v and min(a[0],b[0])<h and max(a[0],b[0])>l
        return True
    def cost(a,b):
        d=abs(a[0]-b[0])+abs(a[1]-b[1])
        for c,e in used:
            if a[1]==b[1]==c[1]==e[1]:
                d+=2*max(0,min(max(a[0],b[0]),max(c[0],e[0]))-max(min(a[0],b[0]),min(c[0],e[0])))
            elif a[0]==b[0]==c[0]==e[0]:
                d+=2*max(0,min(max(a[1],b[1]),max(c[1],e[1]))-max(min(a[1],b[1]),min(c[1],e[1])))
        return d
    def grid(a,b):
        xs=sorted(set([15,width-15,a[0],b[0]]+[v for r in obstacles for v in (r[0],r[2])]))
        ys=sorted(set([top,height-15,a[1],b[1]]+[v for r in obstacles for v in (r[1],r[3])]))
        def augment(values):
            return sorted(set(values+[(x+y)//2 for x,y in zip(values,values[1:]) if y-x>=24]))
        xs,ys=augment(xs),augment(ys)
        start=(xs.index(a[0]),ys.index(a[1]),0);target=(xs.index(b[0]),ys.index(b[1]))
        best={start:0};prev={};queue=[(0,0,start)]
        while queue:
            _,g,state=heappop(queue)
            if best[state]!=g:continue
            x,y,d=state
            if (x,y)==target:
                path=[]
                while True:
                    path.append((xs[state[0]],ys[state[1]]))
                    if state==start:break
                    state=prev[state]
                return path[::-1]
            p=(xs[x],ys[y])
            for dx,dy in ((1,0),(-1,0),(0,1),(0,-1)):
                i,j=x+dx,y+dy
                if not(0<=i<len(xs) and 0<=j<len(ys)):continue
                q=(xs[i],ys[j])
                if any(hits(p,q,r) for r in obstacles):continue
                direction=1 if dx else 2;state2=(i,j,direction)
                n=g+cost(p,q)+(22 if d and d!=direction else 0)
                if n>=best.get(state2,float("inf")):continue
                best[state2]=n;prev[state2]=state;heappush(queue,(n+abs(q[0]-b[0])+abs(q[1]-b[1]),n,state2))
        raise ValueError("no portable obstacle-free route")
    def sides(src,dst):
        a,b=cards[src],cards[dst]
        if src==dst:return "east","north"
        if a[1]==b[1]:return ("east","west") if a[0]<b[0] else ("west","east")
        return ("south","north") if a[1]<b[1] else ("north","south")
    ports={}
    for i,(src,dst,label) in enumerate(edges):
        a,b=sides(src,dst)
        ports.setdefault((src,a),[]).append((i,0,dst))
        ports.setdefault((dst,b),[]).append((i,1,src))
    for (node,side),entries in ports.items():
        entries.sort(key=lambda e:(cards[e[2]][0 if side in ("north","south") else 1],e[0],e[1]))
    def endpoint(node,side,i,role):
        x,y,w,h=cards[node];entries=ports[node,side];idx=next(j for j,e in enumerate(entries) if e[:2]==(i,role))
        horizontal=side in ("north","south");span=w if horizontal else h
        offset=(idx-(len(entries)-1)/2)*min(24,(span-24)/max(1,len(entries)-1))
        p=(x+w/2+offset,y+(h if side=="south" else 0)) if horizontal else (x+(w if side=="east" else 0),y+h/2+offset)
        dx,dy={"north":(0,-1),"south":(0,1),"east":(1,0),"west":(-1,0)}[side]
        return p,(p[0]+dx*CLEAR,p[1]+dy*CLEAR)
    def simplify(points):
        out=[]
        for p in points:
            if out and p==out[-1]:continue
            if len(out)>1:
                a,b=out[-2:]
                if a[0]==b[0]==p[0] and min(a[1],p[1])<=b[1]<=max(a[1],p[1]) or a[1]==b[1]==p[1] and min(a[0],p[0])<=b[0]<=max(a[0],p[0]):out.pop()
            out.append(p)
        return out
    def overlap(a,b):return a[0]<b[2] and a[2]>b[0] and a[1]<b[3] and a[3]>b[1]
    for i,(src,dst,label) in enumerate(edges):
        sa,sb=sides(src,dst);a,p=endpoint(src,sa,i,0);b,q=endpoint(dst,sb,i,1)
        points=simplify([a,*grid(p,q),b]);used.extend(zip(points,points[1:]));result.append((points,None))
    for i,(points,_) in enumerate(result):
        text=edges[i][2];w=max(28,len(text)*7+16);chosen=None
        for a,b in sorted(zip(points,points[1:]),key=lambda s:-(abs(s[0][0]-s[1][0])+abs(s[0][1]-s[1][1]))):
            for t in (.5,.35,.65,.2,.8):
                x=a[0]+(b[0]-a[0])*t;y=a[1]+(b[1]-a[1])*t
                for dx in (w/2+7,-w/2-7,0) if a[0]==b[0] else (0,):
                    p=(x+dx,y);r=(p[0]-w/2,p[1]-10,p[0]+w/2,p[1]+10)
                    if r[0]<2 or r[1]<top or r[2]>width-2 or r[3]>height-2 or any(overlap(r,z) for z in obstacles+labels):continue
                    chosen=p;labels.append(r);break
                if chosen:break
            if chosen:break
        result[i]=(points,chosen)
    return result
