'use strict';
const $=id=>document.getElementById(id), show=(id,v)=>$(id).hidden=!v, txt=(id,v)=>$(id).textContent=v;
const invoke=window.__TAURI__?.core.invoke;
const win='@windows', selected=new Set(), mockIds=['Microsoft.VisualStudioCode','Google.Chrome','Spotify.Spotify','Discord.Discord','Valve.Steam','VideoLAN.VLC','7zip.7zip','Anysphere.Cursor','Mozilla.Firefox','Microsoft.PowerToys','Notepad++.Notepad++',win];
let apps=[],filter=0,usb=false,receiving=false,busy=false,session=0,plan=null,demoPlan=null,waiting=false;
const titles={[win]:'Windows tercihleri','Microsoft.VisualStudioCode':'Visual Studio Code','VideoLAN.VLC':'VLC media player','Google.Chrome':'Google Chrome','7zip.7zip':'7-Zip','Microsoft.PowerToys':'PowerToys','Mozilla.Firefox':'Mozilla Firefox'};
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
 txt('count',selected.size+' seçim');
 txt('summary',apps.filter(a=>a.id&&a.id!==win).length+' paket · '+apps.filter(a=>!a.id).length+' ek kayıt');
}
function render(){
 const list=$('list');list.replaceChildren();
 const rows=visible();
 txt('filter',['Tümü','Aktarılabilir','Seçilenler','Ek kayıtlar'][filter]+' ▾');
 if(!rows.length)list.append(element('p','empty','Gösterilecek kayıt yok.'));
 rows.forEach((a,index)=>{
 const row=element('label','row',''),box=document.createElement('input');
 box.type='checkbox';box.disabled=!a.id;box.checked=selected.has(a.id);
 box.onchange=()=>{if(box.checked)selected.add(a.id);else selected.delete(a.id);filter===2?render():update()};
 const tile=element('span','tile',a.name.slice(0,1).toUpperCase());tile.style.background=colors[a.color%colors.length];
 const info=element('div','info','');info.append(element('b','',a.name),element('small','',a.id===win?'Tema, saydamlık ve Dosya Gezgini':a.id||'Windows envanteri · Paket bağlantısı yok'));
 const prefs=a.id===win||a.support&&$('prefs').checked;
 row.append(box,tile,info,element('span',prefs?'badge ok':a.id?'badge':'muted',prefs?(a.id===win?'Sistem':'Ayar destekli'):a.id?'Yalnızca uygulama':'Bilgi'));
 list.append(row);
 });update();
}
async function scan(){
 await task(async()=>{
 txt('list','');$('list').append(element('p','empty','Windows taranıyor…'));
 const d=invoke?await invoke('scan'):{ids:mockIds,supported:[win,mockIds[0],mockIds[7]],names:['Yerel çizim aracı','Windows Yardım']};
 const known=new Set(d.ids.flatMap(id=>[id,friendly(id)]).map(s=>s.toLowerCase()));
 apps=d.ids.map((id,color)=>({id,name:friendly(id),color,support:d.supported.includes(id)}));
 apps.push(...(d.names||[]).filter(n=>!known.has(n.toLowerCase())).map((name,color)=>({id:'',name,color})));
 for(const id of selected)if(!d.ids.includes(id))selected.delete(id);
 if(d.warning||!d.names)note(d.warning||'Ek Windows kayıtları okunamadı.');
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
 note('Aktarım hazırlanıyor…');
 const ids=[...selected],settingsOn=$('prefs').checked;
 let key;
 if(invoke)key=await invoke('transfer',{ids,settingsOn,code});
 else{
 demoPlan={items:ids.map(id=>({id,prefs:id===win?{AppsUseLightTheme:1}:settingsOn&&apps.find(a=>a.id===id).support?{'editor.fontSize':15}:{}}))};
 key=usb?'DEMO-2026':'';
 }
 note(!invoke?'Örnek paket hazır. Al sekmesinden onay akışını dene.':usb?'Şifreli dosya kaydedildi.':'Liste teslim edildi. Kurulumu hedef bilgisayarda onayla.');
 if(key)modal('Dosya anahtarı','Bu anahtarı ayrı bir yerde sakla. Dosyayı açmak için gerekecek.','Tamam',null,key);
 });
}
$('go').onclick=()=>usb?transfer(''):modal('Hedefe bağlan','Diğer bilgisayarda Al → Kod oluştur seçeneğini aç. IP adresiyle birlikte kodu buraya yapıştır.','Gönder',transfer,invoke?'':'192.168.1.12/DEMO');
$('query').oninput=render;$('filter').onclick=()=>{filter=(filter+1)%4;render()};
$('prefs').onchange=render;$('refresh').onclick=scan;
$('all').onchange=()=>{for(const a of visible())if(a.id)$('all').checked?selected.add(a.id):selected.delete(a.id);render()};
function reset(){
 session++;waiting=false;plan=null;
 txt('token','');txt('inbox','');show('cancel',false);show('action',true);
 txt('title',usb?'Aktarım dosyasını aç':'Bu bilgisayara aktar');
 txt('help',usb?'Kaynak bilgisayarda kaydedilen .ayna dosyasını ve ayrı dosya anahtarını kullan.':'İki bilgisayarı aynı özel ağa bağla. Ardından bu cihazda bir kod oluştur.');
 txt('action',usb?'Dosya aç':'Kod oluştur');
 $('action').onclick=()=>usb?modal('Dosya anahtarı','Gönderen cihazda gösterilen anahtarı gir.','Dosya seç',k=>task(()=>read(k,session)),invoke?'':'DEMO-2026'):listen();
}
function switchTo(r,u){
 task(async()=>{
 session++;
 if(invoke&&receiving)await invoke('discard');
 receiving=r;usb=u;
 for(const [id,on] of Object.entries({out:!r,into:r,lan:!u,usb:u}))$(id).classList.toggle('active',on);
 show('send',!r);show('receive',r);
 txt('heading',r?'Aktarımı al':'Uygulamaları seç');
 txt('hint',r?'Listeyi inceleyip kurulumu bu cihazda onayla.':u?'Yükle ile şifreli bir aktarım dosyası kaydet.':'Diğer bilgisayara kurmak istediklerini işaretle.');
 reset();
 });
}
$('out').onclick=()=>switchTo(false,usb);$('into').onclick=()=>switchTo(true,usb);
$('lan').onclick=()=>switchTo(receiving,false);$('usb').onclick=()=>switchTo(receiving,true);
$('cancel').onclick=()=>switchTo(true,usb);
function listen(){
 task(async()=>{
 const code=invoke?await invoke('listen'):'192.168.1.12/DEMO';
 txt('token',code);txt('title','Bağlantı bekleniyor');txt('help','Bu kodu yalnızca gönderen cihazla paylaş. Kod 3 dakika geçerli.');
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
 waiting=false;plan=data;txt('token','');txt('title','Kurulumu onayla');
 txt('help','Paket kimliklerini ve ayarları kontrol et. İlgili uygulamaları kapat. Onayla ve yükle ile WinGet kaynak ve paket sözleşmelerini kabul edersin. Mevcut tercihler yedeklenip güncellenir.');
 show('cancel',true);show('action',true);txt('action','Onayla ve yükle');$('action').onclick=approve;
 $('inbox').replaceChildren();
 for(const item of plan.items){
 const row=element('div','row',''),info=element('div','info','');
 info.append(element('b','',item.id===win?'Windows tercihleri':item.id));
 const detail=element('p','',Object.entries(item.prefs).map(([k,v])=>k+' = '+v).join(' · ')||'Yalnızca uygulama');
 detail.style.cssText='white-space:normal;overflow-wrap:anywhere;font-size:12px';info.append(detail);
 item.status=element('span','badge','Bekliyor');row.append(info,item.status);$('inbox').append(row);
 }
 }catch(e){if(session===sid){if(invoke)await invoke('discard');reset();note(e)}}
}
function approve(){
 task(async()=>{
 show('action',false);show('cancel',false);let errors=0;
 txt('help','İşlem bitene kadar pencereyi açık tut.');
 for(const [index,item] of plan.items.entries()){
 txt('title','Uygulanıyor · '+(index+1)+' / '+plan.items.length);
 item.status.textContent='İşleniyor…';item.status.scrollIntoView({block:'nearest'});
 try{item.status.textContent=invoke?await invoke('approve',{id:item.id}):(await delay(400),'Demo tamamlandı');item.status.className='badge ok'}
 catch(e){errors++;item.status.textContent=String(e);item.status.style.maxWidth='48%'}
 }
 txt('title',errors?'İşlem bitti · '+errors+' hata':invoke?'Aktarım tamamlandı':'Önizleme tamamlandı');
 txt('help',invoke?'Bazı ayarlar için uygulamayı veya Windows oturumunu yeniden aç.':'Bu demoda bilgisayarda değişiklik yapılmadı.');
 show('action',true);txt('action','Yeni aktarım');$('action').onclick=()=>switchTo(true,usb);
 });
}
if(invoke)txt('mode','Windows · Tek seferlik');
else{selected.add(mockIds[0]);selected.add(mockIds[2]);selected.add(mockIds[3])}
scan();
