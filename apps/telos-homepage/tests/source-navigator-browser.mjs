import {chromium} from "playwright-core";
import assert from "node:assert/strict";
const base=process.env.TELOS_SITE_URL;
const browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",headless:true});
const page=await browser.newPage({viewport:{width:1512,height:982}});page.setDefaultTimeout(15000);
const errors=[];page.on("pageerror",e=>errors.push(e.message));
const module="/source/packages/universe/src/collection/list.telos";
try{
 await page.goto(base+module);
 assert.equal(await page.locator(".source-nav input").count(),0);
 for(const key of ["p","t"]) {
  assert.equal(await page.evaluate(key=>window.dispatchEvent(new KeyboardEvent("keydown",{key,metaKey:true,bubbles:true,cancelable:true})),key),true);
  assert.equal(await page.getByRole("dialog",{name:"Search Telos"}).count(),0);
 }
 await page.getByRole("button",{name:"Go to symbol",exact:true}).click();
 const dialog=page.locator(".source-navigator");
 await dialog.waitFor();
 await page.getByRole("combobox",{name:"Search symbols"}).fill("List.append");
 await page.waitForFunction(()=>document.querySelector('.navigator-result.active strong')?.textContent==="List#append(_)"&&!document.querySelector(".navigator-spinner"));
 assert((await dialog.locator(".navigator-preview").innerText()).includes("List#append(_)"));
 assert((await dialog.locator(".navigator-owner").first().innerText()).includes("List"));
 const iconShape=async loc=>loc.evaluate(el=>({kind:el.dataset.declarationKind,color:getComputedStyle(el).color,glyph:el.querySelector("svg").getAttribute("class"),paths:el.querySelector("svg").innerHTML}));
 const listIcon=await iconShape(dialog.locator('.navigator-result.active .declaration-icon'));
 const previewIcon=await iconShape(dialog.locator('.navigator-preview .symbol-heading .declaration-icon'));
 const outlineIcon=await iconShape(page.locator('.module-outline .source-entry').filter({hasText:/append\(_\)/}).first().locator('.declaration-icon'));
 assert.deepEqual(listIcon,previewIcon);assert.deepEqual(listIcon,outlineIcon);assert.equal(listIcon.kind,'method');
 await page.screenshot({path:".generated/source-symbol-navigator.png"});
 await page.getByRole("combobox",{name:"Search symbols"}).fill("@retry");
 await page.waitForFunction(()=>document.querySelector(".navigator-result.active strong")?.textContent==="@retry"&&!document.querySelector(".navigator-spinner"));
 const attrList=await iconShape(dialog.locator(".navigator-result.active .declaration-icon"));
 const attrPreview=await iconShape(dialog.locator(".navigator-preview .symbol-heading .declaration-icon"));
 assert.equal(attrList.kind,"attribute");
 assert.deepEqual(attrList,attrPreview);
 assert.equal(attrList.glyph,"telos-declaration-glyph");
 for(const [query,label,kind,custom] of [["universe.option.Option","Option","sum-data",false],["http.model.response.Response","Response","product-data",true],["List#size","List#size","property",true],["Error#kind=(_)","Error#kind=(_)","setter",true],["List#[_]","List#[_]","subscript",true],["List#[_]=(_)","List#[_]=(_)","subscript setter",true]]){
  await page.getByRole("combobox",{name:"Search symbols"}).fill(query);
  await page.waitForFunction(label=>document.querySelector(".navigator-result.active strong")?.textContent===label&&!document.querySelector(".navigator-spinner"),label);
  const resultIcon=await iconShape(dialog.locator(".navigator-result.active .declaration-icon"));
  const detailIcon=await iconShape(dialog.locator(".navigator-preview .symbol-heading .declaration-icon"));
  assert.equal(resultIcon.kind,kind);assert.deepEqual(resultIcon,detailIcon);assert.equal(resultIcon.glyph==="telos-declaration-glyph",custom);
 }
 for(const [query,operator] of [["Any#==(_)","=="],["Any#===(_)","==="],["PartialOrd#<=>(_)","<=>"],["Quantity#*(_)","*"]]){
  await page.getByRole("combobox",{name:"Search symbols"}).fill(query);
  await page.waitForFunction(label=>document.querySelector(".navigator-result.active strong")?.textContent===label&&!document.querySelector(".navigator-spinner"),query);
  const result=dialog.locator(".navigator-result.active .declaration-icon");
  const detail=dialog.locator(".navigator-preview .symbol-heading .declaration-icon");
  assert.equal(await result.getAttribute("data-operator"),operator);
  assert.equal(await result.locator("svg text").textContent(),operator);
  assert.deepEqual(await iconShape(result),await iconShape(detail));
 }
 await page.getByRole("combobox",{name:"Search symbols"}).fill("List.append");
 await page.waitForFunction(()=>document.querySelector(".navigator-result.active strong")?.textContent==="List#append(_)"&&!document.querySelector(".navigator-spinner"));
 await page.keyboard.press("ArrowDown");
 assert.equal(await dialog.locator('[aria-selected="true"]').count(),1);
 await page.keyboard.press("ArrowUp");
 await page.keyboard.press("Enter");
 await page.waitForFunction(()=>!!document.querySelector(".source-symbol:target")&&document.querySelector(".source-symbol:target")?.textContent==="append");
 await page.getByRole("button",{name:"Go to file",exact:true}).click();
 const input=page.getByRole("combobox",{name:"Search files"});
 await input.fill("universe/iteration/iter.telos:13");
 await page.waitForFunction(()=>document.querySelector('.navigator-result.active strong')?.textContent==="iter.telos"&&!document.querySelector(".navigator-spinner"));
 assert((await dialog.locator(".navigator-preview").innerText()).includes("Source preview"));
 await page.screenshot({path:".generated/source-file-navigator.png"});
 await page.keyboard.press("Enter");
 await page.waitForURL("**/source/packages/universe/src/iteration/iter.telos#L13");
 await page.waitForFunction(()=>!!document.querySelector("#L13.line-selected"));
 await page.getByRole("button",{name:"Go to symbol",exact:true}).click();await page.getByRole("combobox",{name:"Search symbols"}).waitFor();
 await page.keyboard.press("Escape");await dialog.waitFor({state:"hidden"});
 await page.getByRole("button",{name:"Toggle color theme"}).click();
 await page.getByRole("button",{name:"Go to file",exact:true}).click();await dialog.waitFor();
 await page.keyboard.press("Escape");
 await page.setViewportSize({width:390,height:844});
 await page.getByRole("button",{name:"Packages",exact:true}).click();
 await page.getByRole("button",{name:"Go to symbol",exact:true}).click();
 await page.getByRole("combobox",{name:"Search symbols"}).fill("Iter.next");
 await page.waitForFunction(()=>!!document.querySelector(".navigator-result.active")&&!document.querySelector(".navigator-spinner"));
 const r=await dialog.boundingBox();assert(r.x>=0&&r.x+r.width<=390&&r.y>=0&&r.y+r.height<=844);
 await page.screenshot({path:".generated/source-navigator-mobile.png"});
 assert.deepEqual(errors,[]);
 console.log("Navigator browser: compact tree, symbol hierarchy, previews, keyboard selection, exact anchor, file:line, shortcuts, light mode, mobile.");
}finally{await browser.close()}
