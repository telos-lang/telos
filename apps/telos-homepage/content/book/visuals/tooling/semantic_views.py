"""Validation and portable rendering for specialized semantic views."""
from collections import defaultdict
from orthogonal import route_cards

KINDS = {"coordinate-map","declaration-map","dispatch-resolution","authority-boundary","derivation","evaluation-phases","storage-graph"}

def validate_body(k,b,api):
    obj,string,array,card,unique,require=(getattr(api,n) for n in ("obj","string","array","card","unique","require"))
    ids=[]
    def identified(n,extra=(),optional=()):
        obj(n,("id","label",*extra),("kind","detail",*optional))
        ids.append(string(n["id"]))
        card({key:value for key,value in n.items() if key in ("label","kind","detail")})
    def link(e,src,dst,extra=(),optional=()):
        obj(e,("from","to",*extra),optional)
        require(e["from"] in src and e["to"] in dst,"unknown endpoint")
        for key in (*extra,*optional):
            if key in e:string(e[key])
    if k=="coordinate-map":
        obj(b,("source_label","target_label","source","target","mappings"))
        string(b["source_label"]);string(b["target_label"])
        for n in array(b["source"],16)+array(b["target"],16):
            identified(n,("type",));string(n["type"])
        src={n["id"] for n in b["source"]};dst={n["id"] for n in b["target"]}
        pairs=[]
        for e in array(b["mappings"],32):
            link(e,src,dst,optional=("label",));pairs.append((e["from"],e["to"]))
        unique(pairs)
    elif k=="declaration-map":
        obj(b,("declarations",))
        for n in array(b["declarations"],8):
            identified(n,("sections",))
            for sec in array(n["sections"],8):
                obj(sec,("label","members"));string(sec["label"])
                for m in array(sec["members"],16):identified(m)
            unique([sec["label"] for sec in n["sections"]])
    elif k=="dispatch-resolution":
        obj(b,("axes","cases","routes"))
        for axis in array(b["axes"],4):
            obj(axis,("label","values"));string(axis["label"])
            for v in array(axis["values"],12):string(v)
            unique(axis["values"])
        unique([a["label"] for a in b["axes"]])
        for r in array(b["routes"],16):identified(r)
        route_ids=set(ids);case_ids=[]
        for c in array(b["cases"],16):
            obj(c,("id","label","args","candidates"))
            case_ids.append(string(c["id"]));string(c["label"])
            require(isinstance(c["args"],list) and len(c["args"])==len(b["axes"]),"argument case arity mismatch")
            require(all(v in a["values"] for a,v in zip(b["axes"],c["args"])),"unknown argument classifier")
            seen=[];selected=0;ambiguous=0
            for route in array(c["candidates"],16):
                obj(route,("id","status","reason"));require(route["id"] in route_ids,"unknown route")
                require(route["status"] in ("selected","applicable","excluded","ambiguous"),"invalid route status")
                string(route["reason"]);seen.append(route["id"]);selected+=route["status"]=="selected";ambiguous+=route["status"]=="ambiguous"
            unique(seen);require(set(seen)==route_ids,"candidate case must enumerate every route")
            require(selected<=1 and not(selected and ambiguous) and ambiguous!=1,"invalid resolution outcome")
        unique(case_ids)
    elif k=="authority-boundary":
        obj(b,("boundaries","grants"))
        for zone in array(b["boundaries"],8):
            obj(zone,("id","label","members"),("detail",));ids.append(string(zone["id"]));string(zone["label"])
            if "detail" in zone:string(zone["detail"])
            for n in array(zone["members"],16):identified(n)
        members={n["id"] for zone in b["boundaries"] for n in zone["members"]}
        for g in array(b["grants"],32):
            link(g,members,members,("label","status"));require(g["status"] in ("admitted","denied","conditional"),"invalid grant status")
    elif k=="derivation":
        obj(b,("premises","rule","conclusion"),("obligations",))
        for n in array(b["premises"],12):identified(n)
        identified(b["conclusion"]);string(b["rule"])
        if "obligations" in b:
            for o in array(b["obligations"],12):string(o)
    elif k=="evaluation-phases":
        obj(b,("phases","transfers"))
        rank={}
        for i,phase in enumerate(array(b["phases"],6)):
            obj(phase,("label","steps"));string(phase["label"])
            for n in array(phase["steps"],16):identified(n);rank[n["id"]]=i
        unique([phase["label"] for phase in b["phases"]])
        for e in array(b["transfers"],24):
            link(e,rank,rank,("label",));require(rank[e["to"]]==rank[e["from"]]+1,"phase transfer must point to next phase")
    elif k=="storage-graph":
        obj(b,("nodes","references"))
        for n in array(b["nodes"],24):identified(n)
        edges=[]
        for e in array(b["references"],40):
            link(e,ids,ids,("label",));edges.append((e["from"],e["to"],e["label"]))
        unique(edges)
        indegree={i:0 for i in ids};out=defaultdict(list)
        for a,z,_ in edges:indegree[z]+=1;out[a].append(z)
        ready=[i for i in ids if indegree[i]==0];seen=[]
        while ready:
            n=ready.pop();seen.append(n)
            for z in out[n]:
                indegree[z]-=1
                if indegree[z]==0:ready.append(z)
        require(len(seen)==len(ids),"storage reference cycle is not supported")
    unique(ids)
    return set(ids)

def render_body(m,api):
    SVG,group,lines=api.SVG,api.group,api.lines
    k,b=m["kind"],m["body"];w=900;s=SVG(m,w);y=s.header()
    def strip(label,cards):
        nonlocal y
        y+=s.multiline(24,y+15,label,w-48,14,600)+12
        cols=min(4,len(cards));cw=(w-48-12*(cols-1))//cols
        for start in range(0,len(cards),cols):
            row=cards[start:start+cols];h=max(s.node_height(n,cw) for n in row)
            for i,n in enumerate(row):s.node(24+i*(cw+12),y,cw,h,n)
            y+=h+10
        y+=8
    def relation_rows(rows):
        nonlocal y
        for a,label,z in rows:
            left={"label":a};right={"label":z}
            h=max(s.node_height(left,252),s.node_height(right,252),20*len(lines(label,300,13))+28)
            s.node(24,y,252,h,left);s.node(w-276,y,252,h,right)
            s.multiline(w//2,y+17,label,310,13,600,"middle")
            s.path([(276,y+h-12),(w-276,y+h-12)],"#586574",arrow=True);y+=h+10
    if k=="coordinate-map":
        cw=310;gap=232;xs=24;xt=w-24-cw
        rows=b["source"]+b["target"]
        h=max(s.node_height({"label":c["label"],"detail":c["type"]+(" · "+c["detail"] if c.get("detail") else "")},cw) for c in rows)+10
        s.text(xs,y,b["source_label"],15,600);s.text(xt,y,b["target_label"],15,600);y+=20
        loc={}
        for col,arr in ((xs,b["source"]),(xt,b["target"])):
            for i,c in enumerate(arr):
                yy=y+i*h;loc[c["id"]]=(col,yy+h//2)
                s.node(col,yy,cw,h-6,{"label":c["label"],"detail":c["type"]+(" · "+c["detail"] if c.get("detail") else ""),"kind":c.get("kind","shape")})
        for e in b["mappings"]:
            a,sy=loc[e["from"]];z,ty=loc[e["to"]]
            s.path([(a+cw,sy),(w//2,sy),(w//2,ty),(z,ty)],"#16715B",arrow=True)
            if "label" in e:s.text(w//2,(sy+ty)//2-5,e["label"],11,600,"middle","#16715B")
        y+=max(len(b["source"]),len(b["target"]))*h
    elif k=="declaration-map":
        for d in b["declarations"]:
            n={key:value for key,value in d.items() if key in ("label","detail","kind")}
            h=s.node_height(n,w-48);s.node(24,y,w-48,h,n);y+=h+8
            for section in d["sections"]:strip(section["label"],section["members"])
    elif k=="dispatch-resolution":
        route={r["id"]:r["label"] for r in b["routes"]}
        for c in b["cases"]:
            strip(c["label"]+" · "+" × ".join(c["args"]),[{"label":route[r["id"]],"detail":r["status"]+" · "+r["reason"],"kind":"data" if r["status"]=="selected" else "neutral"} for r in c["candidates"]])
    elif k=="authority-boundary":
        names={}
        for zone in b["boundaries"]:
            strip(zone["label"]+(" · "+zone["detail"] if zone.get("detail") else ""),zone["members"])
            names.update({m["id"]:m["label"] for m in zone["members"]})
        relation_rows([(names[g["from"]],g["label"]+" · "+g["status"],names[g["to"]]) for g in b["grants"]])
    elif k=="derivation":
        strip("Premises",b["premises"]);s.path([(24,y),(w-24,y)])
        y+=s.multiline(w//2,y+19,b["rule"],w-48,13,600,"middle")+12
        strip("Conclusion",[b["conclusion"]])
        if "obligations" in b:strip("Additional obligations",[{"label":v} for v in b["obligations"]])
    elif k=="evaluation-phases":
        for i,phase in enumerate(b["phases"]):
            if i:
                labels=[t["label"] for t in b["transfers"] if t["to"] in {n["id"] for n in phase["steps"]}]
                for label in labels:s.path([(w//2,y),(w//2,y+22)],arrow=True);y+=s.multiline(w//2,y+36,label,w-48,12,600,"middle")+40
            strip(phase["label"],phase["steps"])
    elif k=="storage-graph":
        ranks={n["id"]:0 for n in b["nodes"]}
        for _ in b["nodes"]:
            for e in b["references"]:ranks[e["to"]]=max(ranks[e["to"]],ranks[e["from"]]+1)
        levels=[[n for n in b["nodes"] if ranks[n["id"]]==rank] for rank in range(max(ranks.values())+1)]
        cw=200;w=max(650,48+max(map(len,levels))*(cw+44));s=SVG(m,w);y=s.header();pos={}
        for row in levels:
            h=max(s.node_height(n,cw) for n in row);start=(w-len(row)*(cw+44)+44)//2
            for i,n in enumerate(row):pos[n["id"]]=(start+i*(cw+44),y,h,n)
            y+=h+70
        edges=[(e["from"],e["to"],e["label"]) for e in b["references"]]
        routes=route_cards({id:(x,yy,cw,h) for id,(x,yy,h,n) in pos.items()},edges,w,y-30)
        for e,(points,anchor) in zip(b["references"],routes):
            s.path(points,arrow=True)
            if anchor:
                x,yy=anchor;lw=max(28,len(e["label"])*7+16)
                s.rect(x-lw/2,yy-10,lw,20,"#FFFFFF","#657383",5);s.text(x,yy+4,e["label"],11,600,"middle")
        for x,yy,h,n in pos.values():s.node(x,yy,cw,h,n)
        y-=40
        for e in b["references"]:
            y+=s.multiline(24,y+15,pos[e["from"]][3]["label"]+" → "+pos[e["to"]][3]["label"]+" · "+e["label"],w-48,12,color="#465566")
    return s.finish(y)
