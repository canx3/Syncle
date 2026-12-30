// Headless UI state tests with inert DOM elements. No OS installation calls.
const vm=require('node:vm'),fs=require('node:fs'),assert=require('node:assert/strict');
const ids={};
function node(){
 return {setAttribute(){},value:'',children:[],style:{},classList:{toggle(){}},append(...xs){this.children.push(...xs)},replaceChildren(){this.children=[]},close(){},select(){},showModal(){},scrollIntoView(){}};
}
for(const [,id] of fs.readFileSync('ui/index.html','utf8').matchAll(/id="([^"]+)"/g))ids[id]=node();
ids.prefs.checked=true;
const context=vm.createContext({localStorage:{getItem(){},setItem(k,v){this[k]=v}},document:{documentElement:{dataset:{}},getElementById:id=>ids[id],createElement:node},window:{},setTimeout:fn=>queueMicrotask(fn)});
const run=code=>vm.runInContext(code,context);
run(fs.readFileSync('ui/app.js','utf8'));
const pause=()=>new Promise(r=>setTimeout(r,20));
(async()=>{
 await pause();
 assert.equal(ids.count.textContent,'3 selected');
 ids.query.value='Chrome';ids.query.oninput();
 assert.equal(ids.list.children.length,1);
 ids.all.checked=true;ids.all.onchange();assert.equal(ids.count.textContent,'4 selected');
 ids.query.value='';ids.query.oninput();ids.filter.onclick();ids.filter.onclick();
 assert.equal(ids.list.children.length,4);
 ids.go.onclick();ids.ok.onclick();await pause();
 ids.into.onclick();await pause();ids.action.onclick();await pause();
 assert.equal(ids.inbox.children.length,4);
 assert.equal(ids.title.textContent,'Review installation');
 ids.cancel.onclick();await pause();assert.equal(run('plan'),null);
 ids.usb.onclick();await pause();ids.action.onclick();ids.ok.onclick();await pause();
 assert.equal(ids.inbox.children.length,4);
 ids.action.onclick();await pause();assert.equal(ids.title.textContent,'Preview complete');
 ids.dark.onclick();assert.equal(context.localStorage['syncle.theme'],'dark');
 const rows=run("inventory({ids:['Google.Chrome','google.chrome','Microsoft.VCRedist.2015+.x64','Microsoft.DotNet.DesktopRuntime.8','Microsoft.VisualStudioCode'],supported:[],names:[{name:'Google Chrome',icon:'a'},'Google Chrome (x64)','NVIDIA Graphics Driver 522.0','Microsoft Visual Studio Code (User)']})");
 assert.equal(rows.length,2);assert.equal(rows[0].icon,'a');
 ids.list.children[0].oncontextmenu({preventDefault(){},clientX:10,clientY:10});
 ids.details.onclick();assert.match(ids.fields.textContent,/Visual Studio Code/);
 console.log('UI OK');
})().catch(e=>{console.error(e);process.exitCode=1});

if(process.platform==='win32'){
 const script=fs.readFileSync('src/inventory.ps1','utf8');
 const output=require('node:child_process').execFileSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',script],{maxBuffer:32*1024*1024});
 const rows=JSON.parse(output);
 assert.ok(Array.isArray(rows));
 for(const row of rows){
  assert.ok(row.name);
  if(row.icon)assert.ok(row.icon.startsWith('iVBOR'));
 }
 console.log('Inventory OK',rows.length,rows.filter(r=>r.icon).length,'icons');
}
