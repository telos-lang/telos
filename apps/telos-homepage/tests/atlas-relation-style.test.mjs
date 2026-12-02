import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {RELATIONS} from '../src/lib/atlas/layout.ts';
const atlas=JSON.parse(readFileSync('content/atlas/core.json','utf8'));
test('every relation has a distinct non-color visual signature',()=>{
 const styles=Object.values(RELATIONS);
 assert.equal(new Set(styles.map(s=>s.head+':'+(s.dash??'solid'))).size,styles.length);
 for(const edge of atlas.edges)assert(RELATIONS[edge.kind]?.head,edge.kind);
});
test('hierarchy and realization use conventional hollow triangles with distinct shafts',()=>{
 assert.equal(RELATIONS.inherits.head,'triangle');
 assert.equal(RELATIONS.inherits.dash,undefined);
 assert.equal(RELATIONS.conforms.head,'triangle');
 assert(RELATIONS.conforms.dash);
 assert.equal(RELATIONS.subtype.head,'chevron');
 assert.notEqual(RELATIONS.bottom.dash,RELATIONS.requires.dash);
});
