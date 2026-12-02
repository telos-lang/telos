// Ranked navigation over the same source declarations used by symbol hover.
const normalize=s=>s.toLowerCase().replace(/[^a-z0-9]/g,"");
const initials=s=>s.replace(/([a-z0-9])([A-Z])/g,"$1 $2").split(/[^A-Za-z0-9]+/).filter(Boolean).map(w=>w[0]).join("").toLowerCase();
function subsequence(needle,haystack){
 let at=-1,first=-1,gaps=0;
 for(const c of needle){const next=haystack.indexOf(c,at+1);if(next<0)return -1;if(first<0)first=next;else gaps+=next-at-1;at=next;}
 return Math.max(8,45-gaps-first);
}
function match(term,value){
 const q=term.toLowerCase(),v=value.toLowerCase(),n=normalize(term),h=normalize(value);
 if(!n)return -1;
 if(v===q)return 130;
 if(h===n)return 122;
 if(v.startsWith(q))return 100;
 if(h.startsWith(n))return 95;
 if(v.includes(q))return 75;
 if(h.includes(n))return 65;
 if(initials(value).startsWith(n))return 85;
 return subsequence(n,h);
}
export function rankSourceSearch(items,query,activeModule="",mode="symbols",limit=60){
 const attributeQuery=mode==="symbols"&&query.trim().startsWith("@");
 const raw=attributeQuery?query.trim().slice(1):query.trim();
 const callStart=mode==="symbols"?raw.search(/[([]/):-1;
 const selectorQuery=callStart>=0&&/[)\]]$/.test(raw)?raw.slice(callStart).replace(/\s+/g,""):null;
 const head=callStart>=0?raw.slice(0,callStart):raw;
 const terms=head.split(/[\s./#:\\]+/).filter(Boolean);
 const qualified=terms.length>1;
 const ranked=[];
 for(const item of items){
  if(attributeQuery&&!item.isAttribute)continue;
  const qualifiedName=[item.moduleName,item.owner,item.name].filter(Boolean).join(".");
  const full=mode==="files"?item.moduleId:qualifiedName;
  const selectorHead=item.qualifiedSelector?.split(/[([]/)[0]||"";
  const compact=s=>s.replace(/\s+/g,"").toLowerCase();
  const prefix=item.qualifiedSelector&&item.selector?item.qualifiedSelector.slice(0,-item.selector.length):"";
  const forms=[item.selector,item.canonicalSelector,item.typedSelector].filter(Boolean).flatMap(s=>[s,prefix+s,item.owner?item.moduleName+"."+prefix+s:prefix+s,prefix.endsWith("::")?"::"+s:"#"+s]);
  const exactSelector=mode==="symbols"&&raw&&forms.some(s=>compact(s)===compact(raw));
  if(selectorQuery&&!exactSelector)continue;
  const explicitSide=mode==="symbols"&&(/#|::/.test(head));
  if(explicitSide&&!exactSelector){
   const side=head.includes("::")?"::":"#";
   const at=head.lastIndexOf(side),owner=head.slice(0,at),base=head.slice(at+side.length);
   if(!prefix.endsWith(side)||!item.selector)continue;
   if(owner&&compact(owner)!==compact(prefix.slice(0,-side.length))&&compact(owner)!==compact(item.moduleName+"."+prefix.slice(0,-side.length)))continue;
   if(base&&!compact(item.selector).startsWith(compact(base)))continue;
  }
  let score=0,valid=true;
  for(let i=0;i<terms.length&&!exactSelector&&!explicitSide;i++){
   const t=terms[i],last=i===terms.length-1;
   const primary=match(t,item.name),context=Math.max(match(t,item.owner||""),match(t,item.moduleName),match(t,full));
   const best=qualified&&!last?Math.max(context,primary-12):Math.max(primary,context-28);
   if(best<0){valid=false;break;}score+=best;
  }
  if(!valid)continue;
  if(head&&head.toLowerCase()===item.name.toLowerCase())score+=160;
  if(mode==="symbols"&&head&&selectorHead&&(head.toLowerCase()===selectorHead.toLowerCase()||head.toLowerCase()===qualifiedName.toLowerCase()))score+=180;
  if(exactSelector)score+=400;
  if(raw&&normalize(raw)===normalize([item.owner,item.name].filter(Boolean).join(".")))score+=50;
  if(raw&&normalize(raw)===normalize(full))score+=60;
  if(mode==="files"&&raw){
   const path=raw.toLowerCase().replaceAll("\\","/").replace(/^\/+/,"");
   const actual=item.moduleId.toLowerCase();
   const qualifiedPath=item.moduleName.replaceAll(".","/").toLowerCase()+(item.name.endsWith("/.telos")?"/.telos":".telos");
   if(actual===path||actual.endsWith("/"+path)||qualifiedPath===path||qualifiedPath.endsWith("/"+path))score+=180;
   else if(actual.includes("/"+path)||qualifiedPath.startsWith(path))score+=45;
  }
  if(item.moduleId===activeModule)score+=raw?15:100;
  else if(activeModule&&item.moduleId.split("/").slice(0,2).join("/")===activeModule.split("/").slice(0,2).join("/"))score+=raw?4:20;
  if(!raw&&!item.owner)score+=10;
  ranked.push({item,score});
 }
 ranked.sort((a,b)=>b.score-a.score||a.item.moduleName.localeCompare(b.item.moduleName)||a.item.line-b.item.line||a.item.name.localeCompare(b.item.name));
 return {total:ranked.length,items:ranked.slice(0,limit).map(x=>x.item)};
}
