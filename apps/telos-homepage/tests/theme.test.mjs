import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";

const css=readFileSync("src/app/theme.css","utf8");
function luminance(hex){
 const [r,g,b]=[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);
 return .2126*r+.7152*g+.0722*b;
}
function ratio(a,b){const [l,h]=[luminance(a),luminance(b)].sort((x,y)=>x-y);return (h+.05)/(l+.05)}
for(const mode of ["dark","light"]){
 const selector=mode==="light"?String.raw`:root\.light`:":root";
 const block=css.match(new RegExp(selector+String.raw`\s*\{([^}]+)\}`))[1];
 const palette=Object.fromEntries([...block.matchAll(/--([\w-]+):\s*(#[\da-fA-F]{6})/g)].map(m=>[m[1],m[2]]));
 test(mode+" theme: syntax and principal text contrast",()=>{
  const pairs=Object.keys(palette).filter(k=>k.startsWith("tok-")).flatMap(k=>[[k,"code-bg"],[k,"code-selected"]]);
  pairs.push(["code-fg","code-bg"],["code-line","code-gutter"],["primary-foreground","primary"],["foreground","background"],["muted-foreground","panel"],["faint","panel"]);
  pairs.push(...Object.keys(palette).filter(k=>k.startsWith("decl-")).flatMap(k=>[[k,"panel"],[k,"accent"],[k,"code-selected"]]));
  const declarationColors=["decl-class","decl-trait","decl-type","decl-data","decl-data-product","decl-data-sum","decl-data-variant","decl-data-component","decl-protocol"];
  assert(declarationColors.every(k=>palette[k]),"complete declaration palette");
  assert.equal(new Set(declarationColors.map(k=>palette[k])).size,declarationColors.length);
  pairs.push(...Object.keys(palette).filter(k=>k.startsWith("edge-")).map(k=>[k,"canvas"]));
  for(const [fg,bg] of pairs)assert(ratio(palette[fg],palette[bg])>=4.5,fg+" / "+bg+" contrast "+ratio(palette[fg],palette[bg]).toFixed(2));
 });
}
