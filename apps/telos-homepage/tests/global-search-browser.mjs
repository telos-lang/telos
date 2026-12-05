import {chromium} from "playwright-core";
import assert from "node:assert/strict";
const base=process.env.TELOS_SITE_URL||"http://127.0.0.1:3102";
const browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",headless:true});
const page=await browser.newPage({viewport:{width:1512,height:982}});page.setDefaultTimeout(20000);
const dialog=page.getByRole("dialog",{name:"Search Telos"}),input=()=>dialog.getByRole("combobox");
const tab=async name=>dialog.getByRole("button",{name,exact:true}).click();
const ready=async()=>{await page.waitForFunction(()=>!document.querySelector(".navigator-spinner")&&!!document.querySelector(".navigator-result.active"));};
try{
 await page.goto(base);
 await page.getByRole("button",{name:"Search Telos",exact:true}).click();
 await dialog.waitFor();assert.equal(await dialog.count(),1);
 await input().fill("List");await ready();
 for(const label of ["Documents","Symbols","Modules","Files","Actions","All"]){await tab(label);assert.equal(await input().inputValue(),"List");}
 await tab("Symbols");await input().fill("List#append(_)");await ready();
 assert.equal(await dialog.locator(".navigator-result.active strong").textContent(),"List#append(_)");
 await tab("Files");await input().fill("list.telos:13");await ready();
 assert((await dialog.locator(".navigator-preview-location").innerText()).includes(":13"));
 await tab("Modules");await input().fill("universe.collection.list");await ready();
 assert.equal(await dialog.locator(".navigator-result.active strong").textContent(),"universe.collection.list");
 await tab("Documents");await input().fill("Associated-Stage Composition");await ready();
 await page.keyboard.press("Enter");await page.getByRole("heading",{name:"Associated-Stage Composition",exact:true}).waitFor();
 await page.getByRole("button",{name:"Search Telos",exact:true}).click();
 await input().fill("> switch to light theme");await ready();await page.keyboard.press("Enter");
 await dialog.waitFor({state:"hidden"});assert.equal(await page.locator("html").evaluate(e=>e.classList.contains("light")),true);
 await page.getByRole("button",{name:"Search Telos",exact:true}).click();
 await input().fill("sym: @retry");await ready();assert.equal(await dialog.locator(".navigator-result.active strong").textContent(),"@retry");
 await page.keyboard.press("Escape");await dialog.waitFor({state:"hidden"});
 for(const route of ["/reference","/atlas","/source"]){
  await page.goto(base+route);await page.getByRole("button",{name:"Search Telos",exact:true}).click();await dialog.waitFor();assert.equal(await dialog.count(),1);await page.keyboard.press("Escape");
 }
 console.log("Global search browser: single dialog, six tabs, preserved query, symbols, files, modules, documents, actions, prefixes, cross-route access.");
}finally{await browser.close()}
