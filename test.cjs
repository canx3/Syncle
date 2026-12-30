// Headless UI state tests with inert DOM elements. No OS installation calls.
const vm=require('node:vm'),fs=require('node:fs'),assert=require('node:assert/strict');
const ids={};
function node(){
 return {value:'',children:[],style:{},classList:{toggle(){}},append(...xs){this.children.push(...xs)},replaceChildren(){this.children=[]},close(){},select(){},showModal(){},scrollIntoView(){}};
}
for(const [,id] of fs.readFileSync('ui/index.html','utf8').matchAll(/id="([^"]+)"/g))ids[id]=node();
ids.prefs.checked=true;
const context=vm.createContext({document:{getElementById:id=>ids[id],createElement:node},window:{},setTimeout:fn=>queueMicrotask(fn)});
const run=code=>vm.runInContext(code,context);
run(fs.readFileSync('ui/app.js','utf8'));
const pause=()=>new Promise(r=>setTimeout(r,20));
(async()=>{
 await pause();
 assert.equal(ids.count.textContent,'3 seçim');
 ids.query.value='Chrome';ids.query.oninput();
 assert.equal(ids.list.children.length,1);
 ids.all.checked=true;ids.all.onchange();assert.equal(ids.count.textContent,'4 seçim');
 ids.query.value='';ids.query.oninput();ids.filter.onclick();ids.filter.onclick();
 assert.equal(ids.list.children.length,4);
 ids.go.onclick();ids.ok.onclick();await pause();
 ids.into.onclick();await pause();ids.action.onclick();await pause();
 assert.equal(ids.inbox.children.length,4);
 assert.equal(ids.title.textContent,'Kurulumu onayla');
 ids.cancel.onclick();await pause();assert.equal(run('plan'),null);
 ids.usb.onclick();await pause();ids.action.onclick();ids.ok.onclick();await pause();
 assert.equal(ids.inbox.children.length,4);
 ids.action.onclick();await pause();assert.equal(ids.title.textContent,'Önizleme tamamlandı');
 console.log('UI OK');
})().catch(e=>{console.error(e);process.exitCode=1});
