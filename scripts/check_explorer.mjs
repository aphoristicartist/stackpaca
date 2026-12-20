// Offline unit test of our embedded application script. No network or browser.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { runInNewContext } from "node:vm";
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";

const cli=resolve(process.argv[2]??"target/debug/stackpaca");
const page=readFileSync("src/explorer.html","utf8");
const data=execFileSync(cli,["systems","explore","--json"],{encoding:"utf8",maxBuffer:2**22});
const script=page.split("<script>")[1].split("</script>")[0];
class Element {
  children=[];
  textContent="";
  value="";
  set innerHTML(value){this.html=value;this.children=[];}
  get innerHTML(){return this.html??"";}
  append(button){this.children.push(button);}
  setAttribute(key,value){this[key]=value;}
}
const ui=Object.fromEntries([...page.matchAll(/ id="([^"]+)"/g)].map(m=>[m[1],new Element()]));
ui.data.textContent=data;
ui.scale.value="1";
const document={createElement:()=>new Element(),getElementById:id=>ui[id]};
runInNewContext(script,{document,location:{hash:""}});
const search=term=>{ui.filter.value=term;ui.filter.oninput()};
const scale=n=>{ui.scale.value=String(n);ui.scale.oninput()};
assert.equal(ui.list.children.length,JSON.parse(data).library.families);
search("webhook");
scale(4);
assert.match(ui.result.textContent,/1 allowance exceeded/);
assert.match(ui.meters.innerHTML,/120%/);
scale(1);
ui.pin.onclick();
search("edge-api");
assert.equal(ui.command.textContent,"stackpaca systems plan webhook edge-api --load 1 --assume-empty --json");
assert.match(ui.meters.innerHTML+ui.more.innerHTML,/12,000 \/ 100,000/);
search("web-preview");
assert.ok(ui.copy.disabled);
ui.pins.children[0].onclick();
assert.ok(!ui.copy.disabled);
search("file-portal");
assert.equal(ui.variants.children.length,12);
ui.nocard.checked=true;ui.nocard.onchange();
assert.equal(ui.variants.children.length,3);
ui.variants.children.find(b=>b.textContent==="edge + neon + tigris").onclick();
assert.match(ui.command.textContent,/file-portal\/edge\/neon\/tigris/);
search("empty-search-999");
assert.ok(ui.design.hidden);
ui.nocard.checked=false;
ui.topic.value="";
for(const item of JSON.parse(data).designs){
  search(item.id);
  assert.ok(!ui.design.hidden);
  assert.equal(ui.title.textContent,item.title);
  for(const factor of [1,2,4,10]){
    scale(factor);
    const expected=item.metrics.filter(m=>m.base*(m.variable?factor:1)>m.limit).length;
    assert.equal(ui.result.className==="over",expected>0,item.id);
  }
}
console.log("Explorer controls and per-meter traffic checks passed for all designs.");
