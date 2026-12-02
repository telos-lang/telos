#!/usr/bin/env node
// Explicit module + source outline owner selection. Never publish all preview modules into the book.
import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {parseArgs} from "node:util";
import {createSourceNavigation} from "../src/lib/source-navigation.mjs";
import {projectSourceDiagrams} from "../src/lib/source-diagrams.mjs";
const {values}=parseArgs({options:{module:{type:"string"},owner:{type:"string",multiple:true},output:{type:"string"},snapshot:{type:"string",default:".generated/source.json"}}});
if(!values.module||!values.owner?.length||!values.output)throw Error("Specify --module, exact --owner (L<number>, repeatable), --output");
const catalog=JSON.parse(readFileSync(values.snapshot,"utf8"));
const m=catalog.modules.find(m=>m.id===values.module);
if(!m)throw Error("Module not in source catalogue");
const {diagrams,skipped}=projectSourceDiagrams({...m,outline:createSourceNavigation(catalog).outlineFor(m.id)});
const result=diagrams.filter(d=>values.owner.includes(d.owner));
for(const id of values.owner)if(!result.some(d=>d.owner===id))throw Error("Unknown or unsupported source outline owner "+id);
const output=resolve(values.output);mkdirSync(output,{recursive:true});
for(const {model} of result){const path=resolve(output,model.id+".diagram.json");writeFileSync(path,JSON.stringify(model,null,2)+"\n");console.log(path);}
if(skipped.length)console.warn(JSON.stringify({skipped}));
