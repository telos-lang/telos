import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
const base=process.env.TELOS_SITE_URL||'http://127.0.0.1:3102';
const root='/book/apps/telos-homepage/content/book/';
const browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',headless:true});
const page=await browser.newPage({viewport:{width:1440,height:960}});
const errors=[];page.on('pageerror',e=>errors.push(e.message));
const samples=[
 ['visuals/gallery/README.md',['hierarchy','parallel-hierarchy','relation-graph','sequence','state-machine','type-lattice','structural-lanes','coordinate-map','declaration-map','dispatch-resolution','authority-boundary','derivation','evaluation-phases','storage-graph']],
 ['patterns/domain/validated-construction/README.md',['anatomy']],
 ['patterns/structural/shape-composition/README.md',['composition']],
 ['patterns/capabilities/typed-pipeline/README.md',['pipeline']],
 ['patterns/dispatch/multimethod/README.md',['matrix']],
 ['patterns/mediation/decorator/README.md',['organization-map']],
];
try{
 for(const [path,kinds] of samples){
  await page.goto(base+root+path);
  for(const kind of kinds){
   const fig=page.locator('.doc-diagram[data-diagram-kind="'+kind+'"]').first();
   await fig.waitFor({state:'visible'});
   assert(await fig.locator('.doc-diagram-node,.doc-diagram-cell,.doc-diagram-field-list,.doc-sequence-message,.doc-state-topology-node,.doc-coordinate,.doc-dispatch-route,.doc-authority-member,.doc-evaluation-step,.doc-storage-node').count()>0,kind);
   assert.equal(await fig.locator('img').count(),0,kind);
   const model=fig.getByRole('link',{name:'View diagram model'});
   assert((await model.getAttribute('href')).endsWith('.diagram.json'));
   const download=fig.getByRole('link',{name:'Export portable SVG'});
   assert((await download.getAttribute('download')).endsWith('.svg'));
  }
 }
 await page.goto(base+root+'visuals/gallery/README.md');
 const sequence=page.locator('.doc-diagram[data-diagram-kind=sequence]').first();
 const message=sequence.locator('.doc-sequence-message').first();
 await message.click();assert.equal(await message.getAttribute('aria-pressed'),'true');
 assert(await sequence.locator('.doc-sequence-inspector').isVisible());
 await message.click();assert.equal(await sequence.locator('.doc-sequence-inspector').count(),0);
 const machine=page.locator('.doc-diagram[data-diagram-kind=state-machine]').first();
 const initial=await machine.locator('.doc-machine-toolbar strong').innerText();
 await machine.locator('.doc-machine-transition button:not(:disabled)').first().click();
 assert.notEqual(await machine.locator('.doc-machine-toolbar strong').innerText(),initial);
 assert(await machine.locator('.doc-machine-trail').isVisible());
 await machine.getByRole('button',{name:'Reset state'}).click();
 assert.equal(await machine.locator('.doc-machine-toolbar strong').innerText(),initial);
 const lattice=page.locator('.doc-diagram[data-diagram-kind=type-lattice]').first();
 assert(await lattice.locator('.doc-diagram-lattice-key').isVisible());
 assert.equal(await lattice.locator('.doc-diagram-edges g[data-relation]:not([data-relation=subtype])').count(),0);
 const lanes=page.locator('.doc-diagram[data-diagram-kind=structural-lanes]').first();
 assert.equal(await lanes.locator('.doc-lane[data-lane=positional] .doc-lane-cell').count(),2);
 assert.equal(await lanes.locator('.doc-lane[data-lane=keyed] .doc-lane-cell').count(),2);
 const graph=page.locator('[data-diagram-id=semantic-relations]');
 const tree=page.locator('.doc-diagram[data-diagram-kind=hierarchy]');
 const branch=tree.getByRole('button',{name:'Collapse Object',exact:true});
 const originalNodes=await tree.locator('.doc-diagram-node').count();
 await branch.click();
 assert(await tree.getByRole('button',{name:'Expand Object',exact:true}).getAttribute('aria-expanded')==='false');
 assert(await tree.locator('.doc-diagram-node').count()<originalNodes);
 await tree.getByRole('button',{name:'Expand Object',exact:true}).click();
 assert.equal(await tree.locator('.doc-diagram-node').count(),originalNodes);
 const focus=graph.getByRole('button',{name:'Focus relationships of Readable',exact:true});
 await focus.click();
 assert.equal(await focus.getAttribute('aria-pressed'),'true');
 assert.equal(await graph.locator('.doc-diagram-legend>div').count(),1);
 assert(await graph.locator('.doc-diagram-graph-node[data-dimmed=true]').count()>0);
 await graph.getByRole('button',{name:'Clear focus'}).click();
 assert.equal(await graph.locator('.doc-diagram-legend>div').count(),3);
 assert.equal(await focus.getAttribute('aria-pressed'),'false');

 await graph.getByRole('button',{name:'Expand diagram'}).click();
 await page.getByRole('dialog').waitFor();
 assert(await page.getByRole('dialog').locator('.doc-diagram-graph-node').count()>0);
 await page.keyboard.press('Escape');await page.getByRole('dialog').waitFor({state:'hidden'});
 assert(await graph.getByRole('button',{name:'Expand diagram'}).evaluate(el=>el===document.activeElement));
 await graph.locator('summary').click();
 assert(await graph.locator('details').evaluate(el=>el.open));
 const dark=await graph.locator('.doc-diagram-node').first().evaluate(el=>getComputedStyle(el).backgroundColor);
 await page.locator('html').evaluate(el=>{el.classList.remove('dark');el.classList.add('light')});
 const light=await graph.locator('.doc-diagram-node').first().evaluate(el=>getComputedStyle(el).backgroundColor);
 assert.notEqual(dark,light,'theme-aware surfaces');
 
 await page.goto(base+root+'patterns/structural/shape-composition/README.md');
 const composition=page.locator('.doc-diagram[data-diagram-kind=composition]').first();
 await composition.locator('.doc-diagram-inputs .doc-diagram-origin-button').first().click();
 assert.equal(await composition.locator('.doc-diagram-result [data-dimmed=true]').count(),2);
 await composition.locator('.doc-diagram-inputs .doc-diagram-origin-button').first().click();
 assert.equal(await composition.locator('.doc-diagram-result [data-dimmed=true]').count(),0);
 await page.goto(base+root+'patterns/capabilities/typed-pipeline/README.md');
 await page.locator('.doc-diagram[data-diagram-kind=pipeline]').waitFor();
 assert.equal(await page.locator('.doc-diagram-pipeline').first().evaluate(el=>getComputedStyle(el).flexDirection),'row');
 await page.setViewportSize({width:390,height:844});
 await page.goto(base+root+'visuals/gallery/README.md');
 await page.locator('[data-diagram-id=semantic-relations]').waitFor();
 const sizes=await page.locator('.doc-diagram').evaluateAll(figures=>figures.map(el=>({w:el.getBoundingClientRect().width,viewport:innerWidth})));
 assert(sizes.every(s=>s.w<=s.viewport),'diagram exceeds mobile viewport');
 assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),'document overflow');
 await page.goto(base+root+'patterns/capabilities/typed-pipeline/README.md');
 await page.locator('.doc-diagram[data-diagram-kind=pipeline]').waitFor();
 assert.equal(await page.locator('.doc-diagram-stage').first().evaluate(el=>getComputedStyle(el).gridTemplateColumns.split(' ').length),1);
 assert.equal(await page.locator('.doc-diagram-pipeline').first().evaluate(el=>getComputedStyle(el).flexDirection),'column');
 assert.deepEqual(errors,[]);
 console.log('Native diagram browser smoke: all nineteen views, model/export links, modal, keyboard focus, source disclosure, sequence inspection, state navigation, lane identity, lattice direction, theme, branch collapse, graph focus, provenance tracing, adaptive pipeline and mobile overflow passed');
}finally{await browser.close()}
