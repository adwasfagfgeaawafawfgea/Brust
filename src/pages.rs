pub const BASE_CSS: &str = r###"
*{box-sizing:border-box;margin:0;padding:0}
html,body{min-height:100%}
body{background:var(--pagebg,var(--bg));background-attachment:fixed;color:var(--fg);font:14px var(--uif,"Segoe UI Variable Text","Segoe UI",sans-serif)}
.card,#drawer,button,.btn,select,input[type=text],input[type=search],input[type=url],textarea,.pill,.wd,.wg{-webkit-backdrop-filter:var(--bf,none);backdrop-filter:var(--bf,none)}
.card{box-shadow:var(--gsh,none)}
.ic{font-family:"Segoe Fluent Icons","Segoe MDL2 Assets";font-style:normal;line-height:1;display:inline-block}
a{color:var(--acc);text-decoration:none}
button,.btn{font:inherit;color:var(--fg);background:var(--tab);border:1px solid var(--line);height:34px;padding:0 14px;border-radius:9px;cursor:default;display:inline-flex;align-items:center;gap:8px}
button:hover,.btn:hover{background:var(--hov);border-color:color-mix(in srgb,var(--fg) 25%,var(--line))}
button.pri{background:var(--acc);border-color:var(--acc);color:var(--accfg,#fff)}
button.pri:hover{filter:brightness(1.08);background:var(--acc)}
button.danger{color:#ff6b6b}
input[type=text],input[type=password],input[type=url],input[type=search],input[type=date],input[type=datetime-local],select,textarea{font:inherit;color:var(--fg);background:var(--field);border:1px solid var(--line);border-radius:9px;height:36px;padding:0 12px;outline:none}
textarea{height:auto;padding:10px 12px;resize:vertical}
input:focus,select:focus,textarea:focus{border-color:color-mix(in srgb,var(--acc) 70%,transparent)}
.sw{position:relative;width:40px;height:22px;flex:none;border-radius:11px;background:var(--line);transition:background .15s;cursor:default}
.sw::after{content:"";position:absolute;top:3px;left:3px;width:16px;height:16px;border-radius:50%;background:#fff;transition:transform .15s}
.sw.on{background:var(--acc)}.sw.on::after{background:var(--accfg,#fff)}
.sw.on::after{transform:translateX(18px)}
::-webkit-scrollbar{width:10px;height:10px}
::-webkit-scrollbar-thumb{background:color-mix(in srgb,var(--fg) 18%,transparent);border-radius:5px;border:2px solid transparent;background-clip:padding-box}
::-webkit-scrollbar-track{background:transparent}
"###;

pub const POPUP: &str = r###"<!doctype html><html><head><meta charset="utf-8"><style>
:root{--bg:#0f0f13;--tab:#1d1d24;--hov:#17171d;--line:#2a2a33;--fg:#ececf1;--dim:#8b8b96;--field:#131318;--acc:#ff5a6a;--sh:#ffffff12}
*{box-sizing:border-box;margin:0;padding:0;user-select:none}
html,body{background:var(--tbg,var(--tab));color:var(--fg);font:13px var(--uif,"Segoe UI Variable Text","Segoe UI",sans-serif);overflow:hidden}
.ic{font-family:"Segoe Fluent Icons","Segoe MDL2 Assets";font-style:normal;line-height:1;display:inline-block}
#root{padding:6px}
.it{display:flex;align-items:center;gap:12px;height:34px;padding:0 12px;border-radius:8px;white-space:nowrap}
.it:hover,.it.sel{background:var(--sh)}
.it .ic{width:16px;text-align:center;color:var(--dim);font-size:14px}
.it .k{margin-left:auto;padding-left:24px;color:var(--dim);font-size:12px}
.sp{height:1px;background:var(--line);margin:5px 8px}
.zr{display:flex;align-items:center;gap:4px;height:38px;padding:0 6px 0 12px}
.zr .l{flex:1;color:var(--fg)}
.zb{width:32px;height:30px;border-radius:8px;display:flex;align-items:center;justify-content:center;font-size:13px}
.zb:hover{background:var(--sh)}
.zp{min-width:48px;text-align:center;color:var(--dim)}
.sg{display:flex;align-items:center;gap:12px;height:38px;padding:0 12px;border-radius:8px;white-space:nowrap;overflow:hidden}
.sg.sel,.sg:hover{background:var(--sh)}
.sg .ic{width:16px;color:var(--dim);flex:none}
.sg .t{overflow:hidden;text-overflow:ellipsis;flex:0 1 auto}
.sg .u{color:var(--dim);overflow:hidden;text-overflow:ellipsis;flex:1;min-width:0;font-size:12px}
.sg b{font-weight:600}
.hd{display:flex;align-items:center;gap:12px;padding:10px 10px 12px}
.big{width:44px;height:44px;border-radius:14px;display:flex;align-items:center;justify-content:center;font-size:20px;background:var(--sh);color:var(--dim);flex:none}
.big.on{background:color-mix(in srgb,var(--acc) 18%,transparent);color:var(--acc)}
.hd .t1{font-size:15px;font-weight:600}
.hd .t2{color:var(--dim);font-size:12px;margin-top:2px}
.sw{margin-left:auto;position:relative;width:40px;height:22px;flex:none;border-radius:11px;background:var(--line);transition:background .15s}
.sw::after{content:"";position:absolute;top:3px;left:3px;width:16px;height:16px;border-radius:50%;background:#fff;transition:transform .15s}
.sw.on{background:var(--acc)}.sw.on::after{background:var(--accfg,#fff)}
.sw.on::after{transform:translateX(18px)}
.row{display:flex;align-items:center;gap:10px;min-height:40px;padding:0 10px;border-radius:8px}
.stat{display:flex;gap:8px;padding:0 4px 8px}
.stat div{flex:1;background:var(--sh);border-radius:10px;padding:10px 12px}
.stat b{display:block;font-size:20px;font-weight:600}
.stat span{color:var(--dim);font-size:11.5px}
#q{width:100%;height:38px;border-radius:9px;border:1px solid var(--line);background:var(--field);color:var(--fg);font:13px var(--uif,"Segoe UI Variable Text","Segoe UI",sans-serif);padding:0 12px;outline:none;user-select:text}
#q:focus{border-color:color-mix(in srgb,var(--acc) 70%,transparent)}
.cl{max-height:220px;overflow-y:auto;margin-top:8px;position:relative}
.eng{display:flex;align-items:center;gap:4px;padding:8px 10px 4px;margin-top:4px;border-top:1px solid var(--line);color:var(--dim);font-size:12px}
.eng span{margin-right:6px}
.ec{width:30px;height:28px;border-radius:7px;display:flex;align-items:center;justify-content:center}
.ec:hover{background:var(--sh)}
.ec.on{background:color-mix(in srgb,var(--acc) 18%,transparent)}
.ec img{width:16px;height:16px}
.cl::-webkit-scrollbar{width:8px}.cl::-webkit-scrollbar-thumb{background:var(--line);border-radius:4px}
.cc{display:flex;align-items:center;gap:12px;height:40px;padding:0 12px;border-radius:8px;font-size:13.5px}
.cc:hover{background:var(--sh)}
.cc.sel{background:color-mix(in srgb,var(--acc) 16%,transparent);color:var(--fg)}
.cc img{width:24px;height:17px;border-radius:3px;object-fit:cover}
.cc .fb{width:24px;height:17px;border-radius:2px;background:var(--line);font-size:8px;display:flex;align-items:center;justify-content:center;color:var(--dim)}
.cc .k{margin-left:auto;color:var(--dim);font-size:11px}
.note{color:var(--dim);font-size:11.5px;line-height:1.45;padding:8px 10px 4px}
.rf{width:16px;height:16px;border-radius:3px;flex:none}
.dlh{display:flex;align-items:center;gap:2px;padding:4px 2px 6px 10px}
.dlh b{flex:1;font-size:13.5px;font-weight:600}
.dll{max-height:440px;overflow-y:auto;overflow-x:hidden}
.dr{display:flex;align-items:center;gap:10px;padding:7px 4px 7px 10px;border-radius:8px}
.dr:hover{background:var(--sh)}
.dr .fi{font-size:20px;width:24px;text-align:center;color:var(--dim);flex:none}
.dr.ok .fi{color:var(--fg)}
.dm{flex:1;min-width:0}
.dn{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-size:12.5px}
.ds{color:var(--dim);font-size:11.5px;margin-top:2px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.db{height:4px;border-radius:2px;background:var(--sh);margin-top:5px;overflow:hidden}
.db i{display:block;height:100%;background:var(--acc);border-radius:2px;transition:width .3s}
.dr .zb{width:28px;height:28px;flex:none;opacity:0}
.dr:hover .zb,.dr .zb.on{opacity:1}
.dr.bad .dn{color:var(--dim)}
.more{justify-content:center;color:var(--dim)}
.tp{padding:6px 6px 4px}
.tpt{font-weight:600;font-size:12.5px;line-height:1.35;white-space:normal;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
.tph{display:flex;align-items:center;gap:6px;color:var(--dim);font-size:11.5px;margin-top:4px;white-space:nowrap;overflow:hidden}
.tph img{width:14px;height:14px;border-radius:3px;flex:none}
.tpi{margin-top:9px;aspect-ratio:16/10;border-radius:7px;overflow:hidden;background:var(--field);border:1px solid var(--line)}
.tpi img{width:100%;height:100%;object-fit:cover;object-position:top center;display:block}
.tpn{margin-top:8px;color:var(--dim);font-size:11.5px}
.qrw{padding:12px 10px 8px;display:flex;flex-direction:column;align-items:center;gap:7px}
.qrc{width:224px;height:224px;background:#fff;border-radius:14px;padding:8px}
.qrc svg{width:100%;height:100%;display:block}
.qrt{font-weight:600;font-size:13px;max-width:270px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-top:4px}
.qru{color:var(--dim);font-size:11.5px;max-width:270px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.qrb{display:flex;gap:8px;margin-top:6px} .pq{padding:12px} .pqh{display:flex;gap:11px;align-items:center} .pqh .t1{font-weight:600;word-break:break-all} .pqh .t2{color:var(--dim);font-size:12.5px;margin-top:2px} .pqb{display:flex;gap:8px;justify-content:flex-end;margin-top:14px} .pqb .qb{justify-content:center;min-width:84px;cursor:default} .qb.pri{background:var(--acc);color:#000;font-weight:600} .qb.pri:hover{background:color-mix(in srgb,var(--acc) 85%,#fff)} .pqo{margin-top:10px;text-align:right;font-size:12px;color:var(--dim)} .pqo:hover{color:var(--fg);text-decoration:underline} .pst{margin-left:auto;font-size:11.5px;padding:2px 8px;border-radius:10px} .pst.allow{background:#3fb95026;color:#3fb950} .pst.block{background:#ff6b6b26;color:#ff6b6b}
.qb{height:30px;padding:0 13px;border-radius:7px;background:var(--sh);display:flex;align-items:center;gap:7px;font-size:12.5px}
.qb:hover{background:color-mix(in srgb,var(--fg) 16%,transparent)}
.qb .ic{font-size:12px}
.sw.sm{width:32px;height:18px}.sw.sm::after{width:12px;height:12px}.sw.sm.on::after{transform:translateX(14px)}
.big.voff,.big.verr{color:#ff6a75;background:color-mix(in srgb,#ff6a75 14%,transparent)}
.big.von{color:#3fd98b;background:color-mix(in srgb,#3fd98b 14%,transparent)}
.big.vbusy{color:#e6b440;background:color-mix(in srgb,#e6b440 14%,transparent)}
.vf{display:flex;align-items:center;justify-content:space-between;padding:8px 6px 2px;font-size:12px;color:var(--dim)}
.lk{color:var(--acc);cursor:default}
.lk:hover{text-decoration:underline}
.btns{display:flex;gap:6px;padding:8px 4px 2px}
.b{flex:1;height:32px;border-radius:8px;background:var(--sh);display:flex;align-items:center;justify-content:center;gap:6px;font-size:12.5px}
.b:hover{background:color-mix(in srgb,var(--fg) 14%,transparent)}
.b.pri{background:var(--acc);color:var(--accfg,#fff)}
.fd{display:flex;align-items:center;gap:6px;padding:2px}
.fd #q{flex:1}
.fd .n{color:var(--dim);font-size:12px;min-width:54px;text-align:center}
</style></head><body><div id="root"></div>
<script>
const send=m=>window.ipc.postMessage(m),root=document.getElementById('root');
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
function report(){requestAnimationFrame(()=>send('h:'+Math.ceil(root.getBoundingClientRect().height)))}
let K='',D={};
function hi(t,q){if(!q)return esc(t);const i=t.toLowerCase().indexOf(q.toLowerCase());if(i<0)return esc(t);return esc(t.slice(0,i))+'<b>'+esc(t.slice(i,i+q.length))+'</b>'+esc(t.slice(i+q.length))}
let DLN=40;
function fsize(b){if(!(b>0))return'';const u=['B','KB','MB','GB'];let i=0;while(b>=1024&&i<3){b/=1024;i++}return(i?b.toFixed(b<10?1:0):b)+' '+u[i]}
function ago(t){const s=Date.now()/1000-t;if(s<60)return'just now';if(s<3600)return Math.floor(s/60)+' min ago';if(s<86400)return Math.floor(s/3600)+' h ago';return new Date(t*1000).toLocaleDateString(undefined,{day:'numeric',month:'short'})}
function ficon(n){const e=(String(n).split('.').pop()||'').toLowerCase();if(/^(png|jpe?g|gif|webp|bmp|svg|ico|avif)$/.test(e))return'\uEB9F';if(/^(mp4|mkv|webm|mov|avi)$/.test(e))return'\uE714';if(/^(mp3|wav|flac|ogg|m4a)$/.test(e))return'\uE8D6';if(/^(zip|rar|7z|tar|gz)$/.test(e))return'\uF012';if(/^(exe|msi|bat|cmd)$/.test(e))return'\uECAA';if(e==='pdf')return'\uEA90';if(/^(txt|lua|luau|js|json|md|rs|py|log|csv)$/.test(e))return'\uE8A5';return'\uE7C3'}
function dlText(x){if(x.s==='going')return(x.t>0?fsize(x.g)+' of '+fsize(x.t):fsize(x.g)||'Starting…');if(x.s==='paused')return'Paused \u00b7 '+(x.t>0?fsize(x.g)+' of '+fsize(x.t):fsize(x.g));if(x.s==='cancelled')return'Cancelled';if(x.s==='failed')return'Failed \u00b7 '+esc(x.h||'');return[fsize(x.t||x.g),x.h,ago(x.at)].filter(Boolean).map(esc).join(' \u00b7 ')}
function dlRow(x){const going=x.s==='going'||x.s==='paused',p=x.t>0?Math.min(100,x.g*100/x.t):0;
 return'<div class="dr'+(x.s==='done'?' ok':'')+(x.s==='failed'||x.s==='cancelled'?' bad':'')+'" data-i="'+x.i+'"'+(x.s==='done'?' data-a="dl:open:'+x.i+'" title="Open"':'')+'><i class="ic fi">'+ficon(x.n)+'</i><div class="dm"><div class="dn">'+esc(x.n)+'</div>'+
 (going?'<div class="db"><i style="width:'+p+'%"></i></div>':'')+'<div class="ds">'+dlText(x)+'</div></div>'+
 (going?'<div class="zb on" data-a="dl:'+(x.s==='paused'?'resume':'pause')+':'+x.i+'" title="'+(x.s==='paused'?'Resume':'Pause')+'"><i class="ic">'+(x.s==='paused'?'\uE768':'\uE769')+'</i></div><div class="zb on" data-a="dl:cancel:'+x.i+'" title="Cancel"><i class="ic">\uE711</i></div>'
 :x.s==='done'?'<div class="zb" data-a="dl:folder:'+x.i+'" title="Show in folder"><i class="ic">\uE838</i></div><div class="zb" data-a="dl:remove:'+x.i+'" title="Remove from list"><i class="ic">\uE711</i></div>':'<div class="zb on" data-a="dl:retry:'+x.i+'" title="Try again"><i class="ic">\uE72C</i></div><div class="zb" data-a="dl:remove:'+x.i+'" title="Remove from list"><i class="ic">\uE711</i></div>')+'</div>'}
function dlProg(id,g,t){const x=(D.items||[]).find(x=>x.i===id);if(!x)return;x.g=g;x.t=t;const r=document.querySelector('.dr[data-i="'+id+'"]');if(!r)return;const b=r.querySelector('.db i');if(b)b.style.width=(t>0?Math.min(100,g*100/t):0)+'%';const s=r.querySelector('.ds');if(s)s.innerHTML=dlText(x)}
function show(kind,d,theme){K=kind;D=d;if(theme)document.documentElement.style.cssText=theme;let h='';
 if(kind==='suggest'){h=d.items.map((x,i)=>'<div class="sg'+(i===d.sel?' sel':'')+'" data-i="'+i+'"><i class="ic">'+({h:'',b:'',s:'',u:'',r:''}[x.k]||'')+'</i><span class="t">'+hi(x.t,d.q)+'</span>'+(x.u?'<span class="u">— '+hi(x.u,d.q)+'</span>':'')+'</div>').join('')+(d.engines?'<div class="eng"><span>Search with</span>'+d.engines.map(e=>'<div class="ec'+(e[0]===d.cur?' on':'')+'" data-e="'+e[0]+'" title="'+esc(e[1])+'"><img src="https://'+e[2]+'/favicon.ico"></div>').join('')+'</div>':'')}
 else if(kind==='dl'){if(d.fresh)DLN=40;const it=d.items||[];
  h='<div class="dlh"><b>Downloads</b><div class="zb" data-a="dl:dir" title="Open Downloads folder"><i class="ic">\uE838</i></div>'+(it.some(x=>x.s!=='going'&&x.s!=='paused')?'<div class="zb" data-a="dl:clear" title="Clear list"><i class="ic">\uE74D</i></div>':'')+'</div>'+
  (it.length?'<div id="dll" class="dll">'+it.slice(0,DLN).map(dlRow).join('')+(it.length>DLN?'<div class="it more" data-more>Show more</div>':'')+'</div>':'<div class="note" style="padding:12px 10px 16px">Files you download will show up here</div>')}
 else if(kind==='tabprev'){h='<div class="tp"><div class="tpt">'+esc(d.t)+'</div><div class="tph">'+(d.f?'<img src="'+esc(d.f)+'">':'')+'<span>'+esc(d.u)+'</span>'+(d.a?'<i class="ic" style="margin-left:auto">\uE767</i>':'')+'</div>'+
  (d.img?'<div class="tpi"><img src="'+esc(d.img)+'"></div>':d.sleep?'<div class="tpn">Sleeping to save memory. It wakes up when you open it.</div>':d.p?'<div class="tpn">Private tab</div>':'')+'</div>'}
 else if(kind==='qr'){h='<div class="qrw"><div class="qrc">'+d.svg+'</div><div class="qrt">'+esc(d.title||d.url)+'</div><div class="qru">'+esc(d.url)+'</div><div class="qrb"><div class="qb" data-a="qr:copy"><i class="ic">\uE8C8</i><span>Copy link</span></div><div class="qb" data-a="qr:save"><i class="ic">\uE74E</i><span>Save image</span></div></div><div class="note" style="text-align:center;padding:4px 6px 2px">Scan it with a phone camera to open this page</div></div>'}
 else if(kind==='closed'){h='<div class="vlab" style="padding:6px 10px 6px">Recently closed</div>'+(d.items.length?d.items.map(x=>'<div class="it" data-a="rc:'+x.i+'" title="'+esc(x.h)+'"><img class="rf" src="/fav/'+esc(x.h)+'"><span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">'+esc(x.t)+'</span>'+(x.p?'<span class="k">Private</span>':'')+'</div>').join(''):'<div class="note">Nothing closed yet</div>')}
 else if(kind==='menu'||kind==='tab'||kind==='bm'){h=d.items.map(x=>x.sep?'<div class="sp"></div>':x.zoom!=null?'<div class="zr"><span class="l">Zoom</span><div class="zb" data-a="zoomout"><i class="ic"></i></div><span class="zp">'+x.zoom+'%</span><div class="zb" data-a="zoomin"><i class="ic"></i></div><div class="zb" data-a="fs" title="Full screen"><i class="ic"></i></div></div>':'<div class="it" data-a="'+x.id+'"><i class="ic">'+(x.i||'')+'</i><span>'+esc(x.l)+'</span>'+(x.k?'<span class="k">'+esc(x.k)+'</span>':'')+'</div>').join('')}
 else if(kind==='perm'){h='<div class="pq"><div class="pqh"><div class="big on"><i class="ic">'+d.i+'</i></div><div><div class="t1">'+esc(d.host)+'</div><div class="t2">wants to '+esc(d.l.charAt(0).toLowerCase()+d.l.slice(1))+'</div></div></div>'+
  '<div class="pqb"><div class="qb" data-a="perm:block:'+d.id+'"><span>Block</span></div><div class="qb pri" data-a="perm:allow:'+d.id+'"><span>Allow</span></div></div>'+
  '<div class="pqo" data-a="perm:once:'+d.id+'">Allow this time only</div></div>'}
 else if(kind==='shield'){h='<div class="hd"><div class="big'+(d.enabled?' on':'')+'"><i class="ic">\uEA18</i></div><div><div class="t1">Ad blocker</div><div class="t2">'+(d.ready?'uBlock Origin Lite '+esc(d.version):'Setting up uBlock Origin Lite…')+'</div></div><div class="sw'+(d.enabled?' on':'')+'" data-a="shield:all"></div></div>'+
  (d.blocked?'<div class="note" style="padding:0 12px 8px">'+d.blocked+' ad'+(d.blocked===1?'':'s')+' and trackers blocked on this page</div>':'')+
  '<div class="sp"></div>'+((d.perms&&d.perms.length)?'<div class="vlab" style="padding:6px 12px 4px">Permissions for this site</div>'+d.perms.map(p=>'<div class="it" data-a="shield:perm:'+p.k+'" title="Click to change"><i class="ic">'+p.i+'</i><span>'+esc(p.l)+'</span><span class="pst '+p.v+'">'+(p.v==='allow'?'Allowed':'Blocked')+'</span></div>').join('')+'<div class="it" data-a="shield:perms"><i class="ic">\uE8D7</i><span>All site permissions</span></div><div class="sp"></div>':'')+(d.site?'<div class="it" data-a="shield:forget"><i class="ic">\uE74D</i><span>Forget '+esc(d.site)+' when I close it</span><span class="sw sm'+(d.forget?' on':'')+'" style="margin-left:auto"></span></div>':'')+(d.ready?'<div class="it" data-a="shield:dash"><i class="ic">\uE8F1</i><span>Trusted sites and filter lists</span></div>':'')+'<div class="it" data-a="shield:settings"><i class="ic">\uE713</i><span>Ad blocker settings</span></div>'}
 else if(kind==='vpn'){const on=d.mode!=='off';const vk=!on?'off':d.state==='on'?'on':d.state==='error'?'err':'busy';
  const st=vk==='off'?'Off':vk==='on'?'Connected'+(d.cc!=='any'?' to '+esc(d.name):''):vk==='err'?esc(d.msg):(d.state==='installing'?esc(d.msg):'Connecting '+(d.pct||0)+'%');
  h='<div class="hd"><div class="big v'+vk+'"><i class="ic">'+(vk==='on'?'\uE72E':'\uE785')+'</i></div><div><div class="t1">VPN</div><div class="t2">'+st+'</div></div><div class="sw'+(on?' on':'')+'" data-a="vpn:toggle"></div></div>'+
  (d.mode==='proxy'?'<div class="note">Using your proxy '+esc(d.proxy)+'</div>':
  '<div class="sp"></div><input id="q" placeholder="Search countries" spellcheck="false"><div class="cl" id="cl"></div>'+
  '<div class="vf"><span id="ipt">'+(vk==='on'?'Checking IP…':'Your real IP is used')+'</span>'+(vk==='on'?'<span class="lk" data-a="vpn:new">New IP</span>':'')+'</div>');
  if(vk==='on')setTimeout(()=>send('act:vpn:ip'),30)}
 else if(kind==='find'){h='<div class="fd"><input id="q" placeholder="Find on page" spellcheck="false" value="'+esc(d.q||'')+'"><span class="n" id="fn">'+(d.n==null?'':d.n+' found')+'</span><div class="zb" data-a="findprev" title="Previous (Shift+Enter)"><i class="ic"></i></div><div class="zb" data-a="findnext" title="Next (Enter)"><i class="ic"></i></div><div class="zb" data-a="findclose" title="Close (Esc)"><i class="ic"></i></div></div>'}
 root.innerHTML=h;
 if(kind==='vpn'&&d.mode!=='proxy'){renderCountries('');const q=document.getElementById('q');q.oninput=()=>renderCountries(q.value)}
 const vt=document.getElementById('vt');if(vt)vt.onclick=()=>send('vpn:toggle');
 if(kind==='dl'){const l=document.getElementById('dll');if(l){l.onscroll=()=>{if(l.scrollTop+l.clientHeight>l.scrollHeight-60&&DLN<(D.items||[]).length){const st=l.scrollTop;DLN+=40;show(K,D);const n=document.getElementById('dll');if(n)n.scrollTop=st}}}}
 if(kind==='tabprev'){const im=root.querySelector('.tpi img');if(im)im.onerror=()=>{im.parentNode.remove();report()}}
 if(kind==='find'){const q=document.getElementById('q');q.focus();q.select();q.oninput=()=>send('find:'+q.value);q.onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();send(e.shiftKey?'findprev':'findnext')}if(e.key==='Escape')send('findclose')}}
 report()}
function renderCountries(f){const cl=document.getElementById('cl');f=f.toLowerCase();
 cl.innerHTML=D.countries.filter(c=>!f||c[1].toLowerCase().includes(f)||c[0]===f).map(c=>'<div class="cc'+(c[0]===D.cc?' sel':'')+'" data-a="vpn:cc:'+c[0]+'">'+(c[0]==='any'?'<span class="fb"><i class="ic"></i></span>':'<img src="https://flagcdn.com/w40/'+c[0]+'.png" onerror="this.outerHTML=\'<span class=fb>'+c[0].toUpperCase()+'</span>\'">')+'<span>'+esc(c[1])+'</span>'+(c[0]===D.cc?'<span class="k"></span>':'')+'</div>').join('');
 cl.querySelectorAll('.k').forEach(k=>k.className='k ic');
 const s=cl.querySelector('.sel');if(s&&!f)cl.scrollTop=Math.max(0,s.offsetTop-cl.offsetTop-cl.clientHeight/2+s.offsetHeight/2)}
function setLook(css){let s=document.getElementById('look');if(!s){s=document.createElement('style');s.id='look';document.head.appendChild(s)}s.textContent=css||''}
function setIp(s){const t=document.getElementById('ipt');if(t)t.textContent=s}
function setFind(n){const e=document.getElementById('fn');if(e)e.textContent=n<0?'':(n===0?'No matches':n+' found')}
root.addEventListener('mousedown',e=>{const ec=e.target.closest('.ec');if(ec){e.preventDefault();send('act:eng:'+ec.dataset.e);return}const s=e.target.closest('.sg');if(s){e.preventDefault();send('pick:'+s.dataset.i);return}});
root.addEventListener('click',e=>{const mo=e.target.closest('[data-more]');if(mo){DLN+=40;show(K,D);return}
 const a=e.target.closest('[data-a]');if(!a)return;const id=a.dataset.a;
 if(id==='qr:copy'){navigator.clipboard.writeText(D.url).then(()=>{a.querySelector('span').textContent='Copied'}).catch(()=>{});return}
 if(id==='qr:save'){const img=new Image();img.onload=()=>{const c=document.createElement('canvas');c.width=c.height=720;const x=c.getContext('2d');x.fillStyle='#fff';x.fillRect(0,0,720,720);x.drawImage(img,0,0,720,720);send('act:qr:save:'+c.toDataURL('image/png').split(',')[1]);a.querySelector('span').textContent='Saved'};img.src='data:image/svg+xml;base64,'+btoa(D.svg);return}
 if(id==='vpn:ip'){const t=document.getElementById('ipt');if(t)t.textContent='Checking…'}
 send('act:'+id)});
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&K!=='find')send('act:close')});
document.addEventListener('contextmenu',e=>{if(e.target.id!=='q')e.preventDefault()});
send('ready');
</script></body></html>"###;

pub const NEWTAB: &str = r###"<!doctype html><html><head><meta charset="utf-8"><title>New tab</title><style>
:root{%THEME%}
%BASE%
html,body{height:100%;overflow:hidden}
body{color:#fff}
#bgl{position:fixed;inset:0;z-index:-2;background-size:cover;background-position:center;transition:filter .3s}
#bgx{position:fixed;inset:-60px;z-index:-3;display:none;filter:blur(36px) brightness(.5) saturate(1.2)}
#wrp{display:flex;justify-content:center}
.wrp{display:inline-flex;align-items:center;gap:9px;margin-top:16px;height:38px;padding:0 7px 0 16px;border-radius:19px;color:#fff;text-decoration:none;font-weight:600;font-size:13.5px;background:linear-gradient(100deg,#ff5f6d,#ffc371 25%,#7b5cff 50%,#22d3ee 75%,#ff5f6d);box-shadow:0 8px 30px #0006}
@keyframes wrpg{to{background-position:-200% 0}}
.wrp #wx{width:26px;height:26px;border-radius:13px;display:flex;align-items:center;justify-content:center;font-size:9px;background:#0003}
.wrp #wx:hover{background:#0005}
#lw{position:fixed;inset:0;width:100vw;height:100vh;z-index:-2;display:none;pointer-events:none}
.lvp{position:relative;overflow:hidden;display:flex;align-items:flex-end;padding:6px;font-size:11px;color:#fff;text-transform:capitalize}
.achw{display:flex;align-items:center;gap:12px;margin-bottom:10px}.achw b{font-size:22px;font-weight:600}
.achb{height:6px;border-radius:3px;background:#ffffff1f;overflow:hidden;margin-bottom:10px}.achb i{display:block;height:100%;background:var(--acc)}
.achn{display:flex;align-items:center;gap:10px;padding:5px 0;font-size:12.5px}.achn .ic{width:18px;color:var(--acc)}.achn span{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.achn em{font-style:normal;opacity:.6;font-variant-numeric:tabular-nums}

#dim{position:fixed;inset:0;z-index:-1;background:#000}
#wrap{position:absolute;inset:0;overflow-y:auto;display:flex;flex-direction:column;align-items:center;padding:9vh 24px 60px}
#clock{font:600 76px var(--uid,"Segoe UI Variable Display","Segoe UI",sans-serif);letter-spacing:-2px;font-variant-numeric:tabular-nums;text-shadow:0 2px 24px #0006;line-height:1.05}
#greet{font-size:17px;opacity:.85;margin-top:4px;text-shadow:0 1px 10px #0008}
#pv{display:none;margin-top:12px;padding:6px 14px;border-radius:14px;background:#0006;font-size:12.5px;backdrop-filter:blur(8px)}
body.private #pv{display:block}
form{margin-top:30px;width:min(640px,90vw);position:relative}
#logo{width:60px;height:60px;margin-bottom:14px;display:none}
body.showlogo #logo{display:block}
#clock{font-size:60px;letter-spacing:-1.5px}
#season{font:500 15px var(--uid,"Segoe UI Variable Display","Segoe UI",sans-serif);color:var(--acc);margin-top:6px;letter-spacing:.2px;display:none}
#season.on{display:block}
#fx{position:fixed;inset:0;width:100%;height:100%;pointer-events:none;z-index:0}
#wrap{z-index:1}
#lights{position:fixed;left:0;right:0;top:0;height:64px;pointer-events:none;z-index:2;display:none}
#lights.on{display:block}
#lights svg{position:absolute;inset:0;width:100%;height:100%}
.bulb{position:absolute;width:9px;height:14px;border-radius:45% 45% 50% 50%/40% 40% 60% 60%}.bulb.lo{opacity:.4}
.bulb::before{content:"";position:absolute;left:2px;top:-4px;width:5px;height:5px;border-radius:1px;background:#55545c}
.bulb::after{content:"";position:absolute;left:-9px;top:-6px;width:27px;height:27px;border-radius:50%;background:radial-gradient(closest-side,currentColor,transparent);opacity:.45;pointer-events:none}
@keyframes tw{0%,100%{opacity:1}50%{opacity:.45}}
#recent{display:none;gap:10px;margin-top:28px;width:min(760px,92vw)}
#recent.on{display:grid;grid-template-columns:repeat(4,1fr)}
#recent .h{grid-column:1/-1;font-size:11.5px;opacity:.7;font-weight:600;letter-spacing:.5px;text-transform:uppercase;margin-bottom:-2px}
.rc{display:flex;align-items:center;gap:10px;padding:10px 12px;border-radius:8px;background:color-mix(in srgb,var(--tab) 85%,transparent);border:1px solid var(--line);color:var(--fg);min-width:0}
.rc:hover{background:var(--sel)}
.rc img{width:18px;height:18px;flex:none}
.rc .rl{width:18px;height:18px;flex:none;border-radius:5px;background:var(--acc);color:var(--accfg,#fff);font-size:11px;font-weight:600;display:flex;align-items:center;justify-content:center}
.rc div{min-width:0}
.rc b{display:block;font-weight:500;font-size:12.5px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.rc small{display:block;color:var(--dim);font-size:11px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#status{display:flex;gap:8px;margin-top:22px;flex-wrap:wrap;justify-content:center}
.st{display:flex;align-items:center;gap:7px;height:28px;padding:0 12px;border-radius:14px;background:color-mix(in srgb,var(--tab) 80%,transparent);border:1px solid var(--line);font-size:12px;color:var(--dim)}
.st .ic{font-size:12px}
.st.good .ic{color:#54ffbd}
.st.bad .ic{color:#ff6a75}
#eng{position:absolute;left:8px;top:50%;transform:translateY(-50%);height:38px;padding:0 8px 0 12px;border-radius:19px;display:flex;align-items:center;gap:6px;z-index:2;color:#ffffff88;font-size:9px}
#eng:hover{background:#ffffff14}
#eng img{width:18px;height:18px;border-radius:4px}
#engm{position:absolute;left:0;top:60px;width:230px;background:var(--tab);border:1px solid var(--line);border-radius:12px;padding:6px;display:none;z-index:5;box-shadow:0 12px 40px #0007;color:var(--fg)}
#engm.open{display:block}
#engm div{display:flex;align-items:center;gap:10px;height:36px;padding:0 10px;border-radius:8px;font-size:13.5px}
#engm div:hover{background:var(--sh)}
#engm div.on{color:var(--acc)}
#engm img{width:16px;height:16px}
body.plain{color:var(--fg)}
body.plain #clock,body.plain #greet,body.plain .ln{text-shadow:none}
body.plain .ln{color:var(--fg)}
body.plain .ln:hover{background:var(--sh)}
body.plain .ln .ico{background:var(--tab);box-shadow:none;border:1px solid var(--line)}
body.plain .ln.add .ico{background:transparent;border:1px dashed var(--line)}
body.plain #q{background:var(--field);border-color:var(--line);color:var(--fg);box-shadow:none;backdrop-filter:none}
body.plain #q::placeholder{color:var(--dim)}
body.plain #q:focus{border-color:color-mix(in srgb,var(--acc) 70%,transparent)}
body.plain #eng{color:var(--dim)}
body.plain #eng:hover{background:var(--sh)}
body.plain #cust{background:var(--tab);border-color:var(--line);color:var(--dim);box-shadow:none}
#q{width:100%;height:54px;border-radius:27px;border:1px solid #ffffff26;background:#14141acc;color:#fff;font-size:16px;padding:0 22px 0 70px;backdrop-filter:blur(14px);box-shadow:0 10px 40px #0005}
#q::placeholder{color:#ffffff88}
#q:focus{border-color:color-mix(in srgb,var(--acc) 80%,transparent);box-shadow:0 0 0 4px color-mix(in srgb,var(--acc) 22%,transparent),0 10px 40px #0005}
.si{position:absolute;left:21px;top:50%;transform:translateY(-50%);color:#ffffff99;font-size:15px;z-index:2;pointer-events:none}
#links{display:flex;flex-wrap:wrap;justify-content:center;gap:12px;margin-top:30px;max-width:760px}
.ln{position:relative;width:88px;display:flex;flex-direction:column;align-items:center;gap:8px;color:#fff;font-size:12px;padding:12px 4px 10px;border-radius:14px;text-shadow:0 1px 6px #000a}
.ln:hover{background:#ffffff1a}
.ln .ico{width:48px;height:48px;border-radius:14px;background:#16161cd0;backdrop-filter:blur(10px);display:flex;align-items:center;justify-content:center;font-weight:600;font-size:19px;box-shadow:0 4px 18px #0004;overflow:hidden}
.ln .ico img{width:26px;height:26px}
.ln .nm{max-width:80px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.ln .rm{position:absolute;top:2px;right:6px;width:20px;height:20px;border-radius:50%;background:#000a;display:none;align-items:center;justify-content:center;font-size:8px}
.ln:hover .rm{display:flex}
.ln.add .ico{background:#ffffff14;border:1px dashed #ffffff40;box-shadow:none}
#widgets{display:grid;grid-template-columns:repeat(auto-fill,300px);justify-content:center;gap:14px;width:100%;max-width:1000px;margin-top:34px}
.w{position:relative;background:color-mix(in srgb,var(--tab) 80%,transparent);backdrop-filter:blur(18px);border:1px solid #ffffff14;border-radius:18px;padding:14px 16px 16px;color:var(--fg);min-height:150px;box-shadow:0 10px 30px #0004;display:flex;flex-direction:column}
.w.wide{grid-column:span 2}
.w.dragging{opacity:.4}
.w.over{outline:2px dashed var(--acc);outline-offset:3px}
.wh{display:flex;align-items:center;gap:6px;margin-bottom:10px;cursor:grab}
.wh .tt{font-size:12px;font-weight:600;letter-spacing:.4px;text-transform:uppercase;color:var(--dim);flex:1}
.wa{display:none;gap:2px}
.w:hover .wa{display:flex}
.wa span{width:24px;height:24px;border-radius:6px;display:flex;align-items:center;justify-content:center;font-size:11px;color:var(--dim)}
.wa span:hover{background:var(--sh);color:var(--fg)}
.wb{flex:1;display:flex;flex-direction:column;min-height:0}
.wb textarea{flex:1;min-height:110px;background:transparent;border:none;padding:0;color:var(--fg);resize:none;line-height:1.5}
.wb input[type=text]{height:32px;font-size:13px;width:100%}
.todo{list-style:none;margin-top:8px;display:flex;flex-direction:column;gap:2px;max-height:180px;overflow:auto}
.todo li{display:flex;align-items:center;gap:8px;padding:5px 4px;border-radius:6px}
.todo li:hover{background:var(--sh)}
.todo li.done span{text-decoration:line-through;color:var(--dim)}
.todo .ck{width:18px;height:18px;border-radius:5px;border:1.5px solid var(--dim);display:flex;align-items:center;justify-content:center;font-size:10px;flex:none}
.todo li.done .ck{background:var(--acc);border-color:var(--acc);color:var(--accfg,#fff)}
.todo .del{margin-left:auto;opacity:0;font-size:9px;color:var(--dim)}
.todo li:hover .del{opacity:1}
.wt{display:flex;align-items:center;gap:14px}
.wt .tmp{font-size:44px;font-weight:600;letter-spacing:-1px}
.wt .sym{font-size:40px}
.wd{color:var(--dim);font-size:12.5px;margin-top:2px}
.fc{display:flex;gap:6px;margin-top:12px}
.fc div{flex:1;text-align:center;background:var(--sh);border-radius:10px;padding:6px 0;font-size:12px}
.fc b{display:block;font-size:15px;margin:2px 0}
.cal{display:grid;grid-template-columns:repeat(7,1fr);gap:2px;text-align:center;font-size:12px}
.cal .h{color:var(--dim);font-size:11px;padding-bottom:4px}
.cal .d{padding:5px 0;border-radius:7px}
.cal .d.t{background:var(--acc);color:var(--accfg,#fff);font-weight:600}
.cal .d.o{color:var(--dim);opacity:.45}
.big2{font-size:38px;font-weight:600;letter-spacing:-1px}
.cdn{display:flex;gap:8px;margin-top:6px}
.cdn div{flex:1;background:var(--sh);border-radius:10px;padding:8px 0;text-align:center}
.cdn b{display:block;font-size:22px}
.cdn span{font-size:11px;color:var(--dim)}
.wf{border:none;border-radius:10px;width:100%;flex:1;min-height:200px;background:#fff1}
.quote{font-size:16px;line-height:1.5;font-style:italic}
.qa{color:var(--dim);margin-top:8px;font-size:12.5px}
.form{display:flex;flex-direction:column;gap:8px}
.form label{font-size:12px;color:var(--dim)}
.form .rowb{display:flex;gap:6px;justify-content:flex-end;margin-top:4px}
#cust{position:fixed;z-index:6;right:18px;bottom:18px;width:42px;height:42px;border-radius:50%;background:#14141ad0;backdrop-filter:blur(12px);border:1px solid #ffffff22;display:flex;align-items:center;justify-content:center;font-size:16px;color:#fff;box-shadow:0 6px 20px #0005}
#cust:hover{background:#24242cdd}
#drawer{position:fixed;top:0;right:0;bottom:0;width:380px;background:var(--tab);color:var(--fg);border-left:1px solid var(--line);box-shadow:-20px 0 50px #0006;transform:translateX(105%);transition:transform .22s ease;display:flex;flex-direction:column;z-index:10}
#drawer.open{transform:none}
.dh{display:flex;align-items:center;padding:16px 18px 10px;font-size:17px;font-weight:600}
.dh span{margin-left:auto;width:30px;height:30px;border-radius:8px;display:flex;align-items:center;justify-content:center;font-size:11px}
.dh span:hover{background:var(--sh)}
.dt{display:flex;gap:4px;padding:0 14px 10px;border-bottom:1px solid var(--line)}
.dt div{padding:7px 12px;border-radius:8px;color:var(--dim);font-size:13px}
.dt div.on{background:var(--sh);color:var(--fg)}
.dc{flex:1;overflow-y:auto;padding:16px 18px 30px}
.sec{font-size:12px;font-weight:600;color:var(--dim);text-transform:uppercase;letter-spacing:.5px;margin:18px 0 10px}
.sec:first-child{margin-top:0}
.grid{display:grid;grid-template-columns:repeat(4,1fr);gap:8px}
.pv{aspect-ratio:16/10;border-radius:10px;border:2px solid transparent;background-size:cover;background-position:center}
.pv.on{border-color:var(--acc)}
.cs{aspect-ratio:1;border-radius:50%;border:2px solid transparent}
.cs.on{border-color:var(--fg)}
.opt{display:flex;align-items:center;gap:10px;min-height:42px}
.opt span{flex:1}
.rng{width:100%;accent-color:var(--acc)}
.wl{display:flex;flex-direction:column;gap:6px}
.wl div{display:flex;align-items:center;gap:12px;padding:10px 12px;border-radius:10px;background:var(--sh)}
.wl .ic{font-size:16px;width:20px;color:var(--acc)}
.wl b{font-weight:600;display:block;font-size:13.5px}
.wl small{color:var(--dim);font-size:11.5px}
.wl button{margin-left:auto;height:28px;padding:0 12px;font-size:12px}
#modal{position:fixed;inset:0;background:#0008;display:none;align-items:center;justify-content:center;z-index:20}
#modal.open{display:flex}
#mbox{width:360px;background:var(--tab);color:var(--fg);border:1px solid var(--line);border-radius:16px;padding:18px;box-shadow:0 20px 60px #0008}
#mbox h3{font-size:16px;margin-bottom:12px}
</style></head><body>
<div id="bgx"></div><div id="bgl"></div><canvas id="lw"></canvas><div id="dim"></div>
<canvas id="fx"></canvas><div id="lights"></div>
<div id="wrap"><img id="logo" alt=""><div id="clock"></div><div id="greet"></div><div id="pv"><i class="ic">&#xE72E;</i>&nbsp; Private tab — history, cookies and site data are not kept</div>
<form id="f"><div id="eng" title="Search engine"><img id="engi"><i class="ic">&#xE70D;</i></div><input id="q" autocomplete="off" spellcheck="false"><div id="engm"></div></form>
<div id="links"></div><div id="recent"></div><div id="status"></div><div id="wrp"></div><div id="widgets"></div></div>
<div id="cust" title="Customize"><i class="ic">&#xE771;</i></div>
<div id="drawer"><div class="dh">Customize<span id="dx"><i class="ic">&#xE8BB;</i></span></div>
<div class="dt"><div data-t="bg" class="on">Background</div><div data-t="wd">Widgets</div><div data-t="ly">Layout</div></div><div class="dc" id="dc"></div></div>
<div id="modal"><div id="mbox"></div></div>
<input type="file" id="file" accept="image/*" style="display:none">
<script>
const RB=%DATA%;
const send=m=>window.ipc.postMessage(m),$=i=>document.getElementById(i);
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
const GRAD={aurora:'radial-gradient(60% 55% at 18% 20%,#ff9a3d66,transparent 62%),radial-gradient(55% 55% at 82% 28%,#7c4dff77,transparent 62%),radial-gradient(70% 60% at 50% 105%,#ff4d6d55,transparent 62%),#0e0e14',
ocean:'linear-gradient(160deg,#0f2027,#203a43 45%,#2c5364)',sunset:'linear-gradient(160deg,#3a1c71,#d76d77 55%,#ffaf7b)',forest:'linear-gradient(160deg,#0b3d2e,#134e5e 45%,#71b280)',
candy:'linear-gradient(160deg,#6a3093,#a044ff 50%,#f5af19)',night:'radial-gradient(80% 60% at 50% 0%,#1c2a5a,#05060c 70%)',dusk:'linear-gradient(160deg,#141e30,#243b55 50%,#fd746c)',
mint:'linear-gradient(160deg,#0f3443,#34e89e)',ember:'radial-gradient(70% 60% at 30% 30%,#ff512f88,transparent 60%),radial-gradient(60% 60% at 80% 80%,#dd247688,transparent 60%),#120a0e',
mono:'linear-gradient(160deg,#1a1a1d,#0b0b0d)',royal:'linear-gradient(160deg,#141e30,#35577d 50%,#8e9eab)',peach:'linear-gradient(160deg,#ee9ca7,#ffdde1)'};
const COLORS=['#0e0e14','#1b2838','#14281d','#2d1b2e','#3a2618','#202020','#0b3d91','#5b2a86'];
const WT={weather:['Weather','','Current weather and 3 days'],notes:['Notes','','Quick notes, saved automatically'],todo:['To-do','','A simple checklist'],calendar:['Calendar','','This month at a glance'],
countdown:['Countdown','','Days until something'],worldclock:['World clock','','Time in another city'],quote:['Quote','','A new quote every day'],shield:['Ad blocker','','How much was blocked'],
embed:['Web embed','','Show any web page that allows it'],html:['Custom HTML','','Write your own widget'],ach:['Achievements','\uE734','Your progress and what to unlock next']};
const LIVE={aurora:'#06121a',rain:'#0a0f17',stars:'#04050b',waves:'#061424',lava:'#14060a',fireflies:'#06100b'};
let lwRun=0;
function liveBg(kind){const c=$('lw');cancelAnimationFrame(lwRun);lwRun=0;if(!kind){c.style.display='none';return}c.style.display='block';
 const x=c.getContext('2d');let W=0,H=0;const R=.5;const fit=()=>{W=c.width=Math.ceil(innerWidth*R);H=c.height=Math.ceil(innerHeight*R)};fit();onresize=fit;
 const rnd=(a,b)=>a+Math.random()*(b-a);const acc=getComputedStyle(document.documentElement).getPropertyValue('--acc').trim()||'#ff5a6a';
 const P=[];const N={rain:260,stars:320,fireflies:70,lava:7}[kind]||0;
 for(let i=0;i<N;i++)P.push({x:Math.random(),y:Math.random(),z:Math.random(),v:rnd(.4,1),a:Math.random()*6.28,s:rnd(.6,1.4)});
 let last=0,t=0;
 const draw=now=>{lwRun=requestAnimationFrame(draw);if(document.hidden||now-last<33)return;const dt=Math.min(.1,(now-last)/1000);last=now;t+=dt;
  x.globalCompositeOperation='source-over';x.fillStyle=LIVE[kind];x.fillRect(0,0,W,H);
  if(kind==='aurora'){x.globalCompositeOperation='lighter';[['31,209,165',0,.34],['59,123,255',2.1,.42],['161,59,255',4.2,.5]].forEach(([col,o,base])=>{const top=H*(base-.28),bot=H*base;const g=x.createLinearGradient(0,top,0,bot+H*.12);g.addColorStop(0,'rgba('+col+',0)');g.addColorStop(.7,'rgba('+col+',.55)');g.addColorStop(1,'rgba('+col+',0)');x.fillStyle=g;const n=90,w=W/n+1;
    for(let i=0;i<n;i++){const u=i/n,sh=Math.sin(u*9+t*.45+o)*H*.06+Math.sin(u*23-t*.3+o)*H*.025;const a=.3+.7*Math.max(0,Math.sin(u*6+t*.5+o*1.7))*(.6+.4*Math.sin(u*2.3-t*.2));x.globalAlpha=a;x.fillRect(u*W,top+sh,w,bot-top+H*.12)}});x.globalAlpha=1;
   x.globalCompositeOperation='source-over';for(let i=0;i<60;i++){x.fillStyle='rgba(255,255,255,'+(.25+.25*Math.sin(t*2+i))+')';x.fillRect((i*97.3%1)*W,(i*41.7%1)*H*.9,1,1)}}
  else if(kind==='rain'){x.strokeStyle='rgba(160,190,230,.35)';x.lineWidth=1;x.beginPath();P.forEach(p=>{p.y+=dt*(1.2+p.z*1.4);p.x-=dt*.08;if(p.y>1){p.y=-.05;p.x=Math.random()*1.1}const px=p.x*W,py=p.y*H,l=6+p.z*10;x.moveTo(px,py);x.lineTo(px-l*.15,py+l)});x.stroke();
   const g=x.createLinearGradient(0,H*.7,0,H);g.addColorStop(0,'transparent');g.addColorStop(1,'rgba(60,90,140,.25)');x.fillStyle=g;x.fillRect(0,H*.7,W,H*.3)}
  else if(kind==='stars'){const cx=W/2,cy=H/2;P.forEach(p=>{p.z-=dt*.12*p.v;if(p.z<=.02){p.z=1;p.x=Math.random();p.y=Math.random()}const sx=cx+(p.x-.5)*W/p.z*.5,sy=cy+(p.y-.5)*H/p.z*.5;if(sx<0||sx>W||sy<0||sy>H){p.z=1;return}const r=Math.max(.4,(1-p.z)*1.8);x.fillStyle='rgba(255,255,255,'+(1-p.z)+')';x.fillRect(sx,sy,r,r)})}
  else if(kind==='waves'){for(let k=0;k<5;k++){x.beginPath();x.moveTo(0,H);for(let i=0;i<=60;i++){const px=i/60*W;x.lineTo(px,H*(.45+k*.1)+Math.sin(i*.25+t*(.6+k*.15)+k)*H*.03+Math.sin(i*.07-t*.4)*H*.04)}x.lineTo(W,H);x.closePath();x.fillStyle='rgba('+(20+k*8)+','+(70+k*18)+','+(140+k*16)+','+(.25+k*.1)+')';x.fill()}}
  else if(kind==='lava'){x.filter='blur('+Math.round(W/40)+'px)';x.globalCompositeOperation='lighter';P.forEach((p,i)=>{const px=(.5+.4*Math.sin(t*.12*p.v+p.a))*W,py=(.5+.42*Math.sin(t*.09*p.s+p.a*2))*H,r=H*(.12+.06*Math.sin(t*.3+i));const g=x.createRadialGradient(px,py,0,px,py,r);g.addColorStop(0,i%2?'#ff5a3c':'#ff2d7a');g.addColorStop(1,'transparent');x.fillStyle=g;x.beginPath();x.arc(px,py,r,0,6.28);x.fill()});x.filter='none'}
  else if(kind==='fireflies'){x.globalCompositeOperation='lighter';P.forEach(p=>{p.a+=dt*(rnd(-1,1));p.x+=Math.cos(p.a)*dt*.02;p.y+=Math.sin(p.a)*dt*.02;p.x=(p.x+1)%1;p.y=(p.y+1)%1;const px=p.x*W,py=p.y*H,gl=.5+.5*Math.sin(t*p.s*2+p.z*9),r=3+p.z*4;const g=x.createRadialGradient(px,py,0,px,py,r*3);g.addColorStop(0,'rgba(220,255,120,'+gl*.9+')');g.addColorStop(1,'transparent');x.fillStyle=g;x.fillRect(px-r*3,py-r*3,r*6,r*6)})}
 };lwRun=requestAnimationFrame(draw)}
const DEF={bg:{type:'color',value:'#0e0e14',dim:60,blur:0},showLogo:true,showClock:false,h24:true,showGreeting:false,seasonal:true,showRecent:false,showStatus:true,name:'',showSearch:true,showLinks:true,links:null,widgets:[]};
let S=Object.assign({},DEF,RB.newtab||{});S.bg=Object.assign({},DEF.bg,S.bg||{});if(!Array.isArray(S.widgets))S.widgets=[];
let saveT=0;function save(){clearTimeout(saveT);saveT=setTimeout(()=>send('rb:newtab:'+JSON.stringify(S)),350)}
if(RB.private)document.body.classList.add('private');
function bgSize(b){const W=innerWidth,H=innerHeight;
 if(!b.w||!b.h){if(bgSize.v!==b.v){bgSize.v=b.v;const im=new Image();im.onload=()=>{b.w=im.naturalWidth;b.h=im.naturalHeight;save();applyBg()};im.src='/bg.jpg?v='+(b.v||0)}return 'contain'}
 const fit=Math.min(W/b.w,H/b.h),cov=Math.max(W/b.w,H/b.h);
 const s=b.zoom?fit*b.zoom/100:(cov/fit<=1.06?cov:fit);
 return Math.round(b.w*s)+'px '+Math.round(b.h*s)+'px'}
function zoomLabel(b){return b.zoom?'Image zoom '+b.zoom+'%':'Image zoom: fit whole image'}
addEventListener('resize',()=>{if(S.bg&&S.bg.type==='image')applyBg()});
function applyBg(){const b=S.bg,l=$('bgl');let v;
 document.body.classList.toggle('plain',b.type==='theme');if(b.type==='theme')v='var(--bg)';else if(b.type==='image')v='url("/bg.jpg?v='+(b.v||0)+'") center/'+bgSize(b)+' no-repeat';else if(b.type==='daily')v='url("/daily.jpg?d='+RB.today+'") center/cover,'+GRAD.night;else if(b.type==='color')v=b.value;else if(b.type==='live')v=LIVE[b.value]||'#05060c';else v=GRAD[b.value]||GRAD.aurora;liveBg(b.type==='live'&&LIVE[b.value]?b.value:'');{const bl=(b.type==='live'?(b.blur||0):0)+(b.type==='live'&&b.value==='aurora'?7:0);$('lw').style.filter=bl?'blur('+bl+'px)':''}
 l.style.background=v;const bx=$('bgx');if(b.type==='image'){bx.style.background='url("/bg.jpg?v='+(b.v||0)+'") center/cover,#111';bx.style.display='block'}else bx.style.display='none';l.style.filter=b.blur?'blur('+b.blur+'px)':'';l.style.inset=b.blur?(-b.blur*2)+'px':'0';$('dim').style.opacity=(b.dim||0)/100}
function tick(){const d=new Date();const h=d.getHours(),m=String(d.getMinutes()).padStart(2,'0');
 $('clock').textContent=S.h24?String(h).padStart(2,'0')+':'+m:((h%12)||12)+':'+m+(h<12?' am':' pm');
 const g=h<5?'Good night':h<12?'Good morning':h<18?'Good afternoon':'Good evening';
 $('greet').textContent=g+(S.name?', '+S.name:'')+' · '+d.toLocaleDateString(undefined,{weekday:'long',day:'numeric',month:'long'});
 setTimeout(tick,60000-d.getSeconds()*1000-d.getMilliseconds()+30)}
function layout(){document.body.classList.toggle('showlogo',!!S.showLogo);extras();$('clock').style.display=S.showClock?'':'none';$('greet').style.display=S.showGreeting?'':'none';$('f').style.display=S.showSearch?'':'none';$('links').style.display=S.showLinks?'':'none'}
$('logo').src=RB.logo;
function engines(){const cur=RB.engines.find(e=>e[0]===RB.engineId)||RB.engines[0];$('engi').src='https://'+cur[2]+'/favicon.ico';$('q').placeholder='Search '+cur[1]+' or type a web address';RB.search=cur[3];
 $('engm').innerHTML=RB.engines.map(e=>'<div data-en="'+e[0]+'" class="'+(e[0]===cur[0]?'on':'')+'"><img src="https://'+e[2]+'/favicon.ico">'+esc(e[1])+'</div>').join('');
 $('engm').querySelectorAll('[data-en]').forEach(d=>d.onclick=e=>{e.stopPropagation();RB.engineId=d.dataset.en;send('rb:set:search:'+JSON.stringify(d.dataset.en));$('engm').classList.remove('open');engines();$('q').focus()})}
$('eng').onclick=e=>{e.stopPropagation();$('engm').classList.toggle('open')};document.addEventListener('click',()=>$('engm').classList.remove('open'));
engines();
$('f').onsubmit=e=>{e.preventDefault();const v=$('q').value.trim();if(!v)return;
 location.href=/^[a-z]+:\/\//i.test(v)?v:((!/\s/.test(v)&&/\.[a-z]{2,}(\/|:|$)/i.test(v))||/^localhost(:|\/|$)/i.test(v))?'https://'+v:RB.search.replace('%s',encodeURIComponent(v))};
function hostOf(u){try{return new URL(u).hostname.replace(/^www\./,'')}catch(e){return u}}
function links(){const L=S.links||RB.top.map(t=>({t:t[0],u:t[1]}));
 $('links').innerHTML=L.slice(0,12).map((x,i)=>'<a class="ln" href="'+esc(x.u)+'" title="'+esc(x.u)+'"><span class="rm" data-r="'+i+'"><i class="ic"></i></span><span class="ico"><img src="/fav/'+esc(hostOf(x.u))+'" data-alt="'+esc((RB.favs&&RB.favs[hostOf(x.u)])||('https://'+hostOf(x.u)+'/favicon.ico'))+'" data-l="'+esc((x.t||'?')[0].toUpperCase())+'"></span><span class="nm">'+esc(x.t||hostOf(x.u))+'</span></a>').join('')+
 (L.length<12?'<a class="ln add" href="#" id="addln"><span class="ico"><i class="ic"></i></span><span class="nm">Add</span></a>':'');
 $('links').querySelectorAll('img').forEach(i=>i.onerror=()=>{if(i.dataset.alt){const a=i.dataset.alt;i.dataset.alt='';i.src=a;return}i.parentElement.textContent=i.dataset.l});
 $('links').querySelectorAll('.rm').forEach(r=>r.onclick=e=>{e.preventDefault();e.stopPropagation();const L2=(S.links||RB.top.map(t=>({t:t[0],u:t[1]}))).slice();L2.splice(+r.dataset.r,1);S.links=L2;save();links()});
 const a=$('addln');if(a)a.onclick=e=>{e.preventDefault();modal('Add shortcut','<div class="form"><label>Name</label><input type="text" id="mn"><label>Address</label><input type="text" id="mu" placeholder="example.com"></div>',()=>{let u=$('mu').value.trim();if(!u)return;if(!/^[a-z]+:\/\//i.test(u))u='https://'+u;const L2=(S.links||RB.top.map(t=>({t:t[0],u:t[1]}))).slice();L2.push({t:$('mn').value.trim()||hostOf(u),u});S.links=L2;save();links()})}}
function modal(title,body,ok){$('mbox').innerHTML='<h3>'+esc(title)+'</h3>'+body+'<div class="form"><div class="rowb"><button id="mc">Cancel</button><button class="pri" id="mo">Save</button></div></div>';$('modal').classList.add('open');
 const close=()=>$('modal').classList.remove('open');$('mc').onclick=close;$('mo').onclick=()=>{ok();close()};const f=$('mbox').querySelector('input,textarea');if(f)f.focus();
 $('mbox').onkeydown=e=>{if(e.key==='Enter'&&e.target.tagName==='INPUT'){$('mo').click()}if(e.key==='Escape')close()}}
$('modal').onclick=e=>{if(e.target.id==='modal')$('modal').classList.remove('open')};
const WMO={0:['Clear','☀'],1:['Mostly clear','\u{1F324}'],2:['Partly cloudy','⛅'],3:['Cloudy','☁'],45:['Fog','\u{1F32B}'],48:['Fog','\u{1F32B}'],51:['Drizzle','\u{1F326}'],53:['Drizzle','\u{1F326}'],55:['Drizzle','\u{1F326}'],61:['Rain','\u{1F327}'],63:['Rain','\u{1F327}'],65:['Heavy rain','\u{1F327}'],71:['Snow','\u{1F328}'],73:['Snow','\u{1F328}'],75:['Heavy snow','❄'],80:['Showers','\u{1F326}'],81:['Showers','\u{1F327}'],82:['Storms','⛈'],95:['Thunderstorm','⛈'],96:['Thunderstorm','⛈'],99:['Thunderstorm','⛈']};
const wmo=c=>WMO[c]||['','\u{1F321}'];
const QUOTES=[['The best way to get started is to quit talking and begin doing.','Walt Disney'],['Simplicity is the ultimate sophistication.','Leonardo da Vinci'],['Stay hungry, stay foolish.','Stewart Brand'],['Whatever you are, be a good one.','Abraham Lincoln'],['Make it work, make it right, make it fast.','Kent Beck'],['It always seems impossible until it is done.','Nelson Mandela'],['Done is better than perfect.','Sheryl Sandberg'],['Talk is cheap. Show me the code.','Linus Torvalds'],['Dream big and dare to fail.','Norman Vaughan'],['Act as if what you do makes a difference. It does.','William James'],['First, solve the problem. Then, write the code.','John Johnson'],['Small steps every day.','Unknown']];
function wbody(w){const d=w.data||(w.data={});
 if(w.type==='notes')return'<textarea data-k="text" placeholder="Write something…">'+esc(d.text||'')+'</textarea>';
 if(w.type==='todo')return'<input type="text" data-add placeholder="Add a task and press Enter"><ul class="todo">'+(d.items||[]).map((t,i)=>'<li class="'+(t.d?'done':'')+'" data-i="'+i+'"><span class="ck">'+(t.d?'✓':'')+'</span><span>'+esc(t.t)+'</span><i class="ic del" data-del="'+i+'"></i></li>').join('')+'</ul>';
 if(w.type==='weather'){if(!d.lat)return'<input type="text" data-city placeholder="Type your city and press Enter">';return'<div class="wt" data-wx><span class="sym">…</span><div><div class="tmp">--°</div><div class="wd">'+esc(d.name)+'</div></div></div><div class="fc" data-fc></div>'}
 if(w.type==='calendar'){const n=new Date(),y=n.getFullYear(),m=n.getMonth(),first=(new Date(y,m,1).getDay()+6)%7,days=new Date(y,m+1,0).getDate(),prev=new Date(y,m,0).getDate();let h='<div style="font-weight:600;margin-bottom:8px">'+n.toLocaleDateString(undefined,{month:'long',year:'numeric'})+'</div><div class="cal">'+['M','T','W','T','F','S','S'].map(x=>'<div class="h">'+x+'</div>').join('');
  for(let i=0;i<first;i++)h+='<div class="d o">'+(prev-first+1+i)+'</div>';for(let i=1;i<=days;i++)h+='<div class="d'+(i===n.getDate()?' t':'')+'">'+i+'</div>';const rest=(7-(first+days)%7)%7;for(let i=1;i<=rest;i++)h+='<div class="d o">'+i+'</div>';return h+'</div>'}
 if(w.type==='countdown'){if(!d.date)return'<div class="wd">No date set yet</div><button data-edit style="margin-top:10px">Set countdown</button>';return'<div style="font-weight:600">'+esc(d.title||'Countdown')+'</div><div class="cdn" data-cd></div>'}
 if(w.type==='worldclock'){if(!d.zone)return'<div class="wd">No city chosen</div><button data-edit style="margin-top:10px">Choose city</button>';return'<div class="big2" data-wc>--:--</div><div class="wd">'+esc(d.label||d.zone)+'</div>'}
 if(w.type==='ach'){const A=RB.ach||{list:[]},dn=A.list.filter(a=>a.at).length,nx=A.list.filter(a=>!a.at).sort((p,q)=>q.have/q.goal-p.have/p.goal).slice(0,3);
   return'<a href="/achievements" style="color:inherit;text-decoration:none;display:block"><div class="achw"><b>'+dn+' / '+A.list.length+'</b><span class="wd">unlocked</span></div><div class="achb"><i style="width:'+(A.list.length?dn*100/A.list.length:0)+'%"></i></div>'+nx.map(a=>'<div class="achn"><i class="ic">'+a.icon+'</i><span>'+esc(a.name)+'</span><em>'+Math.min(a.have,a.goal).toLocaleString()+'/'+a.goal.toLocaleString()+'</em></div>').join('')+'</a>'}
 if(w.type==='quote'){const q=QUOTES[Math.floor(Date.now()/864e5)%QUOTES.length];return'<div class="quote">“'+esc(q[0])+'”</div><div class="qa">— '+esc(q[1])+'</div>'}
 if(w.type==='shield')return'<div class="big2">'+(RB.stats.on?'On':'Off')+'</div><div class="wd">uBlock Origin Lite '+esc(RB.stats.version||'')+'</div>';
 if(w.type==='embed'){if(!d.url)return'<div class="wd">Show a web page here, for example a Spotify or YouTube embed link.</div><button data-edit style="margin-top:10px">Set address</button>';return'<iframe class="wf" src="'+esc(d.url)+'" allow="autoplay; encrypted-media; clipboard-write" referrerpolicy="no-referrer"></iframe>'}
 if(w.type==='html'){if(!d.code)return'<div class="wd">Write HTML, CSS and JavaScript for your own widget.</div><button data-edit style="margin-top:10px">Write code</button>';return'<iframe class="wf" sandbox="allow-scripts" srcdoc="'+esc('<style>body{margin:0;color:#eee;font:14px Segoe UI,sans-serif;background:transparent}</style>'+d.code)+'"></iframe>'}
 return''}
const EDITABLE={countdown:1,worldclock:1,embed:1,html:1,weather:1};
function widgets(){const box=$('widgets');
 box.innerHTML=S.widgets.map(w=>{const t=WT[w.type]||['Widget',''];return'<div class="w'+(w.wide?' wide':'')+'" draggable="true" data-id="'+w.id+'"><div class="wh"><span class="tt">'+esc(w.data&&w.data.title&&w.type!=='countdown'?w.data.title:t[0])+'</span><div class="wa">'+(EDITABLE[w.type]?'<span data-a="edit" title="Edit"><i class="ic"></i></span>':'')+'<span data-a="wide" title="'+(w.wide?'Make smaller':'Make wider')+'"><i class="ic">'+(w.wide?'':'')+'</i></span><span data-a="del" title="Remove"><i class="ic"></i></span></div></div><div class="wb">'+wbody(w)+'</div></div>'}).join('');
 box.querySelectorAll('.w').forEach(el=>{const w=S.widgets.find(x=>x.id===el.dataset.id);wire(el,w)});liveTick()}
function wire(el,w){const d=w.data;
 el.querySelectorAll('[data-a]').forEach(b=>b.onclick=()=>{const a=b.dataset.a;if(a==='del'){S.widgets=S.widgets.filter(x=>x!==w);save();widgets()}if(a==='wide'){w.wide=!w.wide;save();widgets()}if(a==='edit')edit(w)});
 el.querySelectorAll('[data-edit]').forEach(b=>b.onclick=()=>edit(w));
 const ta=el.querySelector('textarea[data-k]');if(ta)ta.oninput=()=>{d.text=ta.value;save()};
 const ad=el.querySelector('[data-add]');if(ad)ad.onkeydown=e=>{if(e.key==='Enter'&&ad.value.trim()){(d.items=d.items||[]).push({t:ad.value.trim(),d:false});save();widgets();const n=$('widgets').querySelector('[data-id="'+w.id+'"] [data-add]');if(n)n.focus()}};
 el.querySelectorAll('.todo li').forEach(li=>li.onclick=e=>{const i=+li.dataset.i;if(e.target.dataset.del!=null){d.items.splice(i,1)}else d.items[i].d=!d.items[i].d;save();widgets()});
 const ci=el.querySelector('[data-city]');if(ci)ci.onkeydown=e=>{if(e.key==='Enter'&&ci.value.trim())geocode(ci.value.trim(),w)};
 if(w.type==='weather'&&d.lat)weather(el,w);
 el.addEventListener('dragstart',e=>{if(e.target.closest('textarea,input,iframe')){e.preventDefault();return}el.classList.add('dragging');e.dataTransfer.setData('text/plain',w.id)});
 el.addEventListener('dragend',()=>el.classList.remove('dragging'));
 el.addEventListener('dragover',e=>{e.preventDefault();el.classList.add('over')});el.addEventListener('dragleave',()=>el.classList.remove('over'));
 el.addEventListener('drop',e=>{e.preventDefault();el.classList.remove('over');const id=e.dataTransfer.getData('text/plain');const from=S.widgets.findIndex(x=>x.id===id),to=S.widgets.indexOf(w);if(from<0||from===to)return;const [m]=S.widgets.splice(from,1);S.widgets.splice(to,0,m);save();widgets()})}
function geocode(city,w){fetch('https://geocoding-api.open-meteo.com/v1/search?count=1&name='+encodeURIComponent(city)).then(r=>r.json()).then(j=>{const g=j.results&&j.results[0];if(!g){alert('City not found');return}
 w.data={lat:g.latitude,lon:g.longitude,name:g.name+(g.country_code?', '+g.country_code:''),unit:w.data.unit||'c'};save();widgets()}).catch(()=>{})}
function weather(el,w){const d=w.data,f=d.unit==='f';fetch('https://api.open-meteo.com/v1/forecast?latitude='+d.lat+'&longitude='+d.lon+'&current=temperature_2m,weather_code,wind_speed_10m&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=4'+(f?'&temperature_unit=fahrenheit':'')).then(r=>r.json()).then(j=>{
 const c=j.current,x=el.querySelector('[data-wx]');if(!x)return;x.querySelector('.sym').textContent=wmo(c.weather_code)[1];x.querySelector('.tmp').textContent=Math.round(c.temperature_2m)+'°';x.querySelector('.wd').textContent=d.name+' · '+wmo(c.weather_code)[0];
 const fc=el.querySelector('[data-fc]');fc.innerHTML=j.daily.time.slice(1,4).map((t,i)=>'<div>'+new Date(t).toLocaleDateString(undefined,{weekday:'short'})+'<b>'+wmo(j.daily.weather_code[i+1])[1]+'</b>'+Math.round(j.daily.temperature_2m_max[i+1])+'° <span style="opacity:.6">'+Math.round(j.daily.temperature_2m_min[i+1])+'°</span></div>').join('')}).catch(()=>{})}
function edit(w){const d=w.data;
 if(w.type==='countdown')modal('Countdown','<div class="form"><label>What is it?</label><input type="text" id="m1" value="'+esc(d.title||'')+'"><label>When</label><input type="datetime-local" id="m2" value="'+esc(d.date||'')+'"></div>',()=>{d.title=$('m1').value;d.date=$('m2').value;save();widgets()});
 if(w.type==='worldclock'){const zs=Intl.supportedValuesOf?Intl.supportedValuesOf('timeZone'):['UTC','Europe/London','America/New_York','Asia/Tokyo'];modal('World clock','<div class="form"><label>City</label><select id="m1">'+zs.map(z=>'<option'+(z===d.zone?' selected':'')+'>'+z+'</option>').join('')+'</select><label>Label</label><input type="text" id="m2" value="'+esc(d.label||'')+'"></div>',()=>{d.zone=$('m1').value;d.label=$('m2').value||d.zone.split('/').pop().replace(/_/g,' ');save();widgets()})}
 if(w.type==='embed')modal('Web embed','<div class="form"><label>Address</label><input type="text" id="m1" value="'+esc(d.url||'')+'" placeholder="https://open.spotify.com/embed/…"><label>Title</label><input type="text" id="m2" value="'+esc(d.title||'')+'"></div>',()=>{let u=$('m1').value.trim();if(u&&!/^https?:\/\//.test(u))u='https://'+u;d.url=u;d.title=$('m2').value;save();widgets()});
 if(w.type==='html')modal('Custom HTML','<div class="form"><label>Title</label><input type="text" id="m2" value="'+esc(d.title||'')+'"><label>Code (HTML, &lt;style&gt;, &lt;script&gt;)</label><textarea id="m1" rows="10" style="font-family:Consolas,monospace;font-size:12px">'+esc(d.code||'')+'</textarea></div>',()=>{d.code=$('m1').value;d.title=$('m2').value;save();widgets()});
 if(w.type==='weather')modal('Weather','<div class="form"><label>City</label><input type="text" id="m1" value="'+esc((d.name||'').split(',')[0])+'"><label>Units</label><select id="m2"><option value="c"'+(d.unit!=='f'?' selected':'')+'>Celsius</option><option value="f"'+(d.unit==='f'?' selected':'')+'>Fahrenheit</option></select></div>',()=>{d.unit=$('m2').value;const c=$('m1').value.trim();if(c)geocode(c,w);else{save();widgets()}})}
let liveT=0;function liveTick(){clearInterval(liveT);const run=()=>{document.querySelectorAll('.w').forEach(el=>{const w=S.widgets.find(x=>x.id===el.dataset.id);if(!w)return;
 const cd=el.querySelector('[data-cd]');if(cd&&w.data.date){let ms=Math.max(0,new Date(w.data.date)-new Date());const D=Math.floor(ms/864e5),H=Math.floor(ms/36e5)%24,M=Math.floor(ms/6e4)%60,Sx=Math.floor(ms/1e3)%60;cd.innerHTML=[[D,'days'],[H,'hours'],[M,'min'],[Sx,'sec']].map(p=>'<div><b>'+p[0]+'</b><span>'+p[1]+'</span></div>').join('')}
 const wc=el.querySelector('[data-wc]');if(wc&&w.data.zone){try{wc.textContent=new Date().toLocaleTimeString(undefined,{timeZone:w.data.zone,hour:'2-digit',minute:'2-digit',hour12:!S.h24})}catch(e){}}})};run();liveT=setInterval(run,1000)}
let tab='bg';
function drawer(){const c=$('dc');let h='';
 if(tab==='bg'){h='<div class="sec">Plain</div><div class="grid"><div class="pv'+(S.bg.type==='theme'?' on':'')+'" data-plain style="background:var(--bg);border-color:'+(S.bg.type==='theme'?'var(--acc)':'var(--line)')+'" title="Theme colour"></div></div><div class="sec">Gradients</div><div class="grid">'+Object.keys(GRAD).map(k=>'<div class="pv'+(S.bg.type==='gradient'&&S.bg.value===k?' on':'')+'" data-g="'+k+'" title="'+k+'" style="background:'+GRAD[k]+'"></div>').join('')+'</div>'+
   '<div class="sec">Live</div><div class="grid">'+Object.keys(LIVE).map(k=>'<div class="pv lvp'+(S.bg.type==='live'&&S.bg.value===k?' on':'')+'" data-lv="'+k+'" style="background:'+LIVE[k]+'">'+k+'</div>').join('')+'</div>'+
  '<div class="sec">Photo</div><div class="grid" style="grid-template-columns:1fr 1fr"><div class="pv'+(S.bg.type==='daily'?' on':'')+'" data-daily style="background:url(/daily.jpg?d='+RB.today+') center/cover,'+GRAD.night+';display:flex;align-items:flex-end;padding:6px;font-size:11px;color:#fff">Daily photo</div><div class="pv'+(S.bg.type==='image'?' on':'')+'" data-up style="background:'+(S.bg.type==='image'?'url(/bg.jpg?v='+S.bg.v+') center/cover':'var(--sh)')+';display:flex;align-items:center;justify-content:center;font-size:12px">'+(S.bg.type==='image'?'':'Upload image')+'</div></div>'+
  (S.bg.type==='image'?'<button data-up style="margin-top:8px;width:100%;justify-content:center">Choose another image</button><div class="sec">'+zoomLabel(S.bg)+'</div><input class="rng" type="range" min="100" max="300" step="5" value="'+(S.bg.zoom||100)+'" data-r="zoom"><button data-fit style="margin-top:8px;width:100%;justify-content:center"'+(S.bg.zoom?'':' disabled')+'>Fit whole image</button>':'')+
  '<div class="sec">Solid colour</div><div class="grid" style="grid-template-columns:repeat(8,1fr)">'+COLORS.map(k=>'<div class="cs'+(S.bg.type==='color'&&S.bg.value===k?' on':'')+'" data-c="'+k+'" style="background:'+k+'"></div>').join('')+'</div>'+
  '<div class="sec">Darken '+S.bg.dim+'%</div><input class="rng" type="range" min="0" max="80" value="'+S.bg.dim+'" data-r="dim"><div class="sec">Blur '+S.bg.blur+'px</div><input class="rng" type="range" min="0" max="30" value="'+S.bg.blur+'" data-r="blur">'}
 else if(tab==='wd'){h='<div class="wl">'+Object.keys(WT).map(k=>'<div><i class="ic">'+WT[k][1]+'</i><span><b>'+WT[k][0]+'</b><small>'+WT[k][2]+'</small></span><button data-add="'+k+'">Add</button></div>').join('')+'</div>'}
 else{const o=(k,l)=>'<div class="opt"><span>'+l+'</span><div class="sw'+(S[k]?' on':'')+'" data-o="'+k+'"></div></div>';
  h='<div class="sec">Show</div>'+o('seasonal','Seasonal decorations')+o('showLogo','Logo')+o('showRecent','Jump back in')+o('showStatus','Privacy status')+o('showClock','Clock')+o('h24','24-hour clock')+o('showGreeting','Greeting and date')+o('showSearch','Search box')+o('showLinks','Shortcuts')+
  '<div class="sec">Your name</div><input type="text" id="nm" value="'+esc(S.name)+'" placeholder="Shown in the greeting" style="width:100%">'+
  '<div class="sec">More</div><button id="rs" style="width:100%;justify-content:center">Reset shortcuts to most visited</button><button id="rall" class="danger" style="width:100%;justify-content:center;margin-top:8px">Reset new tab page</button><button id="st" style="width:100%;justify-content:center;margin-top:8px">Browser settings and themes</button>'}
 c.innerHTML=h;
 c.querySelectorAll('[data-plain]').forEach(e=>e.onclick=()=>{S.bg.type='theme';upd()});
 c.querySelectorAll('[data-g]').forEach(e=>e.onclick=()=>{S.bg.type='gradient';S.bg.value=e.dataset.g;upd()});
  c.querySelectorAll('[data-lv]').forEach(e=>e.onclick=()=>{S.bg.type='live';S.bg.value=e.dataset.lv;upd()});
 c.querySelectorAll('[data-c]').forEach(e=>e.onclick=()=>{S.bg.type='color';S.bg.value=e.dataset.c;upd()});
 c.querySelectorAll('[data-daily]').forEach(e=>e.onclick=()=>{S.bg.type='daily';send('rb:daily');upd()});
 c.querySelectorAll('[data-up]').forEach(e=>e.onclick=()=>$('file').click());
 c.querySelectorAll('[data-r]').forEach(e=>e.oninput=()=>{S.bg[e.dataset.r]=+e.value;applyBg();save();e.previousElementSibling.textContent=(e.dataset.r==='dim'?'Darken '+e.value+'%':e.dataset.r==='zoom'?zoomLabel(S.bg):'Blur '+e.value+'px');const ft=c.querySelector('[data-fit]');if(ft)ft.disabled=!S.bg.zoom});
  c.querySelectorAll('[data-fit]').forEach(e=>e.onclick=()=>{S.bg.zoom=0;upd()});
 c.querySelectorAll('[data-add]').forEach(e=>e.onclick=()=>{S.widgets.push({id:'w'+Date.now(),type:e.dataset.add,wide:e.dataset.add==='embed'||e.dataset.add==='html',data:e.dataset.add==='todo'?{items:[]}:{}});save();widgets();e.textContent='Added';setTimeout(()=>e.textContent='Add',1200)});
 c.querySelectorAll('[data-o]').forEach(e=>e.onclick=()=>{S[e.dataset.o]=!S[e.dataset.o];save();layout();tick();liveTick();drawer()});
 const nm=$('nm');if(nm)nm.oninput=()=>{S.name=nm.value.trim();save();tick()};
 const rs=$('rs');if(rs)rs.onclick=()=>{S.links=null;save();links()};
 const ra=$('rall');if(ra)ra.onclick=()=>{if(confirm('Reset background, widgets and shortcuts?')){S=JSON.parse(JSON.stringify(DEF));save();applyBg();layout();links();widgets();drawer()}};
 const st=$('st');if(st)st.onclick=()=>location.href='/settings'}
function upd(){save();applyBg();drawer()}
$('file').onchange=()=>{const f=$('file').files[0];if(!f)return;const img=new Image();img.onload=()=>{const k=Math.min(1,2560/Math.max(img.width,img.height));const cv=document.createElement('canvas');cv.width=Math.round(img.width*k);cv.height=Math.round(img.height*k);cv.getContext('2d').drawImage(img,0,0,cv.width,cv.height);
 const data=cv.toDataURL('image/jpeg',0.88).split(',')[1];send('rb:bg:'+data);URL.revokeObjectURL(img.src);setTimeout(()=>{S.bg.type='image';S.bg.v=Date.now();S.bg.w=cv.width;S.bg.h=cv.height;S.bg.zoom=0;upd()},300)};img.src=URL.createObjectURL(f);$('file').value=''};
document.querySelectorAll('.dt div').forEach(d=>d.onclick=()=>{tab=d.dataset.t;document.querySelectorAll('.dt div').forEach(x=>x.classList.toggle('on',x===d));drawer()});
$('cust').onclick=()=>{$('drawer').classList.add('open');drawer()};$('dx').onclick=()=>$('drawer').classList.remove('open');
window.addEventListener('message',()=>{});
function season(d){const m=d.getMonth()+1,day=d.getDate(),y=d.getFullYear();
 const a=y%19,b=Math.floor(y/100),c=y%100,dd=Math.floor(b/4),e=b%4,f=Math.floor((b+8)/25),g=Math.floor((b-f+1)/3),h=(19*a+b-dd-g+15)%30,i=Math.floor(c/4),k=c%4,l=(32+2*e+2*i-h-k)%7,mm=Math.floor((a+11*h+22*l)/451),em=Math.floor((h+l-7*mm+114)/31),ed=((h+l-7*mm+114)%31)+1;
 const easter=new Date(y,em-1,ed),diff=Math.round((new Date(y,m-1,day)-easter)/864e5);
 if((m===12&&day>=27)||(m===1&&day<=2))return{id:'newyear',text:'Happy New Year',lights:['#ffd567','#fff3c4','#ffb84d'],fx:'sparkle'};
 if(m===12)return{id:'xmas',text:day===25?'Happy Christmas':(day===24?'Happy Christmas Eve':'Happy Christmas'),lights:['#ff4b5c','#ffd567','#54ffbd','#00acff','#c69cff'],fx:'snow'};
 if(m===2&&day===14)return{id:'val',text:'Happy Valentine\u2019s Day',lights:['#ff6a9a','#ff9ec0','#ffd0e0'],fx:'hearts'};
 if(diff>=-2&&diff<=1)return{id:'easter',text:'Happy Easter',lights:['#ffe58a','#b6f2c8','#c9b8ff','#ffc2d9'],fx:'petals'};
 if(m===10&&day>=24)return{id:'hw',text:'Happy Halloween',lights:['#ff8c1a','#a970ff','#ffb347'],fx:'leaves'};
 if(m===11&&day===5)return{id:'bonfire',text:'Bonfire Night',lights:null,fx:'sparkle'};
 if(m===1&&day>=3&&m<=2)return{id:'winter',text:'',lights:null,fx:'snow'};
 if(m>=9&&m<=11)return{id:'autumn',text:'',lights:null,fx:'leaves'};
 if(m>=3&&m<=5)return{id:'spring',text:'',lights:null,fx:'petals'};
 return{id:'none',text:'',lights:null,fx:null}}
let fxRun=0,fxGen=0;
function extras(){const s=season(new Date()),on=S.seasonal!==false;
 
 const L=$('lights');L.classList.toggle('on',on&&!!s.lights);if(on&&s.lights)hang(s.lights);
 fxGen++;clearTimeout(fxRun);const cv=$('fx');cv.getContext('2d').clearRect(0,0,cv.width,cv.height);if(on&&s.fx&&!matchMedia('(prefers-reduced-motion: reduce)').matches)particles(s.fx);
 const R=$('recent');R.classList.toggle('on',!!S.showRecent&&RB.recent&&RB.recent.length>0);
 if(S.showRecent&&RB.recent)R.innerHTML='<div class="h">Jump back in</div>'+RB.recent.map(r=>'<a class="rc" href="'+esc(r[1])+'" title="'+esc(r[0])+'"><img src="/fav/'+esc(r[2])+'" data-alt="'+esc(r[3]||('https://'+r[2]+'/favicon.ico'))+'"><div><b>'+esc(r[0])+'</b><small>'+esc(r[2])+'</small></div></a>').join('');
 R.querySelectorAll('img').forEach(i=>i.onerror=()=>{const h=i.closest('.rc').querySelector('small').textContent;if(i.dataset.alt){const a=i.dataset.alt;i.dataset.alt='';i.src=a;return}const s=document.createElement('span');s.className='rl';s.textContent=(h.replace(/^www\./,'')[0]||'?').toUpperCase();i.replaceWith(s)});
 const st=$('status');st.style.display=S.showStatus?'':'none';
 const ab=RB.stats.on,v=RB.vpn||{};const vOn=v.mode!=='off'&&v.state==='on';
 st.innerHTML='<span class="st '+(ab?'good':'bad')+'"><i class="ic">\uEA18</i>'+(ab?'Ads and trackers blocked':'Ad blocker off')+'</span>'+
  '<span class="st '+(vOn?'good':(v.mode==='off'?'':'bad'))+'"><i class="ic">'+(vOn?'\uE72E':'\uE785')+'</i>'+(v.mode==='off'?'VPN off':vOn?'VPN on \u00b7 '+esc(v.cc):'VPN connecting')+'</span>'}
function hang(colors){const L=$('lights'),w=innerWidth,seg=Math.max(160,Math.round(w/Math.round(w/220))),sag=20;let path='',bulbs='';
 for(let x=0;x<w;x+=seg){path+='M'+x+' 6 Q'+(x+seg/2)+' '+(6+sag*2)+' '+(x+seg)+' 6 '}
 let n=0;for(let x=18;x<w;x+=34){const t=(x%seg)/seg,y=6+sag*2*2*t*(1-t)+1,c=colors[n%colors.length];
  bulbs+='<span class="bulb" style="left:'+(x-4)+'px;top:'+(y+2)+'px;background:'+c+';color:'+c+'"></span>';n++}
 L.innerHTML='<svg><path d="'+path+'" fill="none" stroke="#3a3a40" stroke-width="1.6"/></svg>'+bulbs;
 if(!window.blinkT)window.blinkT=setInterval(()=>{if(document.hidden)return;const bs=L.querySelectorAll('.bulb');bs.forEach(b=>b.classList.toggle('lo',Math.random()<.3))},1100)}
function particles(kind){const cv=$('fx'),ctx=cv.getContext('2d');let W,H;const fit=()=>{W=cv.width=innerWidth;H=cv.height=innerHeight};fit();addEventListener('resize',fit);
 const N=kind==='snow'?70:kind==='sparkle'?40:22,P=[];
 const cols={leaves:['#d9822b','#c0392b','#e0a33a','#8e5b2a'],petals:['#ffc2d9','#ffe0ec','#fff'],hearts:['#ff6a9a','#ff9ec0'],sparkle:['#ffd567','#fff3c4','#ffffff']}[kind]||['#ffffff'];
 for(let i=0;i<N;i++)P.push({x:Math.random()*W,y:Math.random()*H,r:kind==='snow'?1+Math.random()*2.2:3+Math.random()*4,s:0.25+Math.random()*0.7,d:Math.random()*6.28,c:cols[i%cols.length],a:Math.random()*6.28});
 const gen=++fxGen;const step=()=>{if(gen!==fxGen)return;fxRun=setTimeout(()=>requestAnimationFrame(step),50);if(document.hidden)return;ctx.clearRect(0,0,W,H);
  for(const p of P){p.y+=p.s*1.6;p.d+=0.016;p.a+=0.032;p.x+=Math.sin(p.d)*0.64;if(p.y>H+10){p.y=-10;p.x=Math.random()*W}
   ctx.globalAlpha=kind==='snow'?0.55:kind==='sparkle'?0.4+0.4*Math.sin(p.a*3):0.7;ctx.fillStyle=p.c;ctx.beginPath();
   if(kind==='hearts'){ctx.font=(p.r*3)+'px serif';ctx.fillText('\u2665',p.x,p.y)}
   else if(kind==='leaves'||kind==='petals'){ctx.ellipse(p.x,p.y,p.r,p.r*0.55,p.a,0,6.28);ctx.fill()}
   else{ctx.arc(p.x,p.y,kind==='sparkle'?p.r*0.35:p.r,0,6.28);ctx.fill()}}};
 step()}
addEventListener('resize',()=>{if($('lights').classList.contains('on'))hang(season(new Date()).lights)});
applyBg();layout();tick();links();widgets();
if(RB.wrapped&&!RB.private){$('wrp').innerHTML='<a class="wrp" href="/wrapped"><i class="ic">\uE734</i>Your '+RB.wrapped+' Brust Wrapped is ready<span id="wx" title="Hide"><i class="ic">\uE711</i></span></a>';$('wx').onclick=e=>{e.preventDefault();e.stopPropagation();send('rb:wrappedseen');$('wrp').innerHTML=''}}
if(location.hash==='#customize'){$('drawer').classList.add('open');drawer()}
setTimeout(()=>{if(S.showSearch)$('q').focus()},30);
</script></body></html>"###;

pub const SETTINGS: &str = r###"<!doctype html><html><head><meta charset="utf-8"><title>Settings</title><style>
:root{%THEME%}
%BASE%
body{display:flex;min-height:100vh}
nav{width:250px;flex:none;padding:28px 12px;position:sticky;top:0;height:100vh;overflow-y:auto}
nav .lg{display:flex;align-items:center;gap:11px;font-size:18px;font-weight:600;padding:0 12px 24px}
nav .lg img{width:30px;height:30px}
nav a{display:flex;align-items:center;gap:13px;height:40px;padding:0 12px;border-radius:6px;color:var(--fg);font-size:14px;position:relative}
nav a:hover{background:var(--sh)}
nav a.on{color:var(--acc)}
nav a.on::before{content:"";position:absolute;left:0;top:10px;bottom:10px;width:3px;border-radius:2px;background:var(--acc)}
nav a .ic{width:18px;font-size:15px;opacity:.85}
nav hr{border:none;border-top:1px solid var(--line);margin:12px 8px}
main{flex:1;min-width:0;display:flex;justify-content:center;padding:28px 40px 120px}
.col{width:100%;max-width:760px}
.top{display:flex;align-items:center;gap:16px;margin-bottom:8px}
.top h1{flex:1;font-size:24px;font-weight:600}
#q{width:260px;height:34px;border-radius:6px;border:1px solid var(--line);background:var(--field);color:var(--fg);padding:0 12px 0 34px;font:13.5px var(--uif,"Segoe UI",sans-serif);outline:none}
#q:focus{outline:2px solid var(--acc);outline-offset:-1px;border-color:transparent}
.qw{position:relative}
.qw .ic{position:absolute;left:11px;top:50%;transform:translateY(-50%);font-size:12px;color:var(--dim)}
section{padding-top:22px;scroll-margin-top:10px}
section h2{font-size:17px;font-weight:600;margin-bottom:4px}
section>p{color:var(--dim);font-size:13px;margin-bottom:12px}
.card{border:1px solid var(--line);border-radius:8px;background:var(--tab)}
.r{display:flex;align-items:center;gap:18px;min-height:56px;padding:11px 16px;border-top:1px solid var(--line)}
.r:first-child{border-top:none}
.r .t{flex:1;min-width:0}
.r .t b{display:block;font-weight:500;font-size:14px}
.r .t small{display:block;color:var(--dim);font-size:12.5px;margin-top:2px;line-height:1.45}
.r.hide,section.hide{display:none}
.sub{font-size:12px;font-weight:600;color:var(--dim);text-transform:uppercase;letter-spacing:.5px;margin:18px 2px 8px}
.themes{display:grid;grid-template-columns:repeat(auto-fill,minmax(128px,1fr));gap:10px;padding:14px 16px}
.th{border-radius:8px;border:2px solid transparent;outline:1px solid var(--line);overflow:hidden;cursor:default}
.th:hover{outline-color:var(--dim)}
.th.on{border-color:var(--acc);outline-color:transparent}
.th .pvw{height:54px;display:flex;flex-direction:column;gap:5px;padding:7px}
.th .pvw i{height:9px;width:55%;border-radius:3px;display:block}
.th .pvw span{flex:1;border-radius:4px}
.th .n{padding:6px 9px;font-size:12px}
.sw8{display:flex;gap:9px;align-items:center;flex-wrap:wrap}
.c{width:24px;height:24px;border-radius:50%;cursor:default;box-shadow:inset 0 0 0 1px #0003}
.c.on{box-shadow:0 0 0 2px var(--tab),0 0 0 4px var(--fg)}
input[type=color]{width:30px;height:30px;border:none;background:none;padding:0}
.pill{display:inline-flex;align-items:center;height:22px;padding:0 9px;border-radius:11px;background:var(--sh);font-size:11.5px;color:var(--dim);margin-left:8px;vertical-align:1px;font-weight:500}
.pill.ok{color:#3fb950;background:#3fb95020}
.pill.warn{color:#d29922;background:#d2992220}
.keys{display:grid;grid-template-columns:1fr auto;gap:0}
.keys div{padding:9px 16px;border-top:1px solid var(--line);font-size:13px}
.keys div:nth-child(-n+2){border-top:none}
.keys kbd{font:12px var(--uif,"Segoe UI",sans-serif);background:var(--sh);border:1px solid var(--line);border-bottom-width:2px;border-radius:4px;padding:1px 6px;margin-left:3px}
#restart{position:fixed;left:50%;bottom:22px;transform:translateX(-50%) translateY(140px);background:var(--tab);border:1px solid var(--line);border-radius:8px;padding:9px 9px 9px 16px;display:flex;align-items:center;gap:16px;box-shadow:0 10px 36px #0007;transition:transform .2s}
#restart.show{transform:translateX(-50%)}
.about{display:flex;align-items:center;gap:16px;padding:18px 16px}
.about img{width:56px;height:56px}
#none{display:none;color:var(--dim);padding:40px 0;text-align:center} .inotes{margin:8px 0 0 16px;padding:0;font-size:12px;color:var(--dim);line-height:1.5} .inotes li{margin-top:3px}
</style></head><body>
<nav><div class="lg"><img src="%LOGO%">Brust</div>
<a href="#general"><i class="ic">&#xE713;</i>General</a>
<a href="#look"><i class="ic">&#xE790;</i>Look and feel</a>
<a href="#search"><i class="ic">&#xE721;</i>Search</a>
<a href="#privacy"><i class="ic">&#xE72E;</i>Privacy &amp; security</a>
<a href="#perms"><i class="ic">&#xE8D7;</i>Site permissions</a> <a href="#adblock"><i class="ic">&#xEA18;</i>Ad blocker</a>
<a href="#extensions"><i class="ic">&#xEA86;</i>Extensions</a>
<a href="#vpn"><i class="ic">&#xE774;</i>VPN &amp; proxy</a>
<a href="#discord"><i class="ic">&#xE8BD;</i>Discord status</a>
<a href="#import"><i class="ic">&#xE896;</i>Import</a>
<a href="#keys"><i class="ic">&#xE765;</i>Shortcuts</a>
<a href="#about"><i class="ic">&#xE946;</i>About</a>
<hr><a href="/achievements"><i class="ic">&#xE734;</i>Achievements</a><a href="/newtab#customize"><i class="ic">&#xE771;</i>Customize new tab</a><a href="/history"><i class="ic">&#xE81C;</i>History</a><a href="/bookmarks"><i class="ic">&#xE735;</i>Bookmarks</a></nav>
<main><div class="col"><div class="top"><h1>Settings</h1><div class="qw"><i class="ic">&#xE721;</i><input id="q" placeholder="Find in settings" spellcheck="false"></div></div><div id="m"></div><div id="none">Nothing matches that.</div></div></main>
<div id="restart"><span>Restart Brust to apply this. Your tabs come back.</span><button class="pri" id="rbtn">Restart now</button></div>
<script>
const RB=%DATA%;
const send=m=>window.ipc.postMessage(m),$=i=>document.getElementById(i);
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
const C=RB.cfg;
function set(k,v,restart){C[k]=v;send('rb:set:'+k+':'+JSON.stringify(v));if(restart)$('restart').classList.add('show');render()}
const sw=(k,restart)=>'<div class="sw'+(C[k]?' on':'')+'" data-sw="'+k+'"'+(restart?' data-rs="1"':'')+'></div>';
const row=(t,s,ctl)=>'<div class="r"><div class="t"><b>'+t+'</b>'+(s?'<small>'+s+'</small>':'')+'</div>'+ctl+'</div>';
const sel=(k,opts,restart)=>'<select data-sel="'+k+'"'+(restart?' data-rs="1"':'')+'>'+opts.map(o=>'<option value="'+o[0]+'"'+(C[k]===o[0]?' selected':'')+'>'+o[1]+'</option>').join('')+'</select>';
const sec=(id,title,desc,body)=>'<section id="'+id+'"><h2>'+title+'</h2>'+(desc?'<p>'+desc+'</p>':'')+body+'</section>';
const ACC=['#d4d4d8','#00acff','#b7410e','#f26d3d','#ff5a6a','#f5b82e','#34c77b','#22b8cf','#4d8bff','#7c5cff','#d45cff','#ff5ca8','#a0a0a8'];
const LOGO=[['#ffffff','White'],['#111111','Black'],['#b7410e','Rust'],['#8b5a2b','Brown'],['#c0c0c8','Silver'],['#e0b84a','Gold']];
function render(){let h='';
 h+=sec('general','General','',
  '<div class="card">'+row('When Brust starts','',sel('startup',[['restore','Reopen your tabs'],['newtab','Open a new tab']]))+
  row('Default browser','Open links from other apps in Brust','<button data-act="default">Make default</button>')+
  row('Downloads','See and open downloaded files','<button data-act="downloads">Show downloads</button>')+
  row('Bookmarks bar','Show your bookmarks under the address bar (Ctrl+Shift+B)',sw('bookmarksBar'))+
  row('Memory saver','Unloads tabs you have not used for 20 minutes to free memory. They reload when you click them. Private tabs and tabs playing sound are never unloaded.',sw('memorySaver'))+
  row('Achievement pop-ups','Show a message when you unlock an achievement','<a class="btn" href="/achievements">View all</a> '+sw('achievements'))+'</div>');
 h+=sec('look','Look and feel','Pick a theme, an accent colour and the colour of the Brust logo.',
  '<div class="card"><div class="themes">'+RB.themes.map(x=>'<div class="th'+(C.theme===x.id?' on':'')+'" data-th="'+x.id+'"><div class="pvw" style="background:'+x.bg+'"><i style="background:'+x.tab+'"></i><span style="background:'+x.tab+'"></span></div><div class="n" style="background:'+x.tab+';color:'+x.fg+'">'+x.name+'</div></div>').join('')+'</div>'+
  row('Accent colour','Used for highlights, switches and the focused address bar','<div class="sw8">'+ACC.map(a=>'<div class="c'+(C.accent===a?' on':'')+'" data-acc="'+a+'" style="background:'+a+'"></div>').join('')+'<input type="color" id="cacc" value="'+esc(C.accent)+'" title="Custom colour"></div>')+
  row('Logo colour','The gear logo on the new tab and settings pages','<div class="sw8">'+LOGO.map(a=>'<div class="c'+((C.logoColor||'#ffffff').toLowerCase()===a[0]?' on':'')+'" data-logo="'+a[0]+'" title="'+a[1]+'" style="background:'+a[0]+'"></div>').join('')+'<input type="color" id="clogo" value="'+esc(C.logoColor||'#ffffff')+'" title="Custom colour"></div>')+
  row('Dark mode for every website','Forces a dark look on sites that only have a light theme',sw('forceDark',1))+
  row('New tab page','Background, live wallpapers, shortcuts, clock and seasonal decorations','<a class="btn" href="/newtab#customize">Customize</a>')+'</div>'+
  '<div class="sub">Font and cursor</div><div class="card">'+
  row('Browser font','Used for tabs, menus and Brust pages','<select id="uif"><option value="">Default (Segoe UI)</option>'+(RB.imported.length?'<optgroup label="Imported">'+RB.imported.map(f=>'<option'+(C.uiFont===f?' selected':'')+'>'+esc(f)+'</option>').join('')+'</optgroup>':'')+'<optgroup label="On this PC">'+RB.fonts.map(f=>'<option'+(C.uiFont===f?' selected':'')+'>'+esc(f)+'</option>').join('')+'</optgroup></select>')+
  row('Use it on websites too','Replaces the fonts websites pick. Icons and code keep their own font.',sw('pageFont'))+
  row('Import a font','A .ttf, .otf, .woff or .woff2 file. It is kept in Brust, not installed in Windows.'+(RB.imported.length?'<br>Imported: '+RB.imported.map(f=>esc(f)+' <a href="#" data-fdel="'+esc(f)+'">remove</a>').join(', '):''),'<button id="fimp">Choose file</button><input type="file" id="ffile" accept=".ttf,.otf,.woff,.woff2" hidden>')+
  row('Cursor','Shown on websites and in Brust',sel('cursor',[['default','Windows default'],['dot','Dot'],['ring','Ring'],['arrow','Accent arrow'],['mac','Black arrow'],['cross','Crosshair']].concat(RB.hasCursor?[['custom','Your image']]:[]))+' <button id="cimp">Use an image</button><input type="file" id="cfile" accept=".png" hidden>')+'</div>');
 h+=sec('search','Search','Used by the address bar and the new tab page. You can also pick a different engine for one search from the suggestions list.',
  '<div class="card">'+row('Search engine','',sel('search',RB.engines))+
  row('Browser identity','Which browser websites think you are using. Pages always run on the Chromium engine.',sel('identity',[['default','Edge (default)'],['chrome','Chrome'],['firefox','Firefox'],['safari','Safari'],['mobile','Phone']]))+'</div>');
 h+=sec('privacy','Privacy &amp; security','Most of these match what LibreWolf does out of the box.',
  '<div class="sub">Tracking</div><div class="card">'+row('Tracking prevention','Strict blocks the most trackers but can break a few sites.',sel('tracking',[['basic','Basic'],['balanced','Balanced'],['strict','Strict']]))+
  row('Remove tracking from links','Strips utm_, fbclid, gclid and similar tags from addresses before they load',sw('stripTracking'))+
  row('Tell sites not to sell or share my data','Sends Global Privacy Control and Do Not Track',sw('gpc',1))+
  row('Block third-party cookies','Stops sites you are not on from setting cookies. Some sign-in buttons and embeds may stop working.',sw('block3p',1))+
  row('Cookie banners','Answers cookie pop-ups for you so they stop getting in the way',sel('cookieBanners',[['off','Leave them alone'],['reject','Reject automatically'],['accept','Accept automatically']]))+
  row('Resist fingerprinting','Adds noise to canvas, audio and graphics readouts so sites cannot recognise your PC. Can break a few sites.',sw('fingerprint',1))+
  row('Block Microsoft telemetry','Stops the Chromium engine from sending usage data, experiment pings and background requests to Microsoft',sw('blockTelemetry',1))+'</div>'+
  '<div class="sub">Security</div><div class="card">'+row('HTTPS-only mode','Always uses the secure version of a site. Local network addresses are left alone.',sw('httpsOnly'))+
  row('Stop WebRTC leaking your IP','Video-call features cannot reveal your local or real address',sw('webrtc',1))+
  row('Warn about fake lookalike sites','Stops you on addresses like paypa1.com or discord-nitro-gift.com before they load',sw('lookalike'))+
  row('Clipboard guard','Stops pages from swapping what you copy, a trick used to steal crypto payments',sw('clipGuard'))+
  row('Warn about leaked passwords','When you sign in, checks the password against known data breaches. Only the first 5 characters of a scrambled copy leave your PC.',sw('breachCheck'))+
  row('Check a password','Nothing is saved or sent in full','<input type="password" id="pwi" placeholder="Password" style="width:190px"> <button id="pwb">Check</button>')+'<div class="r" id="pwr" style="display:none"></div>'+
  row('Warn about dangerous sites and downloads','Microsoft SmartScreen checks pages and files against known scams and malware. It sends the addresses you visit to Microsoft, so it is off by default, as in LibreWolf.',sw('smartscreen',1))+'</div>'+
  '<div class="sub">When Brust closes</div><div class="card">'+row('Delete cookies and site data','You will be signed out of websites every time',sw('clearOnExit'))+
  row('Delete history','',sw('historyOnExit'))+
  row('Forget these sites when their tabs close','Their cookies and site data are deleted, so you are signed out next time. You can also use the shield in the toolbar.'+((C.forgetSites||[]).length?'<br>'+(C.forgetSites||[]).map(s=>'<span class="pill">'+esc(s)+' <a href="#" data-fgt="'+esc(s)+'" style="margin-left:6px">&#x2715;</a></span>').join(' '):''),'<input type="text" id="fgi" placeholder="example.com" style="width:170px"> <button id="fgb">Add</button>')+
  row('Clear browsing data now','Cookies, cache, site data and history','<button class="danger" data-act="cleardata">Clear…</button>')+'</div>');
 const PK=RB.permKinds||[],PD=C.permDefaults||{},PS=C.perms||{},PO=Object.keys(PS).sort();
 h+=sec('perms','Site permissions','Sites have to ask before they use your location, camera, microphone, notifications and more. A Permission button appears in the address bar when a site is asking.',
  '<div class="sub">When a site asks</div><div class="card">'+PK.map(k=>row('<i class="ic" style="margin-right:9px;font-weight:normal">'+k[2]+'</i>'+esc(k[1]),'','<select data-pdef="'+k[0]+'">'+[['ask','Ask me'],['allow','Allow'],['block','Block']].map(o=>'<option value="'+o[0]+'"'+((PD[k[0]]||k[3])===o[0]?' selected':'')+'>'+o[1]+'</option>').join('')+'</select>')).join('')+'</div>'+
  '<div class="sub">Sites</div><div class="card">'+(PO.length?PO.map(o=>row(esc(o.replace(/^https:\/\//,'')),Object.keys(PS[o]).map(k=>'<span class="pill" style="margin:3px 4px 0 0">'+esc(((PK.find(x=>x[0]===k)||[k,k])[1]))+' <select data-pset="'+esc(o)+'|'+k+'" style="margin-left:4px"><option value="allow"'+(PS[o][k]==='allow'?' selected':'')+'>Allowed</option><option value="block"'+(PS[o][k]==='block'?' selected':'')+'>Blocked</option><option value="">Forget</option></select></span>').join(''),'<button data-pclr="'+esc(o)+'">Forget site</button>')).join(''):row('No sites yet','When you answer a site, it shows up here so you can change your mind.',''))+'</div>');
 const st=RB.blocker;
 h+=sec('adblock','Ad blocker','Built on uBlock Origin Lite'+(st.version?' '+esc(st.version):'')+'. Filter lists update every week.',
  '<div class="card">'+row('Block ads and trackers','',sw('adblock'))+
  row('Hide empty ad boxes','Removes the blank spaces left where ads were',sw('cosmetic'))+row('Skip YouTube ads','Skips and hides video ads on YouTube',sw('youtube'))+
  row('Filter lists and trusted sites','Turn on extra lists or let a site through',(st.ready?'<button data-act="ubdash">Open</button> ':'')+'<button data-act="listupdate">Update now</button>')+'</div>');
 h+=sec('extensions','Extensions','Get extensions from the Chrome Web Store. Open an extension there and press the Add to Brust button in the corner.',
  '<div class="card">'+row('Get extensions','Bitwarden, Dark Reader, SponsorBlock and thousands more','<button class="pri" data-act="webstore">Open Chrome Web Store</button>')+
  row('Install from a file','A .crx or .zip extension package','<button id="ximp">Choose file</button><input type="file" id="xfile" accept=".crx,.zip" hidden>')+'</div>'+
  '<div class="sub">Installed</div><div class="card" id="extl">'+(RB.exts?(RB.exts.length?RB.exts.map(x=>row(esc(x.name),'',(x.popup?'<button data-xo="'+x.id+':'+esc(x.popup)+'">Open</button> ':'')+(x.options?'<button data-xo="'+x.id+':'+esc(x.options)+'">Options</button> ':'')+'<button class="danger" data-xr="'+x.id+'">Remove</button> <div class="sw'+(x.on?' on':'')+'" data-xs="'+x.id+'"></div>')).join(''):row('No extensions yet','The built-in ad blocker has its own section above','')):row('Loading…','',''))+'</div>');
 const v=RB.vpn;const vs=C.vpn==='off'?'':v.state==='on'?'<span class="pill ok">Connected</span>':v.state==='error'?'<span class="pill warn">'+esc(v.msg)+'</span>':'<span class="pill">'+(v.state==='installing'?esc(v.msg):'Connecting '+v.pct+'%')+'</span>';
 h+=sec('vpn','VPN &amp; proxy','The built-in VPN runs over Tor, so it is free and you can pick a country. It is slower than a paid VPN.',
  '<div class="card">'+row('VPN'+vs,'',sel('vpn',[['off','Off'],['tor','Built-in VPN'],['proxy','Your own proxy']],1))+
  (C.vpn==='tor'?row('Country','Where websites see you. You can also change it from the lock in the toolbar.',sel('country',RB.countries.map(c=>[c[0],c[1]]))):'')+
  (C.vpn==='proxy'?row('Proxy address','For example socks5://127.0.0.1:1080 or http://host:8080','<input type="text" id="px" value="'+esc(C.proxy)+'" style="width:260px">'):'')+
  row('Check for leaks','Opens a page that shows the IP, DNS and WebRTC details websites can see','<a class="btn" target="_blank" href="https://browserleaks.com/ip">Test now</a>')+'</div>');
 h+=sec('discord','Discord status','Shows that you are using Brust on your Discord profile, like a game. The Discord app must be open on this PC.',
  '<div class="card">'+row('Show Brust on Discord','',sw('discordRpc'))+
  row('Application ID','Discord needs an app for the name it shows. Make one called Brust (free, 1 minute), copy its Application ID and paste it here. Upload the Brust logo as an art asset named brust to show the logo.','<input type="text" id="dci" value="'+esc(C.discordId||'')+'" placeholder="123456789012345678" style="width:190px"> <button data-act="discordportal">Make one</button>')+
  row('What it says','The first line under Brust','<input type="text" id="dct" value="'+esc(C.discordText||'Browsing with Brust')+'" maxlength="100" style="width:260px">')+
  row('Second line','Private tabs never show the site',sel('discordState',[['none','Nothing'],['site','The site you are on'],['tabs','How many tabs are open']]))+'</div>');
 const li=RB.lastImport;const last=li?'Last import from '+esc(li.source)+': '+li.cookies+' sign-in cookie'+(li.cookies===1?'':'s')+', '+li.history+' history entries, '+(li.bookmarks||0)+' new bookmarks':'Brings over sign-ins, history and bookmarks from LibreWolf, Firefox, Chrome, Edge, Brave, Vivaldi, Opera and more.';
 const lin=li?[].concat(li.error?['<b>Problem:</b> '+esc(li.error)]:[],li.failed?[li.failed+' cookie'+(li.failed===1?'':'s')+' were rejected by the browser engine and not saved']:[],li.passwords?[li.passwords+' saved password'+(li.passwords===1?' was':'s were')+' found. Brust does not store passwords, so export them from '+esc(li.source)+' into a password manager such as Bitwarden or KeePassXC']:[],(li.notes||[]).map(esc)):[];
 h+=sec('import','Import','Close the other browser first for the best result.',
  '<div class="card">'+row('Import from another browser',last+(lin.length?'<ul class="inotes">'+lin.map(x=>'<li>'+x+'</li>').join('')+'</ul>':''),RB.sources.length?'<select id="isrc">'+RB.sources.map(s=>'<option>'+esc(s[0])+'</option>').join('')+'</select> <button class="pri" id="ibtn">Import</button>':'<span class="pill">No browser found</span>')+'</div>');
 const K=[['New tab','Ctrl','T'],['Reopen closed tab','Ctrl','Shift','T'],['Close tab','Ctrl','W'],['Next / previous tab','Ctrl','Tab'],['Go to tab 1 to 9','Ctrl','1–9'],['Duplicate tab','Alt','Shift','D'],['Mute tab','Ctrl','M'],['Focus address bar','Ctrl','L'],['Find on page','Ctrl','F'],['Reload, skipping the cache','Ctrl','Shift','R'],['Bookmark page','Ctrl','D'],['History','Ctrl','H'],['Downloads','Ctrl','J'],['Zoom in / out / reset','Ctrl','+ − 0'],['Full screen','F11']];
 h+=sec('keys','Shortcuts','','<div class="card keys">'+K.map(k=>'<div>'+k[0]+'</div><div>'+k.slice(1).map(x=>'<kbd>'+x+'</kbd>').join('')+'</div>').join('')+'</div>');
 h+=sec('about','About','','<div class="card"><div class="about"><img src="'+RB.logo+'"><div class="t"><b style="font-size:16px">Brust '+esc(RB.version)+'</b><small>Written in Rust. Pages run on Microsoft Edge WebView2 '+esc(RB.engine)+' (Chromium).</small></div></div>'+
  row('Automatic updates','Download new versions of Brust from GitHub in the background',sw('autoUpdate'))+
  row('Check for updates','','<button data-act="update">Check now</button>')+
  row('Data folder','Settings, history, bookmarks and backgrounds','<button data-act="datafolder">Open folder</button>')+'</div>');
 $('m').innerHTML=h;wireAll();filter()}
function wireAll(){const m=$('m');
 m.querySelectorAll('[data-sw]').forEach(e=>e.onclick=()=>set(e.dataset.sw,!C[e.dataset.sw],!!e.dataset.rs));
 m.querySelectorAll('[data-sel]').forEach(e=>e.onchange=()=>set(e.dataset.sel,e.value,!!e.dataset.rs));
 m.querySelectorAll('[data-pdef]').forEach(e=>e.onchange=()=>{const v=Object.assign({},C.permDefaults||{});v[e.dataset.pdef]=e.value;set('permDefaults',v)});
 m.querySelectorAll('[data-pset]').forEach(e=>e.onchange=()=>{const [o,k]=e.dataset.pset.split('|');const v=JSON.parse(JSON.stringify(C.perms||{}));if(!v[o])return;if(e.value)v[o][k]=e.value;else delete v[o][k];if(!Object.keys(v[o]).length)delete v[o];set('perms',v)});
 m.querySelectorAll('[data-pclr]').forEach(e=>e.onclick=()=>{const v=JSON.parse(JSON.stringify(C.perms||{}));delete v[e.dataset.pclr];set('perms',v)});
 m.querySelectorAll('[data-th]').forEach(e=>e.onclick=()=>{set('theme',e.dataset.th);setTimeout(()=>location.reload(),60)});
 m.querySelectorAll('[data-acc]').forEach(e=>e.onclick=()=>{set('accent',e.dataset.acc);setTimeout(()=>location.reload(),60)});
 m.querySelectorAll('[data-logo]').forEach(e=>e.onclick=()=>set('logoColor',e.dataset.logo,1));
 const ca=$('cacc');if(ca)ca.onchange=()=>{set('accent',ca.value);setTimeout(()=>location.reload(),60)};
 const cl=$('clogo');if(cl)cl.onchange=()=>set('logoColor',cl.value,1);
 m.querySelectorAll('[data-act]').forEach(e=>e.onclick=()=>{const a=e.dataset.act;if(a==='cleardata'&&!confirm('Clear cookies, cache, site data and history? You will be signed out of websites.'))return;send('rb:'+a);if(a==='listupdate'){e.textContent='Updating…';e.disabled=true}if(a==='cleardata')e.textContent='Cleared'});
 const ib=$('ibtn');if(ib)ib.onclick=()=>{send('rb:import:'+$('isrc').value);ib.textContent='Importing…';ib.disabled=true};
 const px=$('px');if(px)px.onchange=()=>set('proxy',px.value.trim(),true);
 const uif=$('uif');if(uif)uif.onchange=()=>{set('uiFont',uif.value);setTimeout(()=>location.reload(),80)};
 const pick=(btn,inp,cb)=>{const b=$(btn),i=$(inp);if(!b)return;b.onclick=()=>i.click();i.onchange=()=>{const f=i.files[0];if(!f)return;const r=new FileReader();r.onload=()=>cb(f,String(r.result).split(',')[1]);r.readAsDataURL(f)}};
 pick('fimp','ffile',(f,b)=>{if(f.size>8e6){alert('That font is too big');return}send('rb:font:'+f.name.replace(/:/g,'')+':'+b)});
 pick('cimp','cfile',(f,b)=>{if(f.size>96000){alert('Pick a smaller image, 32 by 32 pixels works best');return}send('rb:cursorfile:'+b)});
 pick('ximp','xfile',(f,b)=>send('rb:extfile:'+f.name.replace(/:/g,'')+':'+b));
 m.querySelectorAll('[data-fdel]').forEach(e=>e.onclick=ev=>{ev.preventDefault();send('rb:fontdel:'+e.dataset.fdel)});
 m.querySelectorAll('[data-fgt]').forEach(e=>e.onclick=ev=>{ev.preventDefault();set('forgetSites',(C.forgetSites||[]).filter(s=>s!==e.dataset.fgt))});
 const fgb=$('fgb');if(fgb)fgb.onclick=()=>{let v=$('fgi').value.trim().toLowerCase().replace(/^https?:\/\//,'').replace(/^www\./,'').split(/[\/?#]/)[0];if(!v||!v.includes('.'))return;const l=(C.forgetSites||[]).filter(s=>s!==v);l.push(v);set('forgetSites',l)};
 const dci=$('dci');if(dci)dci.onchange=()=>set('discordId',dci.value.replace(/\D/g,''));
 const dct=$('dct');if(dct)dct.onchange=()=>set('discordText',dct.value.trim());
 m.querySelectorAll('[data-xs]').forEach(e=>e.onclick=()=>{e.classList.toggle('on');send('rb:ext:'+(e.classList.contains('on')?'on':'off')+':'+e.dataset.xs)});
 m.querySelectorAll('[data-xr]').forEach(e=>e.onclick=()=>{if(confirm('Remove this extension?'))send('rb:ext:remove:'+e.dataset.xr)});
 m.querySelectorAll('[data-xo]').forEach(e=>e.onclick=()=>send('rb:extopen:'+e.dataset.xo));
 const pwb=$('pwb');if(pwb)pwb.onclick=async()=>{const p=$('pwi').value;const out=$('pwr');if(!p)return;out.style.display='';out.textContent='Checking…';
  try{const h=[...new Uint8Array(await crypto.subtle.digest('SHA-1',new TextEncoder().encode(p)))].map(b=>b.toString(16).padStart(2,'0')).join('').toUpperCase();
   const t=await (await fetch('https://api.pwnedpasswords.com/range/'+h.slice(0,5))).text();const l=t.split('\n').find(x=>x.startsWith(h.slice(5)));const n=l?parseInt(l.split(':')[1]):0;
   out.innerHTML=n?'<b style="color:#ff6b6b">Found in '+n.toLocaleString()+' data breaches.</b>&nbsp;Do not use this password anywhere.':'<b style="color:#3fb950">Not found in any known breach.</b>&nbsp;That does not make it strong, but it has not leaked.';send('rb:breach')}
  catch(e){out.textContent='Could not reach the breach database. Check your connection.'}$('pwi').value=''}}
function extList(l){RB.exts=l;render()}
function filter(){const q=$('q').value.trim().toLowerCase();let any=false;
 document.querySelectorAll('section').forEach(s=>{let n=0;s.querySelectorAll('.r').forEach(r=>{const hit=!q||r.textContent.toLowerCase().includes(q)||s.querySelector('h2').textContent.toLowerCase().includes(q);r.classList.toggle('hide',!hit);if(hit)n++});
  s.querySelectorAll('.card').forEach(c=>{const rs=c.querySelectorAll('.r');const vis=!rs.length||[...rs].some(r=>!r.classList.contains('hide'));c.style.display=vis?'':'none';const p=c.previousElementSibling;if(p&&p.classList.contains('sub'))p.style.display=vis?'':'none'});
  const keys=s.id==='keys'&&(!q||s.textContent.toLowerCase().includes(q));const show=n>0||keys||(!q);s.classList.toggle('hide',!show);if(show)any=true});
 $('none').style.display=any?'none':'block'}
$('q').oninput=filter;
function rbUpdate(d){Object.assign(RB,d);render()}
function imported(d){RB.lastImport=d;render()}
$('rbtn').onclick=()=>send('rb:restart');
const links=[...document.querySelectorAll('nav a[href^="#"]')];
links.forEach(a=>a.onclick=e=>{e.preventDefault();$('q').value='';filter();document.querySelector(a.getAttribute('href')).scrollIntoView({behavior:'smooth'})});
const spy=()=>{let cur=links[0];for(const a of links){const s=document.querySelector(a.getAttribute('href'));if(s&&s.getBoundingClientRect().top<120)cur=a}links.forEach(a=>a.classList.toggle('on',a===cur))};
addEventListener('scroll',spy,{passive:true});
render();spy();send('rb:extlist');if(location.hash){const map={'#appearance':'#look','#system':'#general'};const h=map[location.hash]||location.hash;setTimeout(()=>{const e=document.querySelector(h);if(e)e.scrollIntoView()},50)}
</script></body></html>"###;

pub const HISTORY: &str = r###"<!doctype html><html><head><meta charset="utf-8"><title>History</title><style>
:root{%THEME%}
%BASE%
main{max-width:860px;margin:0 auto;padding:34px 30px 80px}
.top{display:flex;align-items:center;gap:14px;margin-bottom:22px}
h1{font-size:26px;font-weight:600;flex:1}
#q{width:320px}
.day{font-size:13px;font-weight:600;color:var(--dim);margin:24px 0 8px;padding-left:4px}
.card{background:var(--tab);border:1px solid var(--line);border-radius:14px;overflow:hidden}
.it{display:flex;align-items:center;gap:14px;height:46px;padding:0 10px 0 16px;border-top:1px solid var(--line)}
.it:first-child{border-top:none}
.it:hover{background:var(--hov)}
.it .tm{color:var(--dim);font-size:12px;width:44px;flex:none;font-variant-numeric:tabular-nums}
.it img{width:16px;height:16px;flex:none;border-radius:3px}
.it a{color:var(--fg);flex:0 1 auto;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:55%}
.it .h{color:var(--dim);font-size:12.5px;flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.it .x{width:28px;height:28px;border-radius:7px;display:flex;align-items:center;justify-content:center;font-size:10px;color:var(--dim);opacity:0}
.it:hover .x{opacity:1}
.it .x:hover{background:var(--sh);color:var(--fg)}
.empty{color:var(--dim);text-align:center;padding:60px 0}
#more{display:block;margin:18px auto 0}
</style></head><body><main><div class="top"><h1>History</h1><input type="search" id="q" placeholder="Search history"><button class="danger" id="clr">Clear all</button></div><div id="list"></div></main>
<script>
const RB=%DATA%;
const send=m=>window.ipc.postMessage(m),$=i=>document.getElementById(i);
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
let items=RB.items,limit=300;
function host(u){try{return new URL(u).hostname.replace(/^www\./,'')}catch(e){return''}}
function render(){const q=$('q').value.toLowerCase();const f=q?items.filter(x=>(x[1]||'').toLowerCase().includes(q)||x[0].toLowerCase().includes(q)):items;
 if(!f.length){$('list').innerHTML='<div class="empty">'+(q?'Nothing matches your search':'No history yet')+'</div>';return}
 let h='',day='',open=false;f.slice(0,limit).forEach((x,i)=>{const d=new Date(x[2]*1000);const ds=d.toLocaleDateString(undefined,{weekday:'long',day:'numeric',month:'long',year:'numeric'});
  if(ds!==day){if(open)h+='</div>';day=ds;h+='<div class="day">'+ds+'</div><div class="card">';open=true}
  h+='<div class="it"><span class="tm">'+d.toLocaleTimeString(undefined,{hour:'2-digit',minute:'2-digit'})+'</span><img src="/fav/'+esc(host(x[0]))+'"><a href="'+esc(x[0])+'" title="'+esc(x[0])+'">'+esc(x[1]||x[0])+'</a><span class="h">'+esc(host(x[0]))+'</span><span class="x" data-i="'+items.indexOf(x)+'" title="Remove"><i class="ic"></i></span></div>'});
 if(open)h+='</div>';if(f.length>limit)h+='<button id="more">Show more</button>';$('list').innerHTML=h;
 $('list').querySelectorAll('img').forEach(i=>i.onerror=()=>{i.style.visibility='hidden'});
 $('list').querySelectorAll('.x').forEach(e=>e.onclick=()=>{const x=items[+e.dataset.i];send('rb:histdel:'+x[2]+':'+x[0]);items.splice(+e.dataset.i,1);render()});
 const m=$('more');if(m)m.onclick=()=>{limit+=300;render()}}
$('q').oninput=render;$('clr').onclick=()=>{if(confirm('Clear all browsing history?')){send('rb:histclear');items=[];render()}};render();$('q').focus();
</script></body></html>"###;

pub const BOOKMARKS: &str = r###"<!doctype html><html><head><meta charset="utf-8"><title>Bookmarks</title><style>
:root{%THEME%}
%BASE%
main{max-width:860px;margin:0 auto;padding:34px 30px 80px}
.top{display:flex;align-items:center;gap:14px;margin-bottom:22px}
h1{font-size:26px;font-weight:600;flex:1}
.card{background:var(--tab);border:1px solid var(--line);border-radius:14px;overflow:hidden}
.it{display:flex;align-items:center;gap:14px;min-height:50px;padding:0 10px 0 16px;border-top:1px solid var(--line)}
.it:first-child{border-top:none}
.it:hover{background:var(--hov)}
.it img{width:18px;height:18px;border-radius:4px;flex:none}
.it .t{flex:1;min-width:0}
.it .t a{color:var(--fg);display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.it .t small{color:var(--dim);font-size:12px;display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.it .t input{width:100%;height:30px}
.b{width:30px;height:30px;border-radius:7px;display:flex;align-items:center;justify-content:center;font-size:12px;color:var(--dim);opacity:0}
.it:hover .b{opacity:1}
.b:hover{background:var(--sh);color:var(--fg)}
.empty{color:var(--dim);text-align:center;padding:60px 0;line-height:1.6}
</style></head><body><main><div class="top"><h1>Bookmarks</h1><input type="search" id="q" placeholder="Search bookmarks" style="width:280px"></div><div id="list"></div></main>
<script>
const RB=%DATA%;
const send=m=>window.ipc.postMessage(m),$=i=>document.getElementById(i);
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
let items=RB.items,editing=-1;
function host(u){try{return new URL(u).hostname.replace(/^www\./,'')}catch(e){return''}}
function render(){const q=$('q').value.toLowerCase();const f=items.map((x,i)=>[x,i]).filter(([x])=>!q||(x.t||'').toLowerCase().includes(q)||x.u.toLowerCase().includes(q));
 if(!items.length){$('list').innerHTML='<div class="empty">No bookmarks yet.<br>Click the star in the address bar or press Ctrl+D to add one.</div>';return}
 $('list').innerHTML='<div class="card">'+f.map(([x,i])=>'<div class="it"><img src="https://'+esc(host(x.u))+'/favicon.ico"><div class="t">'+(editing===i?'<input type="text" id="et" value="'+esc(x.t)+'"><input type="text" id="eu" value="'+esc(x.u)+'" style="margin-top:4px">':'<a href="'+esc(x.u)+'">'+esc(x.t||x.u)+'</a><small>'+esc(x.u)+'</small>')+'</div>'+
  (editing===i?'<button class="pri" data-save="'+i+'">Save</button>':'<span class="b" data-ed="'+i+'" title="Edit"><i class="ic"></i></span><span class="b" data-del="'+i+'" title="Delete"><i class="ic"></i></span>')+'</div>').join('')+'</div>';
 $('list').querySelectorAll('img').forEach(i=>i.onerror=()=>{i.style.visibility='hidden'});
 $('list').querySelectorAll('[data-del]').forEach(e=>e.onclick=()=>{const x=items[+e.dataset.del];send('rb:bmdel:'+x.u);items.splice(+e.dataset.del,1);render()});
 $('list').querySelectorAll('[data-ed]').forEach(e=>e.onclick=()=>{editing=+e.dataset.ed;render();$('et').focus()});
 $('list').querySelectorAll('[data-save]').forEach(e=>e.onclick=()=>{const i=+e.dataset.save,o=items[i].u;items[i]={t:$('et').value,u:$('eu').value};send('rb:bmedit:'+JSON.stringify({old:o,t:items[i].t,u:items[i].u}));editing=-1;render()})}
$('q').oninput=render;render();
</script></body></html>"###;

pub const ACHIEVEMENTS: &str = r###"<!doctype html><html><head><meta charset="utf-8"><title>Achievements</title><style>
:root{%THEME%}
%BASE%
main{max-width:920px;margin:0 auto;padding:34px 30px 80px}
.top{display:flex;align-items:center;gap:16px;margin-bottom:6px}
.top img{width:44px;height:44px}
h1{font-size:26px;font-weight:600;flex:1}
.sub{color:var(--dim);margin-bottom:24px}
.bar{height:8px;border-radius:4px;background:var(--line);overflow:hidden}
.bar i{display:block;height:100%;background:var(--acc);border-radius:4px}
.stats{display:grid;grid-template-columns:repeat(auto-fill,minmax(150px,1fr));gap:10px;margin:22px 0 30px}
.st{background:var(--tab);border:1px solid var(--line);border-radius:12px;padding:14px 16px}
.st b{display:block;font-size:22px;font-weight:600;font-variant-numeric:tabular-nums}
.st span{color:var(--dim);font-size:12.5px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(270px,1fr));gap:12px}
.a{display:flex;gap:14px;align-items:center;background:var(--tab);border:1px solid var(--line);border-radius:12px;padding:14px}
.a .ic2{width:46px;height:46px;border-radius:12px;flex:none;display:flex;align-items:center;justify-content:center;font:20px "Segoe Fluent Icons","Segoe MDL2 Assets";background:var(--sh);color:var(--dim)}
.a.on .ic2{background:color-mix(in srgb,var(--acc) 20%,transparent);color:var(--acc)}
.a .t{flex:1;min-width:0}
.a b{display:block;font-weight:600}
.a small{display:block;color:var(--dim);font-size:12.5px;margin:2px 0 7px}
.a:not(.on){opacity:.75}
.a .when{color:var(--dim);font-size:11.5px}
h2{font-size:15px;font-weight:600;margin:26px 0 12px;color:var(--dim)}
</style></head><body><main>
<div class="top"><img src="%LOGO%"><h1>Achievements</h1></div><div class="sub" id="sum"></div><div class="bar"><i id="pb"></i></div>
<div class="stats" id="stats"></div><div id="list"></div></main>
<script>
const RB=%DATA%;const A=RB.ach||{list:[],stats:{}};const $=i=>document.getElementById(i);
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
const n=v=>Number(v||0).toLocaleString();const S=A.stats||{};
const done=A.list.filter(a=>a.at),pct=A.list.length?Math.round(done.length*100/A.list.length):0;
$('sum').textContent=done.length+' of '+A.list.length+' unlocked';$('pb').style.width=pct+'%';
$('stats').innerHTML=[[S.ads,'ads and trackers blocked'],[S.pages,'pages loaded'],[RB.sites,'websites visited'],[S.banners,'cookie banners handled'],[S.guard,'threats stopped'],[S.splits,'split views']].map(x=>'<div class="st"><b>'+n(x[0])+'</b><span>'+x[1]+'</span></div>').join('');
const card=a=>'<div class="a'+(a.at?' on':'')+'"><div class="ic2">'+a.icon+'</div><div class="t"><b>'+esc(a.name)+'</b><small>'+esc(a.desc)+'</small>'+(a.at?'<span class="when">Unlocked '+new Date(a.at*1000).toLocaleDateString(undefined,{day:'numeric',month:'short',year:'numeric'})+'</span>':'<div class="bar"><i style="width:'+Math.min(100,a.have*100/a.goal)+'%"></i></div><span class="when">'+n(a.have)+' / '+n(a.goal)+'</span>')+'</div></div>';
const todo=A.list.filter(a=>!a.at).sort((x,y)=>y.have/y.goal-x.have/x.goal);
$('list').innerHTML=(done.length?'<h2>Unlocked</h2><div class="grid">'+done.sort((x,y)=>y.at-x.at).map(card).join('')+'</div>':'')+(todo.length?'<h2>Still to get</h2><div class="grid">'+todo.map(card).join('')+'</div>':'');
</script></body></html>"###;

pub const WARN: &str = r###"<!doctype html><html><head><meta charset="utf-8"><title>Possible fake site</title><style>
:root{%THEME%}
%BASE%
body{display:flex;align-items:center;justify-content:center;min-height:100vh;background:color-mix(in srgb,#ff4b5c 7%,var(--bg))}
.box{max-width:560px;padding:40px 30px}
.sh{width:64px;height:64px;border-radius:18px;display:flex;align-items:center;justify-content:center;font:30px "Segoe Fluent Icons","Segoe MDL2 Assets";color:#ff5a67;background:#ff5a6722;margin-bottom:22px}
h1{font-size:26px;font-weight:600;margin-bottom:12px}
p{color:var(--dim);line-height:1.6;margin-bottom:10px}
p b{color:var(--fg)}
.row{display:flex;gap:10px;margin-top:26px;flex-wrap:wrap}
.lk{margin-top:24px;font-size:12.5px;color:var(--dim)}
.lk a{color:var(--dim);text-decoration:underline;cursor:pointer}
</style></head><body><div class="box"><div class="sh">&#xE7BA;</div><h1>This could be a fake website</h1><p id="t"></p><p>Scammers register addresses that look almost the same as real sites to steal passwords, money and accounts.</p>
<div class="row"><button class="pri" id="real"></button><button id="back">Go back</button></div><div class="lk">I trust this site: <a id="go">continue anyway</a></div></div>
<script>
const q=new URLSearchParams(location.search),u=q.get('u')||'',like=q.get('like')||'';const $=i=>document.getElementById(i);
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
let host='';try{host=new URL(u).hostname}catch(e){}
$('t').innerHTML=like?'<b>'+esc(host)+'</b> looks a lot like <b>'+esc(like)+'</b>, but it is a different website.':'<b>'+esc(host)+'</b> uses letters from another alphabet that look like normal ones.';
if(like){$('real').textContent='Go to '+like;$('real').onclick=()=>location.href='https://'+like+'/'}else{$('real').style.display='none'}
$('back').onclick=()=>history.length>1?history.back():location.href='/newtab';
$('go').onclick=()=>{if(!/^https?:\/\//i.test(u))return;window.ipc.postMessage('rb:allowsite:'+host);setTimeout(()=>location.href=u,80)};
</script></body></html>"###;

pub const WRAPPED: &str = r###"<!doctype html><html><head><meta charset="utf-8"><title>Brust Wrapped</title><style>
:root{%THEME%}
%BASE%
html,body{height:100%;overflow:hidden}
body{background:#07070b;color:#fff;cursor:default}
#bgx{position:fixed;inset:-25%;filter:blur(90px) saturate(150%)}
.blob{position:absolute;width:60vmax;height:60vmax;border-radius:50%;opacity:.85;transition:background 1.2s ease;animation:fl 16s ease-in-out infinite alternate}
.blob:nth-child(1){left:0;top:0}.blob:nth-child(2){right:0;top:10%;animation-duration:21s;animation-direction:alternate-reverse}.blob:nth-child(3){left:25%;bottom:0;animation-duration:25s}
@keyframes fl{to{transform:translate(10vmax,-7vmax) scale(1.18)}}
#grain{position:fixed;inset:0;background:radial-gradient(ellipse at center,transparent 40%,#0007 100%)}
#bars{position:fixed;top:18px;left:50%;transform:translateX(-50%);width:min(680px,90vw);display:flex;gap:5px;z-index:5}
#bars i{flex:1;height:4px;border-radius:2px;background:#ffffff38;overflow:hidden}
#bars i b{display:block;height:100%;width:0;background:#fff}
#bars i.done b{width:100%}
#bars i.cur b{animation:fillb 7s linear forwards}
body.paused #bars i.cur b{animation-play-state:paused}
@keyframes fillb{to{width:100%}}
.slide{position:fixed;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:70px 30px;opacity:0;pointer-events:none;transform:scale(.96);transition:opacity .55s ease,transform .55s ease;z-index:2}
.slide.on{opacity:1;transform:none}
.k{font-size:14px;font-weight:600;letter-spacing:.22em;text-transform:uppercase;opacity:.8;margin-bottom:16px}
.big{font:800 clamp(64px,12vw,150px)/1 var(--uid,"Segoe UI Variable Display","Segoe UI",sans-serif);letter-spacing:-.035em;text-shadow:0 10px 40px #0005}
.mid{font:800 clamp(32px,5vw,60px)/1.08 var(--uid,"Segoe UI Variable Display","Segoe UI",sans-serif);letter-spacing:-.02em;max-width:900px;overflow-wrap:anywhere}
.sub{font-size:clamp(16px,1.9vw,22px);opacity:.88;margin-top:18px;max-width:660px;line-height:1.45}
.pop{opacity:0;transform:translateY(14px);transition:opacity .6s ease,transform .6s ease}
.slide.on .pop{opacity:1;transform:none}
.slide.on .d1{transition-delay:.15s}.slide.on .d2{transition-delay:.45s}.slide.on .d3{transition-delay:.8s}.slide.on .d4{transition-delay:1.1s}
.list{margin-top:28px;display:flex;flex-direction:column;gap:9px;width:min(520px,90vw)}
.row{display:flex;align-items:center;gap:14px;background:#ffffff17;border-radius:14px;padding:11px 16px;text-align:left;font-size:17px;backdrop-filter:blur(6px)}
.row .n{font-weight:800;width:22px;opacity:.65}
.row img,.row .ph{width:24px;height:24px;border-radius:6px;flex:none}
.row .ph{background:#ffffff30;display:flex;align-items:center;justify-content:center;font-size:12px;font-weight:700}
.row span{flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.row em{font-style:normal;opacity:.7;font-variant-numeric:tabular-nums}
.topfav{width:110px;height:110px;border-radius:26px;background:#fff;padding:18px;margin-bottom:26px;box-shadow:0 20px 60px #0006}
.topfav img{width:100%;height:100%}
.hours{display:flex;align-items:flex-end;gap:4px;height:170px;margin-top:34px;width:min(640px,90vw)}
.hours i{flex:1;background:#ffffff50;border-radius:4px 4px 1px 1px;min-height:4px;transform-origin:bottom;transform:scaleY(0);transition:transform .8s cubic-bezier(.2,.8,.2,1)}
.slide.on .hours i{transform:none}
.hours i.pk{background:#fff}
.hl{display:flex;justify-content:space-between;width:min(640px,90vw);font-size:12px;opacity:.6;margin-top:6px}
.grid{display:grid;grid-template-columns:repeat(3,1fr);gap:12px;margin-top:28px;width:min(740px,92vw)}
.cell{background:#ffffff17;border-radius:18px;padding:18px 18px 16px;text-align:left;backdrop-filter:blur(6px)}
.cell b{display:block;font-size:30px;font-weight:800;letter-spacing:-.02em}
.cell span{opacity:.75;font-size:13px}
.achs{display:flex;flex-wrap:wrap;justify-content:center;gap:10px;margin-top:26px;max-width:700px}
.ach{display:flex;align-items:center;gap:8px;background:#ffffff1c;border-radius:22px;padding:9px 15px 9px 11px;font-size:14px}
.ach i{font:16px "Segoe Fluent Icons","Segoe MDL2 Assets";font-style:normal}
.logo{width:104px;height:104px;margin-bottom:28px;animation:spin 18s linear infinite;filter:drop-shadow(0 10px 30px #0006)}
@keyframes spin{to{transform:rotate(360deg)}}
.persona{display:inline-flex;align-items:center;gap:10px;background:#fff;color:#111;border-radius:30px;padding:10px 20px;font-weight:700;font-size:18px;margin-top:22px}
#nav{position:fixed;inset:0;display:flex;z-index:3}#nav div{flex:1}#nav div:first-child{flex:.5}
#ctl{position:fixed;bottom:22px;left:50%;transform:translateX(-50%);display:flex;gap:10px;z-index:6}
#ctl button{background:#ffffff22;border:1px solid #ffffff30;color:#fff;backdrop-filter:blur(8px)}
#ctl button:hover{background:#ffffff38}
</style></head><body>
<div id="bgx"><div class="blob"></div><div class="blob"></div><div class="blob"></div></div><div id="grain"></div>
<div id="bars"></div><div id="nav"><div id="pv"></div><div id="nx"></div></div><div id="slides"></div>
<div id="ctl"><button id="pz">Pause</button><button id="again">Watch again</button><button id="home">Done</button></div>
<script>
const RB=%DATA%;const $=i=>document.getElementById(i);
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
const W=RB.w||{},Y=W.year||new Date().getFullYear(),Dt=W.data||{},C=Dt.c||{},Sx=Dt.s||{},H=Array.isArray(Dt.h)?Dt.h:[],DY=Dt.d||{};
const n=x=>Number(x||0).toLocaleString();
const sites=Object.entries(Sx).sort((a,b)=>b[1]-a[1]);const visits=sites.reduce((a,b)=>a+b[1],0);
const mins=C.minutes||0,days=Object.keys(DY).length,pages=C.pages||visits;
const hmax=Math.max(0,...H),peak=hmax>0?H.indexOf(hmax):-1;
const busy=Object.entries(DY).sort((a,b)=>b[1]-a[1])[0];
const persona=peak<0?['Explorer','\uE909']:peak>=5&&peak<11?['Early Bird','\uE706']:peak>=11&&peak<17?['Daytime Surfer','\uE9CA']:peak>=17&&peak<22?['Evening Explorer','\uE708']:['Night Owl','\uE708'];
const fav=h=>'<img src="/fav/'+esc(h)+'" onerror="this.outerHTML=\'<span class=ph>'+esc((h[0]||'?').toUpperCase())+'</span>\'">';
const hrs=mins>=90?(Math.round(mins/6)/10).toLocaleString():'';
const S=[];
S.push({c:['#7b5cff','#ff5f6d','#22d3ee'],h:'<img class="logo pop d1" src="'+RB.logo+'"><div class="k pop d1">Brust Wrapped</div><div class="big pop d2">'+Y+'</div><div class="sub pop d3">Your year on the web, as Brust saw it.</div>'});
if(pages<5){S.push({c:['#334155','#7b5cff','#0ea5e9'],h:'<div class="k pop d1">Just getting started</div><div class="mid pop d2">Not much browsing yet this year</div><div class="sub pop d3">Keep using Brust and come back next December for the full story.</div>'})}
else{
 S.push({c:['#ff8a00','#e52e71','#7b5cff'],h:'<div class="k pop d1">Time together</div><div class="big pop d2">'+(hrs||n(mins))+'</div><div class="sub pop d3">'+(hrs?'hours':'minutes')+' with Brust in front of you, across '+n(days)+' day'+(days===1?'':'s')+'.</div>'});
 S.push({c:['#00c6ff','#0072ff','#7b5cff'],h:'<div class="k pop d1">You got around</div><div class="big pop d2">'+n(pages)+'</div><div class="sub pop d3">pages opened, on '+n(sites.length)+' different website'+(sites.length===1?'':'s')+'.</div>'});
 if(sites.length){const t=sites[0];S.push({c:['#f7971e','#ffd200','#ff5f6d'],h:'<div class="topfav pop d1"><img src="/fav/'+esc(t[0])+'" onerror="this.remove()"></div><div class="k pop d1">Your number one</div><div class="mid pop d2">'+esc(t[0])+'</div><div class="sub pop d3">You opened it '+n(t[1])+' times'+(visits?', that is '+Math.round(t[1]*100/visits)+'% of everything you opened':'')+'.</div>'});
  if(sites.length>1)S.push({c:['#11998e','#38ef7d','#0ea5e9'],h:'<div class="k pop d1">Your top '+Math.min(5,sites.length)+'</div><div class="list">'+sites.slice(0,5).map((s,i)=>'<div class="row pop d'+Math.min(4,i+1)+'"><span class="n">'+(i+1)+'</span>'+fav(s[0])+'<span>'+esc(s[0])+'</span><em>'+n(s[1])+'</em></div>').join('')+'</div>'})}
 if(peak>=0)S.push({c:['#4338ca','#7c3aed','#db2777'],h:'<div class="k pop d1">Your browsing clock</div><div class="mid pop d2">You are a '+persona[0]+'</div><div class="sub pop d2">You browse the most around '+String(peak).padStart(2,'0')+':00.</div><div class="hours">'+H.map((v,i)=>'<i'+(i===peak?' class="pk"':'')+' style="height:'+(hmax?Math.max(3,v*100/hmax):3)+'%;transition-delay:'+(.3+i*.03)+'s"></i>').join('')+'</div><div class="hl"><span>00:00</span><span>06:00</span><span>12:00</span><span>18:00</span><span>23:00</span></div>'});
 if(busy){const [m,d]=busy[0].split('-').map(Number);const ds=new Date(Y,m-1,d).toLocaleDateString(undefined,{weekday:'long',day:'numeric',month:'long'});S.push({c:['#ee0979','#ff6a00','#ffd200'],h:'<div class="k pop d1">Your busiest day</div><div class="mid pop d2">'+esc(ds)+'</div><div class="sub pop d3">'+n(busy[1])+' pages in a single day.</div>'})}
 S.push({c:['#059669','#10b981','#0ea5e9'],h:'<div class="k pop d1">Brust had your back</div><div class="big pop d2">'+n(C.ads)+'</div><div class="sub pop d3">ads and trackers blocked'+(C.banners?', '+n(C.banners)+' cookie banners answered':'')+(C.guard?' and '+n(C.guard)+' threats stopped':'')+'.</div>'});
 const extra=[[C.downloads,'files downloaded'],[C.splits,'split views'],[C.qr,'QR codes made'],[C.pins,'tabs pinned'],[W.countries,'VPN countries']].filter(x=>x[0]>0);
 if(extra.length>=2)S.push({c:['#8e2de2','#4a00e0','#ff5f6d'],h:'<div class="k pop d1">The little things</div><div class="grid">'+extra.slice(0,6).map((x,i)=>'<div class="cell pop d'+Math.min(4,i+1)+'"><b>'+n(x[0])+'</b><span>'+x[1]+'</span></div>').join('')+'</div>'});
 const A=W.ach||[];if(A.length)S.push({c:['#f12711','#f5af19','#7b5cff'],h:'<div class="k pop d1">Unlocked this year</div><div class="big pop d2">'+A.length+'<span style="font-size:.35em;opacity:.6"> / '+(W.achTotal||A.length)+'</span></div><div class="achs">'+A.map((a,i)=>'<div class="ach pop d3" title="'+esc(a.desc)+'"><i>'+a.icon+'</i>'+esc(a.name)+'</div>').join('')+'</div>'});
}
S.push({c:['#7b5cff','#22d3ee','#ff5f6d'],h:'<div class="k pop d1">Your '+Y+' in Brust</div><div class="grid">'+[[pages,'pages'],[sites.length,'websites'],[C.ads,'ads blocked'],[hrs||mins,hrs?'hours':'minutes'],[days,'days'],[(W.ach||[]).length,'achievements']].map((x,i)=>'<div class="cell pop d'+Math.min(4,i+1)+'"><b>'+(typeof x[0]==='string'?x[0]:n(x[0]))+'</b><span>'+x[1]+'</span></div>').join('')+'</div>'+(pages>=5?'<div class="persona pop d4"><i class="ic">'+persona[1]+'</i>'+persona[0]+(sites[0]?' \u00b7 '+esc(sites[0][0]):'')+'</div>':'')+'<div class="sub pop d4">Thanks for browsing with Brust. See you next December.</div>'});
$('slides').innerHTML=S.map(s=>'<div class="slide">'+s.h+'</div>').join('');
$('bars').innerHTML=S.map(()=>'<i><b></b></i>').join('');
const els=[...document.querySelectorAll('.slide')],bars=[...document.querySelectorAll('#bars i')],blobs=[...document.querySelectorAll('.blob')];
let cur=-1,T=0,paused=false;
function go(i){if(i<0)i=0;if(i>=S.length){i=S.length-1;clearTimeout(T);bars[i].className='done';return}cur=i;
 els.forEach((e,j)=>e.classList.toggle('on',j===i));bars.forEach((b,j)=>{b.className=j<i?'done':j===i?'cur':'';if(j===i){const x=b.firstChild;x.style.animation='none';x.offsetWidth;x.style.animation=''}});
 S[i].c.forEach((c,j)=>blobs[j].style.background='radial-gradient(circle,'+c+' 0%,transparent 65%)');
 clearTimeout(T);if(!paused&&i<S.length-1)T=setTimeout(()=>go(cur+1),7000)}
function pause(p){paused=p;document.body.classList.toggle('paused',p);$('pz').textContent=p?'Play':'Pause';clearTimeout(T);if(!p&&cur<S.length-1)T=setTimeout(()=>go(cur+1),4000)}
$('nx').onclick=()=>go(cur+1);$('pv').onclick=()=>go(cur-1);$('pz').onclick=()=>pause(!paused);$('again').onclick=()=>{pause(false);go(0)};$('home').onclick=()=>location.href='/newtab';
document.addEventListener('keydown',e=>{if(e.key==='ArrowRight'||e.key===' '){e.preventDefault();go(cur+1)}if(e.key==='ArrowLeft')go(cur-1);if(e.key==='p')pause(!paused)});
go(0);try{window.ipc.postMessage('rb:wrappedseen')}catch(e){}
</script></body></html>"###;
