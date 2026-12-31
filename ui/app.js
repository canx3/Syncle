'use strict';
const $=id=>document.getElementById(id), show=(id,v)=>$(id).hidden=!v, txt=(id,v)=>$(id).textContent=v;
const invoke=window.__TAURI__?.core.invoke;
const win='@windows', selected=new Set(), mockIds=['Microsoft.VisualStudioCode','Google.Chrome','Spotify.Spotify','Discord.Discord','Valve.Steam','VideoLAN.VLC','7zip.7zip','Anysphere.Cursor','Mozilla.Firefox','Microsoft.PowerToys','Notepad++.Notepad++',win];
let manual=false,remotePause=false,tracking=false,interrupted=false,blocked=false,appRunning=false,remoteQueue=false;
let canQueue=false;
const inQueue=new Set();
function sendSelection(){
 return [...selected].filter(id=>!canQueue||!inQueue.has(id));
}
let connected=false,paired=false,peerName='',peerId='',devices=[];
let apps=[],filter=0,usb=false,receiving=false,busy=false,session=0,plan=null,demoPlan=null,waiting=false;
const titles={[win]:'Windows preferences','Microsoft.VisualStudioCode':'Visual Studio Code','VideoLAN.VLC':'VLC media player','Google.Chrome':'Google Chrome','7zip.7zip':'7-Zip','Opera.OperaGX':'Opera GX','Microsoft.VisualStudio.2022.Community':'Visual Studio Community 2022','Microsoft.WindowsTerminal.Preview':'Windows Terminal Preview','Microsoft.VisualStudioCode.Insiders':'Visual Studio Code Insiders','Microsoft.PowerToys':'PowerToys','Mozilla.Firefox':'Mozilla Firefox'};
const colors=['#267be6','#df6445','#179966','#5965df','#213654','#f58b32','#374467','#485274','#ed6036','#8156d7'];
const friendly=id=>titles[id]||id.split('.').at(-1).replace(/([a-z])([A-Z])/g,'$1 $2');
const element=(tag,cls,text)=>{let n=document.createElement(tag);n.className=cls;n.textContent=text;return n};
const delay=ms=>new Promise(r=>setTimeout(r,ms));
const note=v=>txt('note',String(v));
function lock(value){
 busy=value;
 for(const id of ['resumeFiles','history','status','sendFiles','profiles','retry','pair','disconnect','reconnect','out','into','lan','usb','refresh','go','action','cancel','close','ok'])$(id).disabled=value;
 $('list').inert=value;
 for(const id of ['all','prefs','filter','query'])$(id).disabled=value;
 update();
}
async function task(fn){
 if(busy)return;
 lock(true);note('');
 try{await fn()}catch(e){motion('error');note(e);$('modal').close()}finally{lock(false)}
}
function visible(){
 const q=$('query').value.toLowerCase().trim();
 return apps.filter(a=>(filter===2?a.manual:!a.manual&&(!filter||selected.has(a.id)))&&(a.name+' '+a.id).toLowerCase().includes(q));
}
function update(){
 const ids=visible().map(a=>a.id).filter(Boolean),n=ids.filter(x=>selected.has(x)).length;
 $('all').checked=n>0&&n===ids.length;$('all').indeterminate=n>0&&n<ids.length;$('all').disabled=busy||!ids.length;
 $('go').disabled=busy||(blocked&&!canQueue)||!sendSelection().length;
 txt('verb',usb?'Save file':canQueue?'Add to queue':'Send');
 txt('count',canQueue?sendSelection().length+' to add':selected.size+' selected');
 txt('summary',apps.filter(a=>a.id&&a.id!==win).length+' packages');
}
function render(){
 const list=$('list');list.replaceChildren();
 const rows=visible();
 txt('filter',['All','Selected','Manual setup'][filter]+' ▾');
 if(filter===2)list.append(element('p','manualHint','Registered desktop apps without a matching package. Install these separately on the other PC.'));
 if(!rows.length)list.append(element('p','empty','No matching apps.'));
 rows.forEach((a,index)=>{
 const row=element('label','row',''),box=document.createElement('input');
 box.type='checkbox';box.disabled=!a.id;box.checked=selected.has(a.id);
 box.onchange=()=>{if(box.checked)selected.add(a.id);else selected.delete(a.id);filter===1?render():update()};
 const tile=element('span','tile',a.name.slice(0,1).toUpperCase());tile.style.background=colors[a.color%colors.length];
 const info=element('div','info','');info.append(element('b','',a.name),element('small','',a.id===win?'Choose individual settings before sending':a.manual?[a.publisher,a.version].filter(Boolean).join(' · '):a.id));
 const prefs=a.id===win||a.support&&$('prefs').checked;
 row.append(box,tile,info);
 if(a.manual)row.append(element('span','badge','Manual setup'));
 if(prefs)row.append(element('span','badge ok',a.id===win?'System':'With settings'));
 if(a.icon){
  const img=element('img','appIcon','');img.alt='';
  img.onload=()=>{if(img.naturalWidth&&img.naturalHeight){tile.replaceChildren(img);tile.style.background='transparent'}};
  img.src='data:image/png;base64,'+a.icon;
 }
 row.oncontextmenu=e=>menu(e,a);
 list.append(row);
 });update();
}

function theme(value){
 document.documentElement.dataset.theme=value;
 for(const t of ['light','dark']){
  $(t).classList.toggle('active',value===t);
  $(t).setAttribute('aria-pressed',String(value===t));
  $(t).onclick=()=>{document.documentElement.classList?.add('blend');theme(t);try{localStorage.setItem('syncle.theme',t)}catch{note('Cannot save theme.')}};
 }
}
let initial;
try{initial=localStorage.getItem('syncle.theme')}catch{}
theme(initial|| (window.matchMedia?.('(prefers-color-scheme: dark)').matches?'dark':'light'));

function normalized(name){
 return name.toLowerCase().replace(/^7-zip file manager$/,'7-zip').replace(/^crystaldiskmark \d+$/,'crystaldiskmark').replace(/^opera gx tarayıcı$/,'opera gx').replace(/^visual studio community \d+$/,'visual studio').replace(/^microsoft visual studio code$/,'visual studio code').replace(/\s*\((?:x64|x86|arm64|user|system|en-us|tr|64-bit|32-bit)[^)]*\)/g,'')
 .replace(/\s+v?\d+(?:\.\d+)+.*$/,'').replace(/[^\p{L}\p{N}+]/gu,'');
}
function component(name){
 return /amdchipset|amdinstallmanager|windowsappcertkit|windowsmediaplayerlegacy|visualstudioinstaller|^pawnio$|redistributable|vcredist|vclibs|webview2runtime|dotnet(?:desktop|aspnetcore|hosting|runtime)|windowsdesktopruntime|windowsappruntime|windowsappsdk|microsoft(?:netnative|uixaml|directx|visualcplusplus|windows(?:client|shell|search|startmenu|defender|security|store|update|appinstaller))|microsoftwindowsclient|microsoftedgewebview|microsoftvc\+\+|microsoftvisualc\+\+|microsoftdesktopappinstaller|microsoftnetframework|microsoftxbox|microsoftgamingservices|microsoftvisualstudioinstaller|(?:graphics|audio|display|chipset|printer|windows|usb|bluetooth)driver|driver(?:s|package|installer)?\d*$|runtime(?:library|libraries|pack)?\d*$|^updatefor|^securityupdate|^windowsdriver|^windowssoftwaredevelopmentkit/.test(normalized(name));
}
function inventory(d){
 const index=new Map(), result=[], ids=new Set();
 for(const id of d.ids){
  if(/^(namazso\.PawnIO|Microsoft\.WindowsSDK\.10\.0\.28000)$/i.test(id)||component(id)||ids.has(id.toLowerCase()))continue;
  ids.add(id.toLowerCase());
  const name=friendly(id),a={id,name,support:d.supported.includes(id),prefs:d.profiles?.[id]};
  result.push(a);
  for(const key of [name,id,id.split('.').slice(1).join(''),id==='Microsoft.VisualStudioCode'?'Microsoft Visual Studio Code':'',id==='7zip.7zip'?'7-Zip File Manager':'']){
   if(key)index.set(normalized(key),a);
  }
 }
 for(const record of d.names||[]){
  const data=typeof record==='string'?{name:record}:record;
  if(!data.name||component(data.name))continue;
  const key=normalized(data.name);
  if(!key)continue;
  let a=index.get(key);
  if(!a){
   if(!data.registered)continue;
   a={name:data.name,id:'',manual:true};
   index.set(key,a);
   result.push(a);
  }
  for(const k of ['icon','dir','prefs','publisher','version'])if(data[k]&&!a[k])a[k]=data[k];
 }
 return result.map((a,color)=>({...a,color}));
}
const hideMenu=()=>show('menu',false);
document.onclick=hideMenu;
document.onkeydown=e=>{if(e.key==='Escape')hideMenu()};
window.onblur=hideMenu;
$('list').onscroll=hideMenu;
$('done').onclick=()=>$('detail').close();
function menu(e,a){
 e.preventDefault();
 if(busy)return;
 const m=$('menu');
 for(const [key,path] of [['files',a.dir],['settings',a.prefs]]){
  $(key).disabled=!path;
  $(key).onclick=()=>task(()=>invoke('open_location',{dir:path}));
 }
 $('copy').disabled=!a.id||a.id===win;
 $('copy').onclick=async()=>{try{await navigator.clipboard.writeText(a.id);note('Package ID copied.')}catch{note('Clipboard unavailable.')}};
 $('details').onclick=()=>{
  txt('fields',[a.name,a.publisher,a.version&&'Version '+a.version,a.id!==win&&a.id,'Location: '+(a.dir||'Unavailable'),'Settings: '+(a.prefs||(a.id===win?'Windows registry':'Unavailable')),a.support?'Supports settings transfer':(a.manual?'Manual setup':'App only')].filter(Boolean).join('\n'));
  $('detail').showModal();
 };
 show('menu',true);
 m.style.left=Math.max(4,Math.min(e.clientX,window.innerWidth-m.offsetWidth-8))+'px';
 m.style.top=Math.max(4,Math.min(e.clientY,window.innerHeight-m.offsetHeight-8))+'px';
}
let scanWarning=false;
async function scan(){
 await task(async()=>{
 txt('list','');$('list').append(element('p','empty','Scanning Windows…'));
 const d=invoke?await invoke('scan'):{ids:mockIds,supported:[win,mockIds[0],mockIds[7]],names:['Drawing Studio','Photo Studio']};
 scanWarning=!!d.warning;
 apps=inventory(d);
 for(const id of selected)if(!apps.some(a=>a.id===id))selected.delete(id);
 if(d.warning)note('No apps to transfer. '+d.warning);
 else if(!d.names)note('Windows inventory unavailable.');
 render();
 });
}
function modal(title,desc,button,callback,value=''){
 txt('question',title);txt('desc',desc);txt('ok',button);
 const input=$('secret');input.inputMode=title==='Pair PC'?'numeric':'text';input.value=value;input.readOnly=!callback;show('close',!!callback);
 $('ok').onclick=()=>{if(callback&&!input.value.trim())return input.focus();$('modal').close();if(callback)callback(input.value.trim());input.value=''};
 $('modal').showModal();input.select();
}
$('close').onclick=()=>$('modal').close();
$('secret').onkeydown=e=>{if(e.key==='Enter')$('ok').click()};
const labels={
 ScrollDirection:'Precision touchpad · Scrolling direction',
 AppsUseLightTheme:'App theme',SystemUsesLightTheme:'Windows theme',EnableTransparency:'Transparency',
 TaskbarEndTask:'Taskbar · End task',TaskbarAl:'Taskbar alignment',AutoHide:'Auto-hide taskbar',
 HideIcons:'Hide desktop icons',Wallpaper:'Desktop picture',BackgroundFit:'Picture position',
 AccentColor:'Window accent',ColorPrevalence:'Accent on window borders',StartColorPrevalence:'Accent on Start and taskbar',
 Animations:'Client area animations',HideFileExt:'Hide file extensions',Hidden:'Hidden files',
 ShowStatusBar:'Explorer status bar',ShowFullPath:'Full path in title bar',LaunchTo:'Open Explorer to',
 AutoCheckSelect:'Item check boxes',MouseSpeed:'Pointer speed',WheelLines:'Lines per wheel notch',
 KeyboardSpeed:'Keyboard repeat speed',KeyboardDelay:'Keyboard repeat delay'
};
const choices={
 ScrollDirection:['Down motion scrolls up','Down motion scrolls down'],
 AppsUseLightTheme:['Dark','Light'],SystemUsesLightTheme:['Dark','Light'],TaskbarAl:['Left','Center'],
 Hidden:['','Show','Hide'],LaunchTo:['','This PC','Home'],
 BackgroundFit:{0:'Center',1:'Tile',2:'Stretch',6:'Fit',10:'Fill',22:'Span'}
};
function prefText(key,value){
 if(key==='Wallpaper')return Math.ceil(value.length*.75/1024)+' KiB JPEG';
 if(key==='AccentColor')return '#'+[0,8,16].map(n=>((value>>>n)&255).toString(16).padStart(2,'0')).join('');
 if(choices[key])return choices[key][value]??String(value);
 if(['MouseSpeed','WheelLines','KeyboardSpeed','KeyboardDelay'].includes(key))return String(value);
 return value?'On':'Off';
}
function picture(value){
 const img=element('img','previewPicture','');
 img.src='data:image/jpeg;base64,'+value;
 img.alt='Wallpaper preview';
 return img;
}
function preferenceRow(parent,key,value,local,checked){
 const row=element('label','preference','');
 const box=element('input','','');box.type='checkbox';
 const supported=!local||Object.hasOwn(local,key);
 box.disabled=!supported;box.checked=supported&&checked;
 const info=element('span','',labels[key]||key);
 if(key==='Wallpaper'&&local)info.append(element('small','','Current picture → Incoming picture'));
 if(key==='AccentColor'){
 const swatch=element('span','swatch','');
 swatch.style.background=prefText(key,value);
 info.append(swatch);
 }
 const before=local&&supported?prefText(key,local[key])+' → ':'';
 info.append(element('small','',before+prefText(key,value)+(supported?'':' · Unsupported')));
 if(key==='Wallpaper'){
 if(local&&supported)info.append(picture(local[key]));
 info.append(picture(value));
 }
 row.append(box,info);parent.append(row);
 return box;
}
function choosePreferences(code){
 return task(async()=>{
 const values=await invoke('windows_choices');
 panel('Send Windows preferences');
 const fields=[];
 $('options').append(element('p','','Choose what to share. A desktop picture is sent as a JPEG. Some changes take effect after signing in again.'));
 for(const [key,value] of Object.entries(values)){
 fields.push([key,preferenceRow($('options'),key,value,null,false)]);
 }
 if(!fields.length){$('options').append(element('p','','No supported Windows preferences found.'));return}
 const next=element('button','primary','Use selection');
 next.onclick=()=>{
 const windows=Object.fromEntries(fields.filter(([,box])=>box.checked).map(([key])=>[key,values[key]]));
 if(!Object.keys(windows).length){next.textContent='Select at least one preference';return}
 $('panel').close();
 transfer(code,windows);
 };
 $('options').append(next);
 });
}
function transfer(code,windows=null){
 if(invoke&&sendSelection().includes(win)&&!windows)return choosePreferences(code);
 if(windows&&!sendSelection().includes(win))return note('Selection changed. Review the selection again.');
 return task(async()=>{
 if(!usb && !connected)await join(code);
 const queued=canQueue&&!usb;
 if(!usb&&invoke&&blocked&&!queued)return note('Wait for the receiver to finish the current transfer.');
 motion('send');note('Preparing transfer…');
 const ids=sendSelection(),settingsOn=$('prefs').checked;
 let key;
 if(invoke)key=await invoke('transfer',{ids,settingsOn,usb,queued,windows});
 else{
 demoPlan={items:ids.map(id=>({id,prefs:id===win?{AppsUseLightTheme:1}:settingsOn&&apps.find(a=>a.id===id).support?{'editor.fontSize':15}:{}}))};
 key=usb?'DEMO-2026':'';
 }
 if(!usb&&invoke){
 if(!queued)inQueue.clear();
 for(const id of ids)inQueue.add(id);
 }
 if(queued){note('Added to queue. Waiting for receiver review.');return}
 note(!invoke?'Demo ready. Switch to Receive to review it.':usb?'Encrypted file saved.':'Delivered. Approve installation on the receiving PC.');
 motion('');
 if(invoke&&!usb){confirmedApps.clear();blocked=true;update();paintConnection()}
 if(key)modal('File key','Save this key separately. You will need it to open the file.','Done',null,key);
 });
}
function paintConnection(){
 show('connection',!usb);
 show('sendFiles',!receiving&&!blocked);
 show('resumeFiles',connected&&!receiving&&interrupted&&!blocked);
 $('status').classList.toggle('connecting',waiting&&!connected);
 const name=devices.find(([id])=>id===peerId)?.[1];
 const device=name&&devices.filter(([,n])=>n===name).length>1?name+' · '+peerId.slice(-5):name;
 txt('status',connected?'Connected · '+(peerName||'PC'):waiting?'Waiting for connection':'Disconnected'+(device?' · '+device:'')+' ▾');
 $('status').classList.toggle('live',connected);
 show('disconnect',connected);
 show('pair',!connected&&!receiving);
 show('reconnect',paired&&!connected&&!waiting&&!plan);
 if(waiting&&connected){
  show('cancel',false);
  txt('token','');txt('title','Ready to receive');txt('help','Send a selection from the paired PC.');
 }
}
const confirmedApps=new Set();
function clearCompletedApps(rows){
 let changed=false;
 for(const [id,stage] of rows){
  if(stage!=='Done'||id===win||confirmedApps.has(id))continue;
  confirmedApps.add(id);
  if(selected.delete(id))changed=true;
 }
 if(changed)render();
}
async function refreshConnection(){
 const sid=session;
 const state=await invoke('connection');
 if(sid!==session||(busy&&(receiving||!blocked)))return;
 const newlyConnected=!connected&&state[0];
 [connected,peerName]=state;
 if(state[2])peerId=state[2];
 if(!receiving){
 canQueue=connected&&!!state[3]&&!state[3].finished;
 blocked=connected&&!state[4];interrupted=!!state[5];
 if(state[3]){
  if(!remoteQueue)note('Select additional apps or Windows preferences to queue another transfer.');
  if(state[3].finished&&!busy)note('Choose New transfer on the receiving PC to send again.');
 for(const [id] of state[3].rows)inQueue.add(id);
  remoteQueue=true;
  clearCompletedApps(state[3].rows);
  draw(state[3]);
  if(state[3].finished)manual=false;
 }
 else if(remoteQueue&&!tracking){
 if(connected){remoteQueue=false;inQueue.clear();confirmedApps.clear();hideQueue();note('Ready for another transfer.')}
 else {motion('');txt('progressText','Disconnected · Reconnect to continue');show('pause',false)}
 }
 update();
 }
 if(newlyConnected)await loadPeers();
 paintConnection();
}
async function join(code){
 $('status').classList.toggle('connecting',true);note('Connecting…');
 if(invoke){
 await invoke('connect',{code,peer:peerId});
 const state=await invoke('connection');
 if(!state[0])throw Error('Connection closed. Start Receive again on the other PC.');
 [connected,peerName,peerId]=state;blocked=!state[4];interrupted=state[5];
 await loadPeers();
 }
 connected=paired=true;paintConnection();note('');
}
function promptPair(send,files=false){
 modal('Pair PC','Choose Receive → Generate code on the other PC. Enter its six digits. Each PC is saved separately.',send?'Pair and send':'Pair',code=>{
  if(!/^[0-9]{6}$/.test(code))return note('Enter six digits.');
  if(files)sendFiles(false,code);else if(send)transfer(code);else task(()=>join(code));
 },invoke?'':'482731');
}
$('pair').onclick=()=>promptPair(false);
$('disconnect').onclick=()=>switchTo(receiving,usb);
$('reconnect').onclick=()=>receiving?listen(true):task(()=>join(''));
$('go').onclick=()=>usb||connected||paired?transfer(''):promptPair(true);
if(invoke){
 let checking=false;
 setInterval(async()=>{
  if(checking||(busy&&(receiving||!blocked))||usb)return;
  checking=true;
  try{await refreshConnection()}catch(e){note(e)}finally{checking=false}
 },200);
}
$('query').oninput=render;$('filter').onclick=()=>{filter=(filter+1)%3;render()};
$('prefs').onchange=render;$('refresh').onclick=scan;
$('all').onchange=()=>{for(const a of visible())if(a.id)$('all').checked?selected.add(a.id):selected.delete(a.id);render()};
function reset(){
 session++;waiting=false;plan=null;
 show('retry',false);txt('token','');$('inbox').replaceChildren();show('cancel',false);show('action',true);
 txt('title',usb?'Open transfer file':'Transfer to this PC');
 txt('help',usb?'Use the .syncle or .ayna file and the separate key from the sending PC.':'Connect both PCs to the same private network and generate a code here.');
 txt('action',usb?'Open file':'Generate code');
 $('action').onclick=()=>usb?modal('File key','Enter the key from the sending PC.','Choose file',k=>task(()=>read(k,session)),invoke?'':'DEMO-2026'):listen();
}
function switchTo(r,u,keep=false){
 task(async()=>{
 session++;
 if(invoke)await invoke('discard',{keep});
 canQueue=false;inQueue.clear();
 if(!keep){connected=false;peerName='';interrupted=blocked=false}remoteQueue=false;hideQueue();
 for(const id of [r!==receiving?'direction':null,u!==usb?'routes':null]){
 if(!id||window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)continue;
 $(id).animate?.([{scale:'1 1'},{scale:'1.12 1',offset:.42},{scale:'1 1'}],{pseudoElement:'::before',duration:300});
 }
 receiving=r;usb=u;
 txt('verb',u?'Save file':'Send');
 if(!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)
 $(r?'receive':'send').animate?.([{opacity:.45,transform:'translateY(6px)'},{opacity:1,transform:'none'}],{duration:260,easing:'ease-out'});
 for(const [id,on] of Object.entries({out:!r,into:r,lan:!u,usb:u}))$(id).classList.toggle('active',on);
 show('send',!r);show('receive',r);
 txt('heading',r?'Receive apps':'Select apps');
 txt('hint',r?'Review the list before installing on this PC.':u?'Save an encrypted transfer file to your USB drive.':'Choose what to install on the other PC.');
 reset();paintConnection();
 if(keep)waitForPlan();
 });
}
$('out').onclick=()=>switchTo(false,usb);$('into').onclick=()=>switchTo(true,usb);
$('lan').onclick=()=>switchTo(receiving,false);$('usb').onclick=()=>switchTo(receiving,true);
$('cancel').onclick=()=>switchTo(true,usb,!!plan&&connected&&!usb);
function waitForPlan(){
 waiting=true;paintConnection();
 show('cancel',!connected);show('action',false);
 const sid=++session;setTimeout(()=>read(null,sid),350);
}
function listen(reconnect=false){
 task(async()=>{
 const code=invoke?await invoke('listen',{reconnect,peer:peerId}):'482731';
 txt('token',code);txt('title','Waiting for connection');txt('help',reconnect?'Choose Reconnect on the sending PC within three minutes.':'Share this code only with the sending PC. It expires in three minutes.');
 waitForPlan();
 });
}
async function read(code,sid){
 if(session!==sid)return;
 try{
 const data=invoke?await invoke('receive',{code}):demoPlan||{items:[{id:mockIds[0],prefs:{'editor.fontSize':14}},{id:mockIds[1],prefs:{}}]};
 if(session!==sid)return;
 if(!data)return setTimeout(()=>read(null,sid),350);
 waiting=false;plan=data;plan.batches=[];
 if(!usb){connected=paired=true;if(invoke){const state=await invoke('connection');if(state)[,peerName,peerId]=state;await loadPeers()}}
 const installedIds=invoke?await invoke('installed_ids'):apps.map(a=>a.id);
 const known=new Set(installedIds.map(id=>id.toLowerCase()));
 if(session!==sid)return;paintConnection();txt('token','');txt('title','Review installation');
 txt('help','Check package IDs and settings. Close affected apps. Approving accepts WinGet source and package agreements. Existing preferences will be backed up before changes.');
 show('cancel',true);show('action',true);txt('action','Approve and install');$('action').onclick=approve;
 $('inbox').replaceChildren();
 destinationPrefs=plan.items.some(i=>i.id===win)&&invoke?await invoke('windows_choices')||{}:{};
 if(session!==sid)return;
 appendItems(plan.items,known,0);
 }catch(e){if(session===sid){if(invoke&&usb)await invoke('discard',{keep:false});connected=false;reset();paintConnection();motion('error');note(e)}}
}
let destinationPrefs={};
function freezePreferences(item){
 if(item.fields)for(const box of item.fields.values())box.disabled=true;
}
function appendItems(items,known,batch){
 for(const item of items){
 item.batch=batch;
 item.complete=false;item.stage='Queued';
 const row=element('div','row',''),info=element('div','info','');
 info.append(element('b','',item.id===win?'Windows preferences':item.id));
 if(item.id===win){
 item.fields=new Map();
 info.append(element('p','','This PC → Incoming · Select preferences to apply'));
 for(const [key,value] of Object.entries(item.prefs)){
 const box=preferenceRow(info,key,value,destinationPrefs,key!=='Wallpaper');
 item.fields.set(key,box);
 }
 }else{
 const detail=element('p','',Object.entries(item.prefs).map(([k,v])=>k+' = '+v).join(' · ')||'App only');
 detail.style.cssText='white-space:normal;overflow-wrap:anywhere;font-size:12px';info.append(detail);
 }
 const installed=item.id===win||known.has(item.id.toLowerCase());
 item.installed=installed&&Object.keys(item.prefs).length>0;
 const state=installed?(Object.keys(item.prefs).length?'Settings only':'Already installed'):scanWarning?'Check on install':'Will install';
 item.status=element('span','badge',state);
 const include=element('input','','');include.type='checkbox';include.checked=true;
 include.setAttribute('aria-label','Include '+item.id);
 item.include=include;
 if(item.fields){
 const refresh=()=>{
 include.disabled=![...item.fields.values()].some(b=>!b.disabled);
 include.checked=[...item.fields.values()].some(b=>b.checked);
 if(include.disabled)item.status.textContent='Unsupported';
 };
 for(const box of item.fields.values())box.onchange=refresh;
 include.onchange=()=>{for(const box of item.fields.values())if(!box.disabled)box.checked=include.checked};
 refresh();
 }
 row.append(include,info,item.status);$('inbox').append(row);
 }
}
function reviewBatch(extra,pending,known){
 const batch=plan.batches.length+1;
 const title='Transfer '+(batch+1)+' · '+extra.items.length+' items';
 const bar=element('div','option','');
 const label=element('span','',title+' · Awaiting approval');
 const accept=element('button','primary','Approve');
 const decline=element('button','','Decline');
 bar.append(label,accept,decline);
 $('inbox').append(bar);
 appendItems(extra.items,known,batch);
 plan.items.push(...extra.items);
 plan.batches.push(label.textContent);
 for(const item of extra.items)item.stage='Awaiting approval';
 function decide(approved){
 if(approved&&!extra.items.some(i=>i.include.checked))return note('Select at least one item.');
 accept.hidden=decline.hidden=true;
 label.textContent=title+(approved?' · Approved':' · Declined');
 plan.batches[batch-1]=label.textContent;
 for(const item of extra.items){
 freezePreferences(item);
 item.include.disabled=true;
 if(!approved)item.include.checked=false;
 item.stage=item.include.checked?'Queued':'Skipped';
 item.status.textContent=item.stage;
 if(item.include.checked)pending.push(item);
 }
 }
 accept.onclick=()=>decide(true);
 decline.onclick=()=>decide(false);
 bar.scrollIntoView({block:'nearest'});
 txt('help','Review the new selection. Approval accepts WinGet source and package agreements.');
}
function approve(){
 return task(async()=>{
 const pending=plan.items.filter(i=>i.include.checked&&!i.complete);
 if(!pending.length)return note('Select at least one item.');
 for(const i of plan.items){
 freezePreferences(i);
 i.include.disabled=true;
 if(!i.include.checked)i.status.textContent=i.stage='Skipped';
 else if(!i.complete)i.stage='Queued';
 }
 show('retry',false);show('action',false);show('cancel',false);
 txt('help','Pause takes effect after the current installation or settings step.');
 const start=Date.now(),peer=peerId;
 let losses=0,lost=false,stop=false,errors=0,pausedTime=0,last= start,heartbeat;
 appRunning=true;manual=remotePause=false;
 const snapshot=finished=>({
 rows:plan.items.map(i=>[i.id,i.stage]),batches:plan.batches,paused:manual,finished,elapsed:Math.max(0,Date.now()-start-pausedTime)
 });
 async function sync(finished=false){
 const now=Date.now();
 if(lost||manual||remotePause)pausedTime+=now-last;
 last=now;
 if(invoke&&!usb&&!lost){
 try{
 const reply=await invoke('checkpoint',{snapshot:snapshot(finished)});
 remotePause=Array.isArray(reply)?reply[0]:!!reply;
 if(reply?.[1]){
 finished=false;
 const known=await invoke('installed_ids');
 if(reply[1].items.some(i=>i.id===win))destinationPrefs=await invoke('windows_choices')||{};
 reviewBatch(reply[1],pending,new Set(known.map(id=>id.toLowerCase())));
 }
 }
 catch{losses++;lost=true;connected=false;paintConnection()}
 }
 draw({...snapshot(finished&&!lost),paused:manual||remotePause||lost});
 if(lost){
 show('pause',false);show('recover',true);show('abandon',true);
 txt('progressText','Paused · Reconnect here first, then on the sending PC.');
 }
 }
 $('abandon').onclick=()=>{stop=true};
 $('recover').onclick=async()=>{
 $('recover').disabled=true;
 try{
 await invoke('listen',{reconnect:true,peer});
 txt('recover','Waiting…');
 while(!stop&&!await invoke('resume_review'))await delay(300);
 if(!stop){lost=false;connected=true;paintConnection();show('recover',false);show('abandon',false)}
 }catch(e){note(e)}finally{$('recover').disabled=false;txt('recover','Reconnect')}
 };
 async function boundary(finished=false){
 if(heartbeat)await heartbeat;
 do{
 if(stop)return false;
 await sync(finished);
 if(!lost&&(finished||!manual&&!remotePause))return true;
 await delay(250);
 }while(!stop);
 return false;
 }
 try{
 let cursor=0;
 while(!stop){
 if(cursor===pending.length){
 const waitingReview=plan.items.some(i=>i.stage==='Awaiting approval');
 if(waitingReview)txt('title','Review queued transfers');
 await boundary(!waitingReview);
 if(stop)break;
 if(waitingReview||plan.items.some(i=>i.stage==='Awaiting approval')){await delay(250);continue}
 if(cursor===pending.length)break;
 }
 const index=cursor++;
 const item=pending[index];
 txt('title','Applying · '+(index+1)+' / '+pending.length);
 item.status.scrollIntoView({block:'nearest'});
 while(!item.complete&&!stop){
 const settings=item.installed;
 item.stage=settings?'Applying settings':'Installing';
 if(!await boundary())break;
 item.status.textContent=item.stage;
 const timer=invoke&&!usb&&window.setInterval?.(()=>{
 if(!heartbeat&&!lost&&!stop)heartbeat=sync().finally(()=>{heartbeat=null});
 },900);
 const before=losses;
 let result,failure;
 try{result=invoke?await invoke('approve',{id:item.id,batch:item.batch,settings,recheck:!!item.recheck,keys:item.fields?[...item.fields].filter(([,box])=>box.checked).map(([key])=>key):null}):(await delay(400),'Demo complete')}
 catch(e){failure=String(e)}
 finally{if(timer)window.clearInterval(timer);if(heartbeat)await heartbeat}
 if(failure){
 await sync();
 if(lost||before!==losses){item.recheck=!settings;continue}
 errors++;item.stage='Failed';item.status.textContent=failure;item.status.style.maxWidth='48%';break;
 }
 if(!settings&&Object.keys(item.prefs).length){item.installed=true;continue}
 item.complete=true;item.stage='Done';item.status.textContent=result;item.status.className='badge ok';
 }
 if(stop)break;
 }
 }finally{appRunning=false;show('recover',false);show('abandon',false)}
 if(stop){if(invoke)await invoke('discard',{keep:false});connected=false;hideQueue();reset();paintConnection();return}
 manual=remotePause=false;
 if(errors)motion('error');
 show('retry',errors>0);$('retry').onclick=approve;
 txt('title',errors?'Finished · '+errors+' errors':invoke?'Transfer complete':'Preview complete');
 txt('help',invoke?'Restart affected apps or sign back into Windows to apply some settings.':'This preview made no changes to your PC.');
 show('action',true);txt('action','New transfer');$('action').onclick=()=>switchTo(true,usb,connected&&!usb);
 });
}
if(invoke)txt('mode','Windows');
else{selected.add(mockIds[0]);selected.add(mockIds[2]);selected.add(mockIds[3])}
scan();
function panel(title){
 txt('panelTitle',title);
 $('options').replaceChildren();
 if(!$('panel').open)$('panel').showModal();
}
$('dismiss').onclick=()=>$('panel').close();
function option(title,label,fn){
 const row=element('div','option','');
 const action=element('button','',label);
 action.onclick=()=>{$('panel').close();task(fn)};
 row.append(element('span','',title),action);
 $('options').append(row);
 return row;
}
function profiles(){
 try{return JSON.parse(localStorage.getItem('syncle.profiles')||'[]')}catch{return []}
}
$('profiles').onclick=()=>{
 panel('Selection profiles');
 const save=element('button','primary','Save current selection');
 save.disabled=!selected.size;
 save.onclick=()=>{
 $('panel').close();
 modal('Profile name','Use an existing name to update that profile.','Save',name=>task(()=>{
 const list=profiles().filter(p=>p.name!==name);
 list.push({name,ids:[...selected],settings:$('prefs').checked});
 localStorage.setItem('syncle.profiles',JSON.stringify(list));
 note('Selection saved.');
 }));
 };
 $('options').append(save);
 for(const p of profiles()){
 const row=option(p.name+' · '+p.ids.length,'Load',()=>{
 selected.clear();
 for(const id of p.ids)if(apps.some(a=>a.id===id))selected.add(id);
 $('prefs').checked=p.settings;$('query').value='';filter=1;render();
 note((p.ids.length-selected.size)+' unavailable selections skipped.');
 });
 const remove=element('button','','Delete');
 remove.onclick=()=>{localStorage.setItem('syncle.profiles',JSON.stringify(profiles().filter(x=>x.name!==p.name)));row.remove()};
 row.append(remove);
 }
};
async function loadPeers(){
 devices=await invoke('peers');
 paired=devices.length>0;
 if(!peerId)try{peerId=localStorage.getItem('syncle.peer')||''}catch{}
 const current=devices.find(([id])=>id===peerId)||devices.find(([,name])=>name===peerName);
 if(current){
 peerId=current[0];
 if(connected)try{localStorage.setItem('syncle.peer',peerId)}catch{}
 }
 else if(!devices.some(([id])=>id===peerId))peerId=devices[0]?.[0]||'';
}
$('status').onclick=()=>{
 panel('Paired PCs');
 if(connected||waiting){
 option(peerName||'Waiting for connection','Disconnect',async()=>{
 await invoke?.('discard',{keep:false});connected=false;reset();paintConnection();
 });
 return;
 }
 if(!devices.length)$('options').append(element('p','','Pair a PC to see it here.'));
 for(const [id,name] of devices){
 const row=option(name+' · '+id.slice(-5),id===peerId?'Selected':'Select',()=>{peerId=id;try{localStorage.setItem('syncle.peer',id)}catch{}paintConnection()});
 const forget=element('button','','Forget');
 forget.onclick=()=>{
 if(!window.confirm('Forget '+name+'?'))return;
 $('panel').close();
 task(async()=>{await invoke('forget',{id});await loadPeers();paintConnection()});
 };
 row.append(forget);
 }
};
$('history').onclick=()=>task(async()=>{
 const entries=invoke?await invoke('backups'):[];
 panel('Restore settings');
 $('options').append(element('p','',entries.length?'Close the affected app before restoring settings.':'No backups found.'));
 for(const b of entries){
 option((b.id===win?'Windows':friendly(b.id))+' · '+new Date(b.date).toLocaleString(),'Review',()=>{
 panel('Restore · '+b.id);
 const keys=new Set();
 for(const [key,value] of Object.entries(b.values)){
 const label=element('label','option','');
 const box=element('input','','');box.type='checkbox';
 box.onchange=()=>box.checked?keys.add(key):keys.delete(key);
 label.append(box,element('span','',b.id===win?(labels[key]||key)+' · '+prefText(key,value):key+' = '+value));
 if(key==='Wallpaper'&&b.id===win)label.append(picture(value));
 $('options').append(label);
 }
 if(!Object.keys(b.values).length)$('options').append(element('p','','No supported settings in this backup.'));
 else option('Current settings will be backed up.','Restore selected',async()=>{
 await invoke('restore',{name:b.name,keys:[...keys]});note('Settings restored.');
 });
 });
 }
});
let motionState='',lastRows='',fileStart=0,fileLast=0,fileIdle=0;
function motion(state){
 if(state===motionState)return;
 const moving=$(motionState==='receive'?'upper':'lower');
 if((motionState==='send'||motionState==='receive')&&window.getComputedStyle&&!window.matchMedia('(prefers-reduced-motion: reduce)').matches){
 const x=window.getComputedStyle(moving).transform;
 moving.animate([{transform:x},{transform:'none'}],{duration:180,easing:'ease-out'});
 }
 motionState=state;
 $('mark').className=state;
}
function hideQueue(){
 manual=remotePause=false;
 show('meter',false);motion('');
}
function draw(q){
 const files=!!q.names;
 const rows=q.rows||q.names.map((name,i)=>[name,i<q.index?'Done':i===q.index?'Transferring':'Queued']);
 const done=rows.filter(([,s])=>s==='Done').length;
 const count=rows.filter(([,s])=>s!=='Skipped').length;
 const active=rows.find(([,s])=>['Transferring','Installing','Applying settings'].includes(s));
 const total=files?q.total:count,value=files?q.done:done;
 const pct=total?Math.min(100,value/total*100):100;
 const rate=files?(q.rate??q.bytes/(q.elapsed/1000)):done/(q.elapsed/1000);
 const speed=files?(rate*8/1000000).toFixed(1)+' Mbps':(rate*60).toFixed(1)+' items/min';
 const seconds=Math.ceil((total-value)/rate);
 const eta=Number.isFinite(rate)&&rate>0?speed+' · '+Math.floor(seconds/60)+'m '+seconds%60+'s left':'Estimating…';
 const paused=!q.finished&&(q.paused||manual);
 show('meter',true);show('pause',!q.finished&&!q.preparing);show('cancelFiles',files);
 $('pause').disabled=paused&&!manual;
 txt('pause',manual?'Resume':paused?'Paused on other PC':'Pause');
 $('progress').value=pct;
 txt('progressText',q.preparing?'Checking files…':(paused&&!q.finished?'Paused · ':'')+(active?active[1]+' · '+active[0]:q.finished?'Queue finished':'Preparing…'));
 const [unit,suffix]=total>=1e9?[1e9,'GB']:total>=1e6?[1e6,'MB']:total>=1000?[1000,'KB']:[1,'B'];
 const size=files?' · '+(value/unit).toFixed(2)+' / '+(total/unit).toFixed(2)+' '+suffix:'';
 txt('stats',done+' / '+count+' complete · '+Math.floor(pct)+'%'+size+(q.finished?'':paused?' · Paused':' · '+eta));
 if(q.batches?.length&&q.batches.length!==$('queue').batchCount)$('queue').open=true;
 $('queue').batchCount=q.batches?.length||0;
 const key=JSON.stringify([rows,q.batches]);
 if(key!==lastRows){
 lastRows=key;$('entries').replaceChildren();
 for(const batch of q.batches||[])$('entries').append(element('b','',batch));
 for(const [name,state] of rows)$('entries').append(element('div','',state+' · '+name));
 }
 motion(q.finished&&rows.some(([,s])=>s==='Failed')?'error':q.finished||paused?'':receiving?'receive':'send');
}
$('pause').onclick=async()=>{
 manual=!manual;txt('pause',manual?'Resume':'Pause');
 if(invoke&&(tracking||!appRunning))try{await invoke('queue_pause',{files:tracking,value:manual})}catch(e){note(e)}
};
function sendFiles(resume,code=''){
 return task(async()=>{
 if(!invoke)return note('Use the Windows app to send files.');
 if(!connected)await join(code);
 if(blocked)return note('Wait until the receiver is ready.');
 note(resume?'Checking files before resuming…':'Choose files and wait for the receiver to accept.');
 try{await invoke('send_files',{resume});interrupted=false;note('Files delivered.')}
 catch(e){if(String(e)==='Transfer cancelled')note('Transfer cancelled.');else throw e}
 finally{paintConnection()}
 });
}
$('sendFiles').onclick=()=>connected||paired?sendFiles(false):promptPair(false,true);
 $('cancelFiles').onclick=async()=>{
 $('cancelFiles').disabled=true;
 note('Cancelling transfer…');
 await invoke('cancel_files');
 };
$('resumeFiles').onclick=()=>sendFiles(true);
function setAccent(rgb){
 if(!rgb)return;
 const linear=rgb.map(c=>c<=10?c/3294.6:((c/255+.055)/1.055)**2.4);
 const light=linear[0]*.2126+linear[1]*.7152+linear[2]*.0722;
 const style=document.documentElement.style;
 style.setProperty('--accent','rgb('+rgb.join(',')+')');
 style.setProperty('--ink',light>.179?'#000':'#fff');
}
if(invoke){
 loadPeers().then(paintConnection).catch(note);
 const syncAccent=()=>invoke('accent').then(setAccent).catch(()=>{});
 syncAccent();setInterval(syncAccent,2000);
 let polling=false;
 const samples=[];
 setInterval(async()=>{
 if(polling||usb||(!tracking&&!busy&&!waiting))return;
 polling=true;
 try{
 const progress=await invoke('file_progress');
 if(progress){
 const now=performance.now();
 if(!tracking){
 tracking=true;manual=false;fileStart=fileLast=now;fileIdle=0;
 $('cancelFiles').disabled=false;
 samples.length=0;
 if(receiving)lock(true);
 note('');
 }
 if(progress.paused)fileIdle+=now-fileLast;
 fileLast=now;
 const elapsed=now-fileStart-fileIdle;
 if(!progress.paused&&!progress.preparing&&progress.bytes>0)samples.push({elapsed,bytes:progress.bytes});
 while(samples.length>1&&samples[0].elapsed<elapsed-5000)samples.shift();
 const first=samples[0];
 const rate=first&&elapsed-first.elapsed>=500?(progress.bytes-first.bytes)*1000/(elapsed-first.elapsed):0;
 draw({...progress,elapsed,rate});
 }else if(tracking){tracking=false;hideQueue();if(receiving){lock(false);if($('cancelFiles').disabled)note('Transfer cancelled.')}}
 }finally{polling=false}
 },200);
}
