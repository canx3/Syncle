// Headless UI state tests with inert DOM elements. No OS installation calls.
const vm=require('node:vm'),fs=require('node:fs'),assert=require('node:assert/strict');
const ids={};
function node(){
 return {setAttribute(){},value:'',children:[],style:{},classList:{toggle(){}},append(...xs){this.children.push(...xs)},replaceChildren(){this.children=[]},close(){},select(){},showModal(){},scrollIntoView(){}};
}
for(const [,id] of fs.readFileSync('ui/index.html','utf8').matchAll(/id="([^"]+)"/g))ids[id]=node();
ids.prefs.checked=true;
const context=vm.createContext({localStorage:{getItem(k){return this[k]},setItem(k,v){this[k]=v}},document:{documentElement:{dataset:{}},getElementById:id=>ids[id],createElement:node},window:{},setTimeout:fn=>queueMicrotask(fn)});
const run=code=>vm.runInContext(code,context);
run(fs.readFileSync('ui/app.js','utf8'));
const pause=()=>new Promise(r=>setTimeout(r,20));
(async()=>{
 await pause();
 assert.equal(ids.count.textContent,'3 selected');
 ids.query.value='Chrome';ids.query.oninput();
 assert.equal(ids.list.children.length,1);
 ids.all.checked=true;ids.all.onchange();assert.equal(ids.count.textContent,'4 selected');
 ids.query.value='';ids.query.oninput();ids.filter.onclick();
 assert.equal(ids.list.children.length,4);
 ids.profiles.onclick();ids.options.children[0].onclick();ids.secret.value='Work';ids.ok.onclick();await pause();
 run("selected.clear()");ids.profiles.onclick();ids.options.children[1].children[1].onclick();await pause();
 assert.equal(run("selected.size"),4);
 ids.go.onclick();ids.secret.value='123';ids.ok.onclick();await pause();
 assert.equal(ids.note.textContent,'Enter six digits.');
 ids.go.onclick();ids.ok.onclick();await pause();
 assert.equal(ids.status.textContent,'Connected · PC');
 ids.go.onclick();await pause();assert.equal(ids.status.textContent,'Connected · PC');
 ids.disconnect.onclick();await pause();assert.equal(ids.status.textContent,'Disconnected ▾');
 assert.equal(ids.reconnect.hidden,false);
 ids.reconnect.onclick();await pause();assert.equal(ids.status.textContent,'Connected · PC');
 ids.into.onclick();await pause();ids.action.onclick();await pause();
 assert.equal(ids.inbox.children.length,4);
 assert.equal(ids.title.textContent,'Review installation');
 run("plan.items[0].include.checked=false");
 ids.action.onclick();await pause();assert.equal(ids.title.textContent,'Preview complete');
 assert.equal(run("plan.items[0].status.textContent"),'Skipped');
 ids.action.onclick();await pause();assert.equal(ids.title.textContent,'Review installation');
 ids.disconnect.onclick();await pause();assert.equal(run('plan'),null);
 ids.usb.onclick();await pause();ids.action.onclick();ids.ok.onclick();await pause();
 assert.equal(ids.inbox.children.length,4);
 ids.action.onclick();await pause();assert.equal(ids.title.textContent,'Preview complete');
 ids.dark.onclick();assert.equal(context.localStorage['syncle.theme'],'dark');
 const rows=run("inventory({ids:['Google.Chrome','google.chrome','namazso.PawnIO','Microsoft.WindowsSDK.10.0.28000','Microsoft.VCRedist.2015+.x64','Microsoft.DotNet.DesktopRuntime.8','Microsoft.VisualStudioCode'],supported:[],names:[{name:'Google Chrome',icon:'a'},'Google Chrome (x64)','28000','Calculator','Clipchamp','PawnIO','NVIDIA Graphics Driver 522.0','Microsoft Visual Studio Code (User)']})");
 const manualRows=run("inventory({ids:['Google.Chrome'],supported:[],names:[{name:'Google Chrome',registered:true},{name:'rustyfiles',registered:true},{name:'RustyFiles',registered:true},'Shortcut']})");
 assert.equal(manualRows.length,2);
 assert.equal(manualRows[1].manual,true);
 assert.equal(manualRows[1].id,'');
 assert.equal(rows.length,2);assert.equal(rows[0].icon,'a');
 ids.list.children[0].oncontextmenu({preventDefault(){},clientX:10,clientY:10});
 ids.details.onclick();assert.match(ids.fields.textContent,/Visual Studio Code/);
 ids.light.onclick();assert.equal(context.localStorage['syncle.theme'],'light');
 run("filter=0;apps=inventory({ids:['Google.Chrome'],supported:[],names:[{name:'Google Chrome',icon:'broken'}]});render()");
 assert.equal(ids.list.children[0].children[1].textContent,'G');
 const calls=[];
 let failed=false,offerExtra=false;
 const native=vm.createContext({
  document:context.document,localStorage:context.localStorage,
  setInterval(){},setTimeout:fn=>setTimeout(fn,1),
  window:{__TAURI__:{core:{invoke:async(cmd,args)=>{
   if(cmd==='scan')return {ids:['Example.Installed'],names:[],supported:[]};
   if(cmd==='installed_ids')return ['Example.Installed'];
   if(cmd==='peers')return [['Peer-a','Office'],['Peer-b','Laptop']];
   if(cmd==='receive')return {items:['Example.Installed','Example.New','Example.Skip'].map(id=>({id,prefs:{}}))};
   if(cmd==='windows_choices')return {AppsUseLightTheme:0};
   if(cmd==='checkpoint'&&offerExtra){
    offerExtra=false;
    setTimeout(()=>{
     assert.ok(!calls.includes('@windows'));
     assert.equal(vm.runInContext("plan.items[3].fields.get('TaskbarEndTask').disabled",native),true);
     ids.inbox.children[5].children[0].checked=false;
     ids.inbox.children[3].children[1].onclick();
    },5);
    return [false,{items:[{id:'@windows',prefs:{AppsUseLightTheme:1,TaskbarEndTask:1}},{id:'Skip.Extra',prefs:{}}]}];
   }
   if(cmd==='approve'){
    if(args.id==='@windows')assert.deepEqual([...args.keys],['AppsUseLightTheme']);
    calls.push(args.id);
    if(!failed&&args.id==='Example.New'){failed=true;throw Error('Unavailable')}
    return 'Installed';
   }
  }}}}
 });
 vm.runInContext(fs.readFileSync('ui/app.js','utf8'),native);
 await pause();
 ids.into.onclick();await pause();ids.action.onclick();await pause();
 assert.equal(ids.inbox.children[0].children[2].textContent,'Already installed');
 assert.equal(ids.inbox.children[1].children[2].textContent,'Will install');
 ids.inbox.children[2].children[0].checked=false;
 ids.action.onclick();await pause();assert.equal(ids.retry.hidden,false);
 ids.retry.onclick();await pause();
 assert.deepEqual(calls,['Example.Installed','Example.New','Example.New']);
 assert.equal(ids.retry.hidden,true);
 offerExtra=true;
 ids.action.onclick();await pause();
 await ids.action.onclick();
 assert.equal(calls.at(-1),'@windows');
 assert.ok(!calls.includes('Skip.Extra'));
 // Drop the connection during each native step. A successful step is never replayed.
 for(const step of [false,true])for(const success of [false,true]){
  const events=[];
  let lost=false,dropped=false,resumed=false;
  const mock=async(cmd,args)=>{
   if(cmd==='scan')return {ids:[],names:[],supported:[]};
   if(cmd==='installed_ids')return [];
   if(cmd==='peers')return [['Peer-a','Office']];
   if(cmd==='connection')return [true,'Office','Peer-a'];
   if(cmd==='receive')return {items:['First','Current','Excluded','Last'].map(id=>({id,prefs:id==='Current'?{theme:1}:{}}))};
   if(cmd==='checkpoint'){
    assert.equal(args.snapshot.rows[2][1],'Skipped');
    if(lost)throw Error('Offline');
    return false;
   }
   if(cmd==='resume_review'){lost=false;resumed=true;return true}
   if(cmd==='approve'){
    events.push(args.id+':'+args.settings);
    if(args.id==='Current'&&args.settings===step&&!dropped){
     dropped=lost=true;
     if(!success)throw Error('Interrupted');
    }
    return 'OK';
   }
  };
  const box=vm.createContext({document:context.document,localStorage:context.localStorage,
   setInterval(){},setTimeout:fn=>setTimeout(fn,1),window:{__TAURI__:{core:{invoke:mock}}}});
  vm.runInContext(fs.readFileSync('ui/app.js','utf8'),box);
  await pause();
  await vm.runInContext('receiving=true;read(null,session)',box);
  ids.inbox.children[2].children[0].checked=false;
  const work=ids.action.onclick();
  await pause();
  assert.equal(ids.recover.hidden,false);
  assert.ok(!events.includes('Last:false'));
  await ids.recover.onclick();
  await work;
  assert.ok(resumed);
  const expected=['First:false','Current:false','Current:true','Last:false'];
  if(!success)expected.splice(step?2:1,0,'Current:'+step);
  assert.deepEqual(events,expected);
  assert.equal(ids.progress.value,100);
 }
 vm.runInContext("draw({names:['a','b','c'],index:1,done:1048576,bytes:1048576,total:2097152,elapsed:1000})",context);
 assert.match(ids.stats.textContent,/1 \/ 3 complete · 50% .*8.4 Mbps · 0m 1s left/);
 await ids.pause.onclick();
 assert.equal(ids.pause.textContent,'Resume');
 await ids.pause.onclick();
 assert.equal(ids.pause.textContent,'Pause');
 run("selected.clear();selected.add('Google.Chrome');selected.add('Keep');selected.add('Retry');selected.add(win);filter=1");
 const report="clearCompletedApps([['Google.Chrome','Done'],['Keep','Skipped'],['Retry','Failed'],[win,'Done']])";
 run(report);
 assert.deepEqual([...run('selected')],['Keep','Retry','@windows']);
 run("selected.add('Google.Chrome')");
 run(report);
 assert.ok(run("selected.has('Google.Chrome')"));
 run("canQueue=true;selected.clear();selected.add('Google.Chrome');inQueue.add('Google.Chrome');selected.add(win)");
 assert.deepEqual([...run("sendSelection()")],['@windows']);
 run("canQueue=false;selected.clear();connected=false;receiving=false;blocked=false;usb=false;paintConnection()");
 assert.equal(ids.sendFiles.hidden,false);
 assert.equal(ids.pair.hidden,false);
 run("destinationPrefs={MouseSpeed:10,Wallpaper:'AAAA'};appendItems([{id:win,prefs:{MouseSpeed:15,Wallpaper:'BBBB',TaskbarEndTask:1}}],new Set(),0)");
 const prefsRow=ids.inbox.children.at(-1);
 const details=prefsRow.children[1];
 assert.equal(details.children[2].children[0].checked,true);
 assert.equal(details.children[3].children[0].checked,false);
 assert.equal(details.children[4].children[0].disabled,true);
 details.children[2].children[0].checked=false;
 details.children[2].children[0].onchange();
 assert.equal(prefsRow.children[0].checked,false);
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
