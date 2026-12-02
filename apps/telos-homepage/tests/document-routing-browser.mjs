import assert from "node:assert/strict";
import {readFileSync,mkdirSync} from "node:fs";
import {chromium} from "playwright-core";
const snapshot=JSON.parse(readFileSync(".generated/book.json","utf8"));
const base=process.env.TELOS_SITE_URL||"http://127.0.0.1:3102";
const types=new Set(["relation-graph","type-lattice","state-machine","storage-graph"]);
const models=new Map();
for(const p of snapshot.pages)for(const [href,l] of Object.entries(p.links))if(l.diagram&&types.has(l.diagram.kind)&&p.body.split("\n").some(line=>line.includes("![")&&line.includes("]("+href+")")))models.set(l.diagram.id,{id:p.id,model:l.diagram});
const browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",headless:true});
const page=await browser.newPage({viewport:{width:1550,height:1100}});
const errors=[];page.on("pageerror",e=>errors.push(e.message));
let count=0,edges=0,labels=0,unlabeled=0;
const hit=(a,b,r)=>a.x===b.x?a.x>r.x+.1&&a.x<r.x+r.w-.1&&Math.min(a.y,b.y)<r.y+r.h-.1&&Math.max(a.y,b.y)>r.y+.1:a.y===b.y?a.y>r.y+.1&&a.y<r.y+r.h-.1&&Math.min(a.x,b.x)<r.x+r.w-.1&&Math.max(a.x,b.x)>r.x+.1:true;
try{
 const checked=new Set();
 for(const {id} of models.values()){
  if(checked.has(id))continue;checked.add(id);
  const response=await page.goto(base+"/book/"+id.split("/").map(encodeURIComponent).join("/"));assert(response?.ok(),id);
  const figures=await page.locator(".doc-diagram").evaluateAll(figs=>figs.filter(f=>f.querySelector("path[data-route]")).map(f=>{
   const nodes=[...f.querySelectorAll("[data-node-id]")].map(n=>({id:n.dataset.nodeId,x:n.offsetLeft,y:n.offsetTop,w:n.offsetWidth,h:n.offsetHeight}));
   const routes=[...f.querySelectorAll("path[data-route]")].map(p=>({from:p.parentElement.dataset.from,to:p.parentElement.dataset.to,points:JSON.parse(p.dataset.route),label:!!p.parentElement.querySelector("rect")}));
   return {id:f.dataset.diagramId,nodes,routes};
  }));
  for(const fig of figures){
   if(!models.has(fig.id)||models.get(fig.id).done)continue;
   models.get(fig.id).done=true;count++;edges+=fig.routes.length;
   for(const route of fig.routes){if(route.label)labels++;else unlabeled++;
    for(let i=1;i<route.points.length;i++)for(const n of fig.nodes){
     if(i===1&&n.id===route.from||i===route.points.length-1&&n.id===route.to)continue;
     assert(!hit(route.points[i-1],route.points[i],n),fig.id+" edge "+route.from+" → "+route.to+" hits "+n.id);
    }
   }
  }
 }
 assert.equal(count,models.size);assert.deepEqual(errors,[]);
 await page.goto(base+"/book/apps/telos-homepage/content/book/patterns/behavioral/operation-capability/README.md#diagram-universe-callable-class-relations");
 const graph=page.locator('[data-diagram-id=universe-callable-class-relations]');
 await graph.locator(".doc-workspace[data-auto-fit=true]").waitFor();
 await page.waitForFunction(()=>Number(document.querySelector("[data-diagram-id=universe-callable-class-relations] .doc-workspace-percent")?.textContent?.replace("%",""))<100);
 assert(await graph.locator(".doc-diagram-graph-viewport").evaluate(el=>el.scrollWidth<=el.clientWidth+2),"wide graph fits reading column");
 await graph.getByRole("button",{name:"Focus relationships of Family<+P>",exact:true}).click();
 assert.match(await graph.locator(".doc-source-entry[data-selected=true]").innerText(),/class Family/);
 assert((await graph.locator(".doc-source-entry[data-selected=true] a").getAttribute("href")).endsWith("#L11"));
 await graph.getByRole("button",{name:"Clear focus",exact:true}).click();
 await graph.getByRole("button",{name:"Explore",exact:true}).click();
 mkdirSync(".generated/diagram-previews",{recursive:true});
 await graph.screenshot({path:".generated/diagram-previews/universe-callable-routed.png"});
 console.log(JSON.stringify({models:count,edges,labels,unlabeled,sourceLink:"passed"}));
}finally{await browser.close()}
