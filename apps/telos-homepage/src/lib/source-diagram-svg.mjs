/** Portable source-declaration export. No browser, external font or runtime Python required.
 * Input is a declaration-map projected by projectSourceDiagrams, never an untrusted model.
 */
const xml=s=>String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&apos;"})[c]);
const palette={class:"#315b99",trait:"#7452a4",protocol:"#23748a",data:"#16715b",shape:"#23748a",object:"#315b99",method:"#98621c",callable:"#98621c",evidence:"#7452a4",static:"#586574",neutral:"#657383",value:"#16715b",family:"#98621c",metaclass:"#7452a4"};
// Hard-wrap only at code-point boundaries, preserving every character.
// A conservative fixed-width budget also leaves room for wider Unicode glyphs.
function wrap(value,limit){
 const lines=[];let row="",size=0;
 for(const c of Array.from(value)){
  const width=c.codePointAt(0)>127?2:1;
  if(size+width>limit&&row){lines.push(row);row="";size=0;}
  row+=c;size+=width;
 }
 lines.push(row);return lines;
}
export function renderSourceDiagramSvg(model){
 if(model.kind!=="declaration-map")throw new Error("Only source declaration maps can be exported");
 const W=1000,parts=[];let y=30;
 const rect=(x,y,w,h,fill,stroke,rx=8)=>parts.push(`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${rx}" fill="${fill}" stroke="${stroke}"/>`);
 const text=(x,y,value,{size=13,fill="#17212d",weight=400,mono=false}={})=>parts.push(`<text x="${x}" y="${y}" font-size="${size}" font-weight="${weight}" fill="${fill}" font-family="${mono?"ui-monospace, Menlo, Consolas, monospace":"system-ui, sans-serif"}" xml:space="preserve">${xml(value)}</text>`);
 const block=(x,value,limit,options)=>{for(const line of wrap(value,limit)){text(x,y,line,options);y+=(options?.size??13)+7;}};
 text(24,y,"TELOS / LEXICAL SOURCE PROJECTION",{size:11,fill:"#586574",weight:600});y+=31;
 block(24,model.title,65,{size:22,weight:650});y+=4;
 block(24,model.description,106,{size:12,fill:"#465566"});y+=12;
 const refs=new Map((model.source_links??[]).map(r=>[r.element,r]));
 const label=(card,x,limit)=>{block(x,card.label,limit,{size:13,mono:true,weight:600,fill:palette[card.kind]??palette.neutral});if(card.detail)block(x,card.detail,limit,{size:12,mono:true,fill:"#465566"});};
 for(const decl of model.body.declarations){
  const top=y,cardStart=parts.length;y+=23;
  label(decl,40,105);
  const root=refs.get(decl.id);if(root){block(40,"Line "+root.line,105,{size:11,mono:true,fill:"#657383"});}
  y+=11;
  for(const section of decl.sections){
   parts.push(`<path d="M24 ${y}H976" stroke="#d8dfe7"/>`);y+=20;
   text(40,y,section.label+" · "+section.members.length,{size:12,fill:"#586574",weight:600});y+=24;
   for(const member of section.members){
    const ref=refs.get(member.id);
    if(ref)text(40,y,"L"+ref.line,{size:11,mono:true,fill:"#657383"});
    label(member,110,96);y+=7;
   }
  }
  y+=5;
  parts.splice(cardStart,0,`<rect x="24" y="${top}" width="952" height="${y-top}" rx="9" fill="#ffffff" stroke="${palette[decl.kind]??palette.neutral}"/>`);
  y+=22;
 }
 text(24,y,"Source",{size:12,weight:600,fill:"#586574"});y+=22;
 for(const source of model.sources)block(24,source,110,{size:11,mono:true,fill:"#465566"});
 y+=12;
 return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${y}" viewBox="0 0 ${W} ${y}" role="img" aria-labelledby="title desc"><title id="title">${xml(model.title)}</title><desc id="desc">${xml(model.description)}</desc><rect width="100%" height="100%" fill="#f8fafc"/>${parts.join("")}</svg>\n`;
}
