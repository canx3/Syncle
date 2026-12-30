'use strict';
const $=id=>document.getElementById(id), show=(id,v)=>$(id).hidden=!v, txt=(id,v)=>$(id).textContent=v;
const invoke=window.__TAURI__?.core.invoke;
const win='@windows', selected=new Set(), mockIds=['Microsoft.VisualStudioCode','Google.Chrome','Spotify.Spotify','Discord.Discord','Valve.Steam','VideoLAN.VLC','7zip.7zip','Anysphere.Cursor','Mozilla.Firefox','Microsoft.PowerToys','Notepad++.Notepad++',win];
let apps=[],filter=0,usb=false,receiving=false,busy=false,session=0,plan=null,demoPlan=null,waiting=false;
const titles={[win]:'Windows preferences','Microsoft.VisualStudioCode':'Visual Studio Code','VideoLAN.VLC':'VLC media player','Google.Chrome':'Google Chrome','7zip.7zip':'7-Zip','Opera.OperaGX':'Opera GX','Microsoft.VisualStudio.2022.Community':'Visual Studio Community 2022','Microsoft.WindowsTerminal.Preview':'Windows Terminal Preview','Microsoft.VisualStudioCode.Insiders':'Visual Studio Code Insiders','Microsoft.PowerToys':'PowerToys','Mozilla.Firefox':'Mozilla Firefox'};
const colors=['#267be6','#df6445','#179966','#5965df','#213654','#f58b32','#374467','#485274','#ed6036','#8156d7'];
const friendly=id=>titles[id]||id.split('.').at(-1).replace(/([a-z])([A-Z])/g,'$1 $2');
const element=(tag,cls,text)=>{let n=document.createElement(tag);n.className=cls;n.textContent=text;return n};
const delay=ms=>new Promise(r=>setTimeout(r,ms));
const note=v=>txt('note',String(v));
function lock(value){
 busy=value;
 for(const id of ['out','into','lan','usb','refresh','go','action','cancel','close','ok'])$(id).disabled=value;
 $('list').inert=value;
 for(const id of ['all','prefs','filter','query'])$(id).disabled=value;
 update();
}
async function task(fn){
 if(busy)return;
 lock(true);note('');
 try{await fn()}catch(e){note(e);$('modal').close()}finally{lock(false)}
}
function visible(){
 const q=$('query').value.toLowerCase().trim();
 return apps.filter(a=>(!filter||(filter===1?!!a.id:filter===2?selected.has(a.id):!a.id))&&(a.name+' '+a.id).toLowerCase().includes(q));
}
function update(){
 const ids=visible().map(a=>a.id).filter(Boolean),n=ids.filter(x=>selected.has(x)).length;
 $('all').checked=n>0&&n===ids.length;$('all').indeterminate=n>0&&n<ids.length;$('all').disabled=busy||!ids.length;
 $('go').disabled=busy||!selected.size;
 txt('count',selected.size+' selected');
 txt('summary',apps.filter(a=>a.id&&a.id!==win).length+' packages · '+apps.filter(a=>!a.id).length+' local only');
}
function render(){
 const list=$('list');list.replaceChildren();
 const rows=visible();
 txt('filter',['All','Transferable','Selected','Local only'][filter]+' ▾');
 if(!rows.length)list.append(element('p','empty','No matching apps.'));
 rows.forEach((a,index)=>{
 const row=element('label','row',''),box=document.createElement('input');
 box.type='checkbox';box.disabled=!a.id;box.checked=selected.has(a.id);
 box.onchange=()=>{if(box.checked)selected.add(a.id);else selected.delete(a.id);filter===2?render():update()};
 const tile=element('span','tile',a.name.slice(0,1).toUpperCase());tile.style.background=colors[a.color%colors.length];
 const info=element('div','info','');info.append(element('b','',a.name),element('small','',a.id===win?'Theme, transparency and File Explorer':a.id||'Local only · No WinGet match'));
 const prefs=a.id===win||a.support&&$('prefs').checked;
 row.append(box,tile,info,element('span',prefs?'badge ok':a.id?'badge':'muted',prefs?(a.id===win?'System':'With settings'):a.id?'App only':'Local only'));
 if(a.icon){
  const img=element('img','appIcon','');img.alt='';img.src='data:image/png;base64,'+a.icon;
  tile.replaceChildren(img);tile.style.background='transparent';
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
  $(t).onclick=()=>{theme(t);try{localStorage.setItem('syncle.theme',t)}catch{note('Cannot save theme.')}};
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
  if(component(id)||ids.has(id.toLowerCase()))continue;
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
  if(!a){a={id:'',name:key==='operagx'?'Opera GX':data.name};index.set(key,a);result.push(a)}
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
  txt('fields',[a.name,a.publisher,a.version&&'Version '+a.version,a.id!==win&&a.id,'Location: '+(a.dir||'Unavailable'),'Settings: '+(a.prefs||(a.id===win?'Windows registry':'Unavailable')),a.support?'Supports settings transfer':a.id?'App only':'Local only'].filter(Boolean).join('\n'));
  $('detail').showModal();
 };
 show('menu',true);
 m.style.left=Math.max(4,Math.min(e.clientX,window.innerWidth-m.offsetWidth-8))+'px';
 m.style.top=Math.max(4,Math.min(e.clientY,window.innerHeight-m.offsetHeight-8))+'px';
}
async function scan(){
 await task(async()=>{
 txt('list','');$('list').append(element('p','empty','Scanning Windows…'));
 const d=invoke?await invoke('scan'):{ids:mockIds,supported:[win,mockIds[0],mockIds[7]],names:['Drawing Studio','Photo Studio']};
 apps=inventory(d);
 for(const id of selected)if(!apps.some(a=>a.id===id))selected.delete(id);
 if(d.warning||!d.names)note(d.warning||'Windows inventory unavailable.');
 render();
 });
}
function modal(title,desc,button,callback,value=''){
 txt('question',title);txt('desc',desc);txt('ok',button);
 const input=$('secret');input.value=value;input.readOnly=!callback;show('close',!!callback);
 $('ok').onclick=()=>{if(callback&&!input.value.trim())return input.focus();$('modal').close();if(callback)callback(input.value.trim());input.value=''};
 $('modal').showModal();input.select();
}
$('close').onclick=()=>$('modal').close();
$('secret').onkeydown=e=>{if(e.key==='Enter')$('ok').click()};
function transfer(code){
 task(async()=>{
 note('Preparing transfer…');
 const ids=[...selected],settingsOn=$('prefs').checked;
 let key;
 if(invoke)key=await invoke('transfer',{ids,settingsOn,code});
 else{
 demoPlan={items:ids.map(id=>({id,prefs:id===win?{AppsUseLightTheme:1}:settingsOn&&apps.find(a=>a.id===id).support?{'editor.fontSize':15}:{}}))};
 key=usb?'DEMO-2026':'';
 }
 note(!invoke?'Demo ready. Switch to Receive to review it.':usb?'Encrypted file saved.':'Delivered. Approve installation on the receiving PC.');
 if(key)modal('File key','Save this key separately. You will need it to open the file.','Done',null,key);
 });
}
$('go').onclick=()=>usb?transfer(''):modal('Connect to PC','Choose Receive → Generate code on the other PC. Paste the entire address and code here.','Send',transfer,invoke?'':'192.168.1.12/DEMO');
$('query').oninput=render;$('filter').onclick=()=>{filter=(filter+1)%4;render()};
$('prefs').onchange=render;$('refresh').onclick=scan;
$('all').onchange=()=>{for(const a of visible())if(a.id)$('all').checked?selected.add(a.id):selected.delete(a.id);render()};
function reset(){
 session++;waiting=false;plan=null;
 txt('token','');txt('inbox','');show('cancel',false);show('action',true);
 txt('title',usb?'Open transfer file':'Transfer to this PC');
 txt('help',usb?'Use the .syncle or .ayna file and the separate key from the sending PC.':'Connect both PCs to the same private network and generate a code here.');
 txt('action',usb?'Open file':'Generate code');
 $('action').onclick=()=>usb?modal('File key','Enter the key from the sending PC.','Choose file',k=>task(()=>read(k,session)),invoke?'':'DEMO-2026'):listen();
}
function switchTo(r,u){
 task(async()=>{
 session++;
 if(invoke&&receiving)await invoke('discard');
 receiving=r;usb=u;
 txt('verb',u?'Save file':'Send');
 if(!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)
 $(r?'receive':'send').animate?.([{opacity:.45,transform:'translateY(6px)'},{opacity:1,transform:'none'}],{duration:260,easing:'ease-out'});
 for(const [id,on] of Object.entries({out:!r,into:r,lan:!u,usb:u}))$(id).classList.toggle('active',on);
 show('send',!r);show('receive',r);
 txt('heading',r?'Receive apps':'Select apps');
 txt('hint',r?'Review the list before installing on this PC.':u?'Save an encrypted transfer file to your USB drive.':'Choose what to install on the other PC.');
 reset();
 });
}
$('out').onclick=()=>switchTo(false,usb);$('into').onclick=()=>switchTo(true,usb);
$('lan').onclick=()=>switchTo(receiving,false);$('usb').onclick=()=>switchTo(receiving,true);
$('cancel').onclick=()=>switchTo(true,usb);
function listen(){
 task(async()=>{
 const code=invoke?await invoke('listen'):'192.168.1.12/DEMO';
 txt('token',code);txt('title','Waiting for connection');txt('help','Share this code only with the sending PC. It expires in three minutes.');
 show('cancel',true);show('action',false);waiting=true;
 const sid=++session;setTimeout(()=>read(null,sid),800);
 });
}
async function read(code,sid){
 if(session!==sid)return;
 try{
 const data=invoke?await invoke('receive',{code}):demoPlan||{items:[{id:mockIds[0],prefs:{'editor.fontSize':14}},{id:mockIds[1],prefs:{}}]};
 if(session!==sid)return;
 if(!data)return setTimeout(()=>read(null,sid),700);
 waiting=false;plan=data;txt('token','');txt('title','Review installation');
 txt('help','Check package IDs and settings. Close affected apps. Approving accepts WinGet source and package agreements. Existing preferences will be backed up before changes.');
 show('cancel',true);show('action',true);txt('action','Approve and install');$('action').onclick=approve;
 $('inbox').replaceChildren();
 for(const item of plan.items){
 const row=element('div','row',''),info=element('div','info','');
 info.append(element('b','',item.id===win?'Windows preferences':item.id));
 const detail=element('p','',Object.entries(item.prefs).map(([k,v])=>k+' = '+v).join(' · ')||'App only');
 detail.style.cssText='white-space:normal;overflow-wrap:anywhere;font-size:12px';info.append(detail);
 item.status=element('span','badge','Pending');row.append(info,item.status);$('inbox').append(row);
 }
 }catch(e){if(session===sid){if(invoke)await invoke('discard');reset();note(e)}}
}
function approve(){
 task(async()=>{
 show('action',false);show('cancel',false);let errors=0;
 txt('help','Keep this window open until the transfer finishes.');
 for(const [index,item] of plan.items.entries()){
 txt('title','Applying · '+(index+1)+' / '+plan.items.length);
 item.status.textContent='Working…';item.status.scrollIntoView({block:'nearest'});
 try{item.status.textContent=invoke?await invoke('approve',{id:item.id}):(await delay(400),'Demo complete');item.status.className='badge ok'}
 catch(e){errors++;item.status.textContent=String(e);item.status.style.maxWidth='48%'}
 }
 txt('title',errors?'Finished · '+errors+' errors':invoke?'Transfer complete':'Preview complete');
 txt('help',invoke?'Restart affected apps or sign back into Windows to apply some settings.':'This preview made no changes to your PC.');
 show('action',true);txt('action','New transfer');$('action').onclick=()=>switchTo(true,usb);
 });
}
if(invoke)txt('mode','Windows');
else{selected.add(mockIds[0]);selected.add(mockIds[2]);selected.add(mockIds[3])}
scan();
