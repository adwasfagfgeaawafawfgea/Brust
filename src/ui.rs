pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub bg: &'static str,
    pub tab: &'static str,
    pub hov: &'static str,
    pub line: &'static str,
    pub fg: &'static str,
    pub dim: &'static str,
    pub field: &'static str,
    pub light: bool,
}

pub const THEMES: &[Theme] = &[
    Theme { id: "wolf", name: "LibreWolf", bg: "#1c1b22", tab: "#2b2a33", hov: "#35343a", line: "#3f3e47", fg: "#fbfbfe", dim: "#a8a7b0", field: "#1c1b22", light: false },
    Theme { id: "wolflight", name: "LibreWolf Light", bg: "#f0f0f4", tab: "#f9f9fb", hov: "#e7e7ec", line: "#d9d9de", fg: "#15141a", dim: "#5b5b66", field: "#ffffff", light: true },
    Theme { id: "rust", name: "Rust", bg: "#16110f", tab: "#261c18", hov: "#2f231e", line: "#3d2e27", fg: "#f3e9e3", dim: "#a8968b", field: "#1b1512", light: false },
    Theme { id: "amoled", name: "Black", bg: "#000000", tab: "#0d0d0d", hov: "#161616", line: "#222222", fg: "#f2f2f2", dim: "#8c8c8c", field: "#070707", light: false },
    Theme { id: "frost", name: "Frost", bg: "#242933", tab: "#2e3440", hov: "#353c4a", line: "#434c5e", fg: "#eceff4", dim: "#a3abbb", field: "#262b35", light: false },
    Theme { id: "violet", name: "Violet", bg: "#1b1823", tab: "#282433", hov: "#312c3e", line: "#3d374d", fg: "#f1edf8", dim: "#a59db5", field: "#1e1b27", light: false },
    Theme { id: "slate", name: "Slate", bg: "#0f1419", tab: "#1a2129", hov: "#212a33", line: "#2c3640", fg: "#e7edf3", dim: "#8d9aa7", field: "#121920", light: false },
    Theme { id: "plum", name: "Plum", bg: "#1a1016", tab: "#2a1a24", hov: "#33202c", line: "#43293a", fg: "#f6e8f0", dim: "#b391a5", field: "#1e1219", light: false },    Theme { id: "midnight", name: "Midnight", bg: "#0f0f13", tab: "#1d1d24", hov: "#17171d", line: "#2a2a33", fg: "#ececf1", dim: "#8b8b96", field: "#131318", light: false },
    Theme { id: "graphite", name: "Graphite", bg: "#141414", tab: "#232323", hov: "#1c1c1c", line: "#333333", fg: "#efefef", dim: "#9a9a9a", field: "#181818", light: false },
    Theme { id: "ocean", name: "Ocean", bg: "#0a111d", tab: "#14203a", hov: "#101a2d", line: "#22324f", fg: "#e6edf7", dim: "#8a9ab3", field: "#0d1626", light: false },
    Theme { id: "forest", name: "Forest", bg: "#0c130f", tab: "#17231b", hov: "#111b15", line: "#253629", fg: "#e6f0e8", dim: "#8da394", field: "#0f1813", light: false },
    Theme { id: "rose", name: "Rose", bg: "#160e13", tab: "#291922", hov: "#1f131a", line: "#3b2531", fg: "#f6e9ef", dim: "#b08a9b", field: "#1b1117", light: false },
    Theme { id: "mocha", name: "Mocha", bg: "#191411", tab: "#29211c", hov: "#211b17", line: "#3a2f28", fg: "#f1e8e1", dim: "#a6978a", field: "#1e1814", light: false },
    Theme { id: "light", name: "Light", bg: "#dcdfe5", tab: "#f6f7f9", hov: "#e7e9ed", line: "#cfd3da", fg: "#1c1d22", dim: "#666a74", field: "#ffffff", light: true },
    Theme { id: "sakura", name: "Sakura", bg: "#f3e6ea", tab: "#fcf5f7", hov: "#f4e9ed", line: "#e6d2d9", fg: "#2b1f24", dim: "#806a73", field: "#ffffff", light: true },
    Theme { id: "mint", name: "Mint", bg: "#e1efe8", tab: "#f5fbf8", hov: "#e9f4ef", line: "#cfe2d8", fg: "#1a2620", dim: "#5f7468", field: "#ffffff", light: true },
    Theme { id: "sky", name: "Sky", bg: "#dfe9f5", tab: "#f6f9fd", hov: "#e8eff8", line: "#cddbeb", fg: "#18212c", dim: "#5c6b7d", field: "#ffffff", light: true },    Theme { id: "paper", name: "Paper", bg: "#e8e2d6", tab: "#f8f4ec", hov: "#efe9de", line: "#d8d0c2", fg: "#2a2520", dim: "#7a7064", field: "#fffdf8", light: true },
];

pub fn theme(id: &str) -> &'static Theme {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

pub fn acc_fg(accent: &str) -> &'static str {
    let (r, g, b, _) = hex_rgba(accent);
    let lum = 0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64;
    if lum > 160.0 { "#141418" } else { "#fff" }
}

pub fn css_vars(t: &Theme, accent: &str) -> String {
    format!(
        "--bg:{};--tab:{};--hov:{};--line:{};--fg:{};--dim:{};--field:{};--acc:{};--sh:{};--sel:{};--fieldf:{};--accfg:{}",
        t.bg,
        t.tab,
        t.hov,
        t.line,
        t.fg,
        t.dim,
        t.field,
        accent,
        if t.light { "#0000000f" } else { "#ffffff1a" },
        if t.light { "#ffffff" } else { "color-mix(in srgb,var(--tab),#fff 11%)" },
        if t.light { "#ffffff" } else { "color-mix(in srgb,var(--field),#fff 14%)" },
        acc_fg(accent)
    )
}

pub fn hex_rgba(h: &str) -> (u8, u8, u8, u8) {
    let h = h.trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    (p(0), p(2), p(4), 255)
}

pub const TOOLBAR: &str = r###"<!doctype html><html><head><meta charset="utf-8"><style>
:root{--bg:#1c1b22;--tab:#2b2a33;--hov:#35343a;--line:#3a3944;--fg:#fbfbfe;--dim:#a8a7b0;--field:#1c1b22;--fieldf:#42414d;--sel:#42414d;--acc:#00acff;--sh:#ffffff1a}
*{box-sizing:border-box;margin:0;padding:0;user-select:none;-webkit-user-drag:none}
html,body{height:100%;overflow:hidden;background:var(--bg);color:var(--fg);font:13px var(--uif,"Segoe UI Variable Text","Segoe UI",sans-serif)}
.ic{font-family:"Segoe Fluent Icons","Segoe MDL2 Assets";font-style:normal;line-height:1;display:inline-block}
#top{display:flex;height:42px;align-items:center;padding-left:4px}
#tabs{position:relative;display:flex;flex:0 1 auto;min-width:0;max-width:calc(100% - 190px);height:42px;padding:4px 2px;gap:2px;overflow:hidden;align-items:stretch}
.tab{position:relative;display:flex;align-items:center;gap:8px;flex:0 1 225px;width:225px;min-width:40px;padding:0 4px 0 10px;border-radius:5px;color:var(--fg);opacity:.86;transition:background .1s}
.tab:hover{background:var(--sh);opacity:1}
.tab.on{background:var(--sel);opacity:1;box-shadow:0 0 0 1px var(--line),0 1px 4px rgba(0,0,0,.35)}
.tab.pv .tt{font-style:italic}
.tab.sp::after{content:"";position:absolute;left:10px;right:10px;bottom:2px;height:2px;border-radius:1px;background:var(--acc);opacity:.85}
.tab.mi .tt{opacity:.6}
.tab.pv .fav{color:#c69cff}
.tab.drag{opacity:.9;z-index:5;transition:none}
.sep{display:none}
.fav{width:16px;height:16px;flex:none;display:flex;align-items:center;justify-content:center;font-size:13px}
.fav img{width:16px;height:16px}
.spin{width:12px;height:12px;border-radius:50%;border:2px solid var(--sh);border-top-color:var(--acc);animation:r .8s linear infinite}
@keyframes r{to{transform:rotate(360deg)}}
.tt{flex:1;min-width:0;white-space:nowrap;overflow:hidden;font-size:12.5px;-webkit-mask-image:linear-gradient(90deg,#000 calc(100% - 18px),transparent)}
.au{width:20px;height:20px;flex:none;border-radius:4px;display:flex;align-items:center;justify-content:center;font-size:11px;color:var(--fg)}
.au:hover{background:var(--sh)}
.x{width:22px;height:22px;flex:none;border-radius:4px;display:flex;align-items:center;justify-content:center;color:var(--fg);font-size:9px;opacity:0}
.tab:hover .x,.tab.on .x{opacity:.75}
.x:hover{background:var(--sh);opacity:1!important}
.tab.small .tt,.tab.small .x{display:none}
.tab.pin{flex:0 0 40px;width:40px;min-width:40px;justify-content:center;padding:0}
.tab.pin .tt,.tab.pin .x,.tab.pin .au{display:none}
.tab.pin.au1::before{content:"";position:absolute;right:6px;top:6px;width:6px;height:6px;border-radius:50%;background:var(--acc)}
#dl{position:relative}
#dl .ring{position:absolute;left:3px;top:3px;width:26px;height:26px;border-radius:50%;background:conic-gradient(var(--acc) var(--p,0%),var(--sh) 0);-webkit-mask:radial-gradient(circle,transparent 11px,#000 11.5px);display:none}
#dl.act .ring{display:block}
#dl.ok{animation:dlok 1.4s ease}
@keyframes dlok{20%,60%{background:color-mix(in srgb,var(--acc) 30%,transparent)}}
#dl.pop .ic{animation:dlpop .6s ease}
@keyframes dlpop{30%{transform:translateY(4px)}60%{transform:translateY(-2px)}}
.tab.small{justify-content:center;padding:0}
#add{width:30px;height:30px;border-radius:5px;display:flex;align-items:center;justify-content:center;color:var(--fg);opacity:.85;font-size:12px;flex:none;margin-left:2px}
#add:hover{background:var(--sh);opacity:1}
#spacer{flex:1;align-self:stretch}
#wc{display:flex;align-self:flex-start;height:34px}
.wc{width:46px;height:34px;display:flex;align-items:center;justify-content:center;font-size:10px;color:var(--fg);opacity:.85}
.wc:hover{background:var(--sh);opacity:1}
#cls:hover{background:#c42b1c;color:#fff}
#nav{position:relative;display:flex;align-items:center;justify-content:center;gap:2px;height:42px;padding:0 6px;background:var(--tab);border-bottom:1px solid var(--line)}
.nb{width:32px;height:32px;border-radius:5px;display:flex;align-items:center;justify-content:center;color:var(--fg);font-size:15px;flex:none}
.nb:hover{background:var(--sh)}
.nb:active{background:color-mix(in srgb,var(--fg) 18%,transparent)}
.nb.off{opacity:.35;pointer-events:none}
#addrw{position:relative;flex:1;height:32px;margin:0 6px;max-width:1100px}
#addr{width:100%;height:100%;border-radius:5px;border:1px solid transparent;background:var(--field);color:var(--fg);padding:0 70px 0 34px;font:14px var(--uif,"Segoe UI Variable Text","Segoe UI",sans-serif);outline:none;user-select:text}
#addr:hover{border-color:var(--line)}
#addr:focus{border-color:transparent;outline:2px solid var(--acc);outline-offset:-1px;background:var(--fieldf)}
#addr.pf{color:transparent;caret-color:transparent}
#addr::placeholder{color:var(--dim)}
#lock{position:absolute;left:11px;top:50%;transform:translateY(-50%);color:var(--dim);font-size:12px;pointer-events:none}
#pretty{position:absolute;left:35px;right:70px;top:0;bottom:0;display:flex;align-items:center;pointer-events:none;white-space:nowrap;overflow:hidden;font-size:14px;color:var(--dim)}
#pretty b{font-weight:400;color:var(--fg)}
#addr:focus~#pretty{display:none}
#inbox{position:absolute;right:3px;top:3px;bottom:3px;display:flex;gap:1px}
.ib{height:26px;min-width:28px;padding:0 6px;border-radius:4px;display:flex;align-items:center;justify-content:center;color:var(--fg);opacity:.8;font-size:13px}
.ib:hover{background:var(--sh);opacity:1}
.ib.on{color:var(--acc);opacity:1}
#shield.off{opacity:.35}
#vpn{font-size:15px}
#vpn.voff,#vpn.verr{color:#ff6a75}
#vpn.von{color:#54ffbd}
#vpn.vbusy{color:#ffd567}
#vpn.vbusy .ic{animation:pulse 1s ease-in-out infinite}
@keyframes pulse{50%{opacity:.3}}
#prog{position:absolute;left:0;bottom:-1px;height:2px;width:0;opacity:0;background:var(--acc)}#bm{display:none;align-items:center;gap:2px;height:32px;padding:0 10px 4px;background:var(--tab);overflow:hidden}
body.bm #bm{display:flex}
.bmi{display:flex;align-items:center;gap:6px;height:26px;max-width:180px;padding:0 9px;border-radius:7px;color:var(--fg);font-size:12px;opacity:.85;flex:none}
.bmi:hover{background:var(--sh);opacity:1}
.bmi img{width:14px;height:14px;border-radius:3px}
.bmi span{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#bmempty{color:var(--dim);font-size:12px;padding-left:4px}
#toast{position:fixed;right:58px;top:46px;height:30px;padding:0 14px;border-radius:8px;background:var(--field);border:1px solid var(--line);color:var(--fg);font-size:12px;display:flex;align-items:center;opacity:0;transform:translateY(-6px);transition:opacity .2s,transform .2s;pointer-events:none;z-index:20}
#toast.show{opacity:1;transform:none;pointer-events:auto;cursor:default}
.edge{position:fixed;z-index:9}
.n{top:0;left:8px;right:8px;height:4px;cursor:n-resize}
.w{top:0;left:0;bottom:0;width:5px;cursor:w-resize}
.e{top:0;right:0;bottom:0;width:5px;cursor:e-resize}
.nw{top:0;left:0;width:8px;height:8px;cursor:nw-resize}
.ne{top:0;right:0;width:8px;height:8px;cursor:ne-resize}
body.max .edge{display:none}
</style></head><body>
<div class="edge n" data-r="n"></div><div class="edge w" data-r="w"></div><div class="edge e" data-r="e"></div><div class="edge nw" data-r="nw"></div><div class="edge ne" data-r="ne"></div>
<div id="top"><div id="tabs"></div><div id="add" title="New tab (Ctrl+T)"><i class="ic">&#xE710;</i></div><div id="spacer"></div>
<div id="wc"><div class="wc" id="min"><i class="ic">&#xE921;</i></div><div class="wc" id="max"><i class="ic" id="maxi">&#xE922;</i></div><div class="wc" id="cls"><i class="ic">&#xE8BB;</i></div></div></div>
<div id="nav">
<div class="nb" id="back" title="Back (Alt+Left)"><i class="ic">&#xE72B;</i></div>
<div class="nb" id="fwd" title="Forward (Alt+Right)"><i class="ic">&#xE72A;</i></div>
<div class="nb" id="rl" title="Reload (F5)"><i class="ic" id="rli">&#xE72C;</i></div>
<div id="addrw"><i class="ic" id="lock">&#xE721;</i><input id="addr" spellcheck="false" autocomplete="off"><div id="pretty"></div>
<div id="inbox"><div class="ib" id="shield" title="Ad blocker"><i class="ic">&#xEA18;</i></div><div class="ib" id="star" title="Bookmark (Ctrl+D)"><i class="ic" id="stari">&#xE734;</i></div></div></div>
<div class="nb" id="split" title="Exit split view (Ctrl+Shift+S)" style="display:none"><i class="ic">&#xE89A;</i></div>
<div class="nb" id="dl" title="Downloads (Ctrl+J)" style="display:none"><i class="ring"></i><i class="ic">&#xE896;</i></div>
<div class="nb voff" id="vpn" title="VPN"><i class="ic">&#xE72E;</i></div>
<div class="nb" id="menu" title="Open menu"><i class="ic">&#xE700;</i></div>
<div id="prog"></div>
</div>
<div id="bm"></div>
<div id="toast"></div>
<script>
const $=i=>document.getElementById(i),send=m=>window.ipc.postMessage(m);
const addr=$('addr'),pretty=$('pretty'),prog=$('prog'),tabsEl=$('tabs');
let S={tabs:[],active:0,url:'',loading:false,max:false},lastTabs='',lastBm='',wasLoading=false,progT=0,typed=false;
function esc(s){return String(s==null?'':s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
function keyCmd(e){const k=e.key.toLowerCase(),c=e.ctrlKey||e.metaKey,s=e.shiftKey;
 if(c&&s&&k==='t')return'reopen';if(c&&s&&k==='n')return'private';if(c&&s&&k==='b')return'bmbar';if(c&&s&&k==='delete')return'cleardata';if(c&&s&&k==='s')return'split';
 if(c&&k==='t')return'new';if(c&&k==='w')return'closecur';if(c&&k==='d')return'star';if(c&&k==='h')return'history';if(c&&k==='j')return'downloads';if(c&&k==='f')return'find';
 if(c&&(k==='l'||k==='e'||k==='k'))return'focus';if(c&&k==='tab')return s?'prev':'next';
 if(c&&k>='1'&&k<='9')return'tabn:'+k;if(e.altKey&&k==='arrowleft')return'back';if(e.altKey&&k==='arrowright')return'fwd';
 if(k==='f11')return'fs';if(k==='f5'||(c&&k==='r'))return'reload';if(e.altKey&&k==='home')return'home';return''}
document.addEventListener('keydown',e=>{if(e.target===addr&&['ArrowDown','ArrowUp','Enter','Escape'].includes(e.key))return;const c=keyCmd(e);if(c){e.preventDefault();send(c);return}
 const k=e.key.toLowerCase();if((e.ctrlKey&&['p','s','o','u','+','-','=','0','g'].includes(k))||k==='f3'||k==='f12'||k==='f7')e.preventDefault()},true);
document.addEventListener('wheel',e=>{if(e.ctrlKey)e.preventDefault()},{passive:false});
document.addEventListener('contextmenu',e=>{if(e.target!==addr)e.preventDefault()});
document.addEventListener('mousedown',e=>{hovCancel();if(e.target.closest('#vpn,#shield,#menu,#star,#dl'))return;send('dismiss')});
document.querySelectorAll('.edge').forEach(d=>d.addEventListener('mousedown',e=>{if(e.button===0){e.preventDefault();send('resize:'+d.dataset.r)}}));
$('top').addEventListener('mousedown',e=>{if(e.button!==0)return;const t=e.target;if(t.id==='top'||t.id==='spacer'||t.id==='tabs'){e.preventDefault();send(e.detail===2?'max':'drag')}});
$('add').onclick=()=>send('new');$('min').onclick=()=>send('min');$('max').onclick=()=>send('max');$('cls').onclick=()=>send('quit');
$('back').onclick=()=>send('back');$('fwd').onclick=()=>send('fwd');$('rl').onclick=()=>send('reload');
const at=(id,dy)=>{const r=$(id).getBoundingClientRect();return Math.round(r.left)+':'+Math.round(r.right)+':'+Math.round(r.bottom+(dy||4))};
$('menu').onclick=()=>send('panel:menu:'+at('menu'));$('vpn').onclick=()=>send('panel:vpn:'+at('vpn'));$('shield').onclick=()=>send('panel:shield:'+at('shield'));$('star').onclick=()=>send('star');
$('toast').onclick=()=>send('toast');$('split').onclick=()=>send('split');$('dl').onclick=()=>send('panel:dl:'+at('dl'));
function openDl(){send('panel:dl:'+at($('dl').style.display==='none'?'menu':'dl'))}
let dlSeq=null,dlOk=null;
let hovT=0,hovI=-1,hovOn=false;
function hovCancel(){clearTimeout(hovT);if(hovOn){hovOn=false;send('tabhovx')}hovI=-1}
tabsEl.addEventListener('mouseover',e=>{const t=e.target.closest('.tab');if(!t||drag)return;const i=+t.dataset.i;if(i===hovI)return;hovI=i;clearTimeout(hovT);
 hovT=setTimeout(()=>{if(drag||!t.isConnected)return;const r=t.getBoundingClientRect();hovOn=true;send('tabhov:'+i+':'+Math.round(r.left)+':'+Math.round(r.bottom+6))},hovOn?40:600)});
tabsEl.addEventListener('mouseleave',hovCancel);
function setLook(css){let s=document.getElementById('look');if(!s){s=document.createElement('style');s.id='look';document.head.appendChild(s)}s.textContent=css||''}
let drag=null;
tabsEl.addEventListener('mousedown',e=>{const t=e.target.closest('.tab');if(!t)return;const i=+t.dataset.i;
 if(e.button===1){e.preventDefault();send('close:'+i);return}
 if(e.button!==0||e.target.closest('.x')||e.target.closest('.au'))return;
 send('tab:'+i);drag={i,x:e.clientX,el:t,moved:false,to:i}});
document.addEventListener('mousemove',e=>{if(!drag)return;const dx=e.clientX-drag.x;if(!drag.moved&&Math.abs(dx)<6)return;drag.moved=true;drag.el.classList.add('drag');drag.el.style.transform='translateX('+dx+'px)';
 const list=[...tabsEl.querySelectorAll('.tab')];let to=drag.i;list.forEach((t,j)=>{if(j===drag.i)return;const r=t.getBoundingClientRect(),mid=r.left+r.width/2;if(j>drag.i&&e.clientX>mid)to=Math.max(to,j);if(j<drag.i&&e.clientX<mid)to=Math.min(to,j)});drag.to=to});
document.addEventListener('mouseup',()=>{if(!drag)return;const d=drag;drag=null;d.el.classList.remove('drag');d.el.style.transform='';if(d.moved&&d.to!==d.i){lastTabs='';send('move:'+d.i+':'+d.to)}});
tabsEl.addEventListener('click',e=>{const x=e.target.closest('.x');if(x){send('close:'+x.dataset.x);return}const a=e.target.closest('.au');if(a)send('mute:'+a.dataset.a)});
tabsEl.addEventListener('contextmenu',e=>{const t=e.target.closest('.tab');if(!t)return;e.preventDefault();send('panel:tab:'+e.clientX+':'+(e.clientX+1)+':'+e.clientY+':'+t.dataset.i)});
tabsEl.addEventListener('auxclick',e=>e.preventDefault());
$('bm').addEventListener('click',e=>{const b=e.target.closest('.bmi');if(b)send('open:'+b.dataset.u)});
$('bm').addEventListener('auxclick',e=>{const b=e.target.closest('.bmi');if(b&&e.button===1){e.preventDefault();send('opennew:'+b.dataset.u)}});
$('bm').addEventListener('contextmenu',e=>{const b=e.target.closest('.bmi');if(!b)return;e.preventDefault();send('panel:bm:'+e.clientX+':'+(e.clientX+1)+':'+e.clientY+':'+b.dataset.i)});
function addrRect(){const r=$('addrw').getBoundingClientRect();return Math.round(r.left)+':'+Math.round(r.top)+':'+Math.round(r.width)+':'+Math.round(r.bottom)}
addr.addEventListener('input',()=>{typed=true;send('type:'+addrRect()+':'+addr.value)});
addr.addEventListener('keydown',e=>{if(e.key==='ArrowDown'||e.key==='ArrowUp'){e.preventDefault();send('sel:'+(e.key==='ArrowDown'?1:-1))}
 if(e.key==='Enter'){e.preventDefault();send((e.altKey?'gonew:':'go:')+addr.value);typed=false;addr.blur()}
 if(e.key==='Escape'){addr.value=S.url;typed=false;send('esc');addr.select()}});
addr.addEventListener('focus',()=>{addr.classList.remove('pf');setTimeout(()=>addr.select(),0)});
addr.addEventListener('blur',()=>{typed=false;addr.value=S.url;showPretty();send('blur')});
window.addEventListener('blur',()=>{if(document.activeElement===addr){addr.blur()}send('blur')});
function setSel(u){addr.value=u;addr.setSelectionRange(u.length,u.length)}
function showPretty(){const u=S.url;let icon='',html='';
 const m=u.match(/^(https?):\/\/([^\/?#]+)(.*)$/i);
 if(m){icon=m[1].toLowerCase()==='https'?'':'';const host=m[2].replace(/^www\./,'');html=(m[1].toLowerCase()==='http'?'<span>http://</span>':'')+'<b>'+esc(host)+'</b>'+esc(m[3]==='/'?'':m[3])}
 else if(u.startsWith('brust://')||u.startsWith('rb://')){icon='';html='<b>'+esc(u)+'</b>'}
 else if(u)html='<b>'+esc(u)+'</b>';
 $('lock').textContent=icon;pretty.innerHTML=html;addr.classList.toggle('pf',!!html&&document.activeElement!==addr)}
function globe(){const i=document.createElement('i');i.className='ic';i.textContent='';return i}
function progress(l){if(l&&!wasLoading){clearTimeout(progT);prog.style.transition='none';prog.style.width='0';prog.style.opacity='1';prog.offsetWidth;prog.style.transition='width 8s cubic-bezier(.1,.7,.2,1),opacity .3s';prog.style.width='88%'}
 else if(!l&&wasLoading){prog.style.transition='width .2s ease,opacity .35s ease .2s';prog.style.width='100%';prog.style.opacity='0';progT=setTimeout(()=>{prog.style.transition='none';prog.style.width='0'},700)}wasLoading=l}
let toastT=0;function toast(t){const el=$('toast');el.textContent=t;el.classList.add('show');clearTimeout(toastT);toastT=setTimeout(()=>el.classList.remove('show'),3200)}
function render(s){S=s;if(s.theme)document.documentElement.style.cssText=s.theme;document.body.classList.toggle('max',s.max);document.body.classList.toggle('bm',!!s.bm);$('maxi').textContent=s.max?'':'';
 const j=JSON.stringify(s.tabs)+s.active;if(j!==lastTabs&&!drag){lastTabs=j;const small=s.tabs.length>9;
  tabsEl.innerHTML=s.tabs.map((x,i)=>'<div class="tab'+(i===s.active?' on':'')+(x.pn?' pin':'')+(x.pn&&x.a?' au1':'')+(x.s?' sp':'')+(x.mi?' mi':'')+(x.p?' pv':'')+(small&&i!==s.active?' small':'')+'" data-i="'+i+'"><span class="sep"></span><span class="fav">'+(x.l?'<i class="spin"></i>':(x.f?'<img src="'+esc(x.f)+'">':'<i class="ic">'+(x.p?'':'')+'</i>'))+'</span><span class="tt">'+esc(x.t)+'</span>'+((x.a||x.m)?'<span class="au" data-a="'+i+'" title="'+(x.m?'Unmute':'Mute')+' tab"><i class="ic">'+(x.m?'':'')+'</i></span>':'')+'<span class="x" data-x="'+i+'"><i class="ic"></i></span></div>').join('');
  tabsEl.querySelectorAll('img').forEach(im=>im.onerror=()=>im.replaceWith(globe()))}
 $('rli').textContent=s.loading?'':'';$('rl').title=s.loading?'Stop':'Reload (F5)';
 $('back').classList.toggle('off',!s.back);$('fwd').classList.toggle('off',!s.fwd);
 $('star').classList.toggle('on',!!s.star);$('stari').textContent=s.star?'':'';$('star').style.display=s.internal?'none':'';
 const sh=s.shield||{};$('shield').classList.toggle('off',!sh.on);$('shield').style.display=s.internal?'none':'';
 $('shield').title=sh.on?'Ad blocker is on':'Ad blocker is off';
 const dd=s.dl||{};const de=$('dl');de.style.display=dd.show?'':'none';de.classList.toggle('act',dd.act>0);de.style.setProperty('--p',Math.max(0,dd.pct||0)+'%');
 de.title=dd.act>0?'Downloading '+dd.act+(dd.act===1?' file':' files')+(dd.pct>=0?' ('+dd.pct+'%)':''):'Downloads (Ctrl+J)';
 if(dlSeq!==null&&dd.seq>dlSeq){de.classList.remove('pop');de.offsetWidth;de.classList.add('pop');if(dd.auto)send('panel:dl:'+at('dl'))}dlSeq=dd.seq||0;
 if(dlOk!==null&&dd.ok>dlOk){de.classList.remove('ok');de.offsetWidth;de.classList.add('ok')}dlOk=dd.ok||0;
 const v=s.vpn||{};const ve=$('vpn');const st=v.mode==='off'?'off':v.state==='on'?'on':v.state==='error'?'err':'busy';ve.className='nb v'+st;
 const fk=v.mode!=='off'&&v.cc&&v.cc!=='any'?v.cc:'';
 ve.title=v.mode==='off'?'VPN is off':v.state==='on'?'VPN on'+(fk?' ('+fk.toUpperCase()+')':''):v.state==='error'?'VPN: '+(v.msg||'error'):'VPN connecting '+(v.pct||0)+'%';
 if(s.bm){const bj=JSON.stringify(s.bm);if(bj!==lastBm){lastBm=bj;$('bm').innerHTML=s.bm.length?s.bm.map((b,i)=>'<div class="bmi" data-i="'+i+'" data-u="'+esc(b.u)+'" title="'+esc(b.t||b.u)+'\n'+esc(b.u)+'"><img src="'+esc(b.f)+'"><span>'+esc(b.t||b.h)+'</span></div>').join(''):'<span id="bmempty">Press Ctrl+D or the star to add bookmarks here</span>';$('bm').querySelectorAll('img').forEach(im=>im.onerror=()=>im.replaceWith(globe()))}}
 addr.placeholder='Search '+(s.engine||'DuckDuckGo')+' or type a web address';$('split').style.display=s.split?'':'none';if(s.look!==undefined&&s.look!==window.__look){window.__look=s.look;setLook(s.look)}
 if(document.activeElement!==addr){addr.value=s.url;showPretty()}else if(!typed){addr.value=s.url}progress(s.loading)}
function focusAddr(){addr.focus()}
send('ready');
</script></body></html>"###;

pub const PAGE: &str = r###"(()=>{if(window.top!==window)return;
const post=m=>{try{window.ipc.postMessage(m)}catch(e){}};
const cfg=window.__rb||{};const host=location.hostname.replace(/^www\./,'');const allowed=(cfg.allow||[]).includes(host);
function keyCmd(e){const k=(e.key||'').toLowerCase(),c=e.ctrlKey||e.metaKey,s=e.shiftKey;
 if(c&&s&&k==='t')return'reopen';if(c&&s&&k==='n')return'private';if(c&&s&&k==='b')return'bmbar';if(c&&s&&k==='delete')return'cleardata';if(c&&s&&k==='s')return'split';
 if(c&&!s&&k==='t')return'new';if(c&&k==='w')return'closecur';if(c&&!s&&k==='d')return'star';if(c&&!s&&k==='h')return'history';if(c&&!s&&k==='j')return'downloads';if(c&&!s&&k==='f')return'find';
 if(c&&(k==='l'||k==='e'||k==='k'))return'focus';if(c&&k==='tab')return s?'prev':'next';
 if(c&&!s&&!e.altKey&&k>='1'&&k<='9')return'tabn:'+k;if(e.altKey&&k==='arrowleft')return'back';if(e.altKey&&k==='arrowright')return'fwd';
 if(k==='f11')return'fs';if(e.altKey&&k==='home')return'home';if(k==='escape')return'esc';if((c&&s&&k==='r')||(c&&k==='f5'))return'hardreload';if(e.altKey&&s&&k==='d')return'dup';if(c&&k==='m')return'mute';return''}
window.addEventListener('keydown',e=>{const c=keyCmd(e);if(c==='esc'){post('key:esc');return}if(c){e.preventDefault();e.stopImmediatePropagation();post('key:'+c)}},true);
window.addEventListener('mousedown',()=>post('key:dismiss'),true);
document.addEventListener('fullscreenchange',()=>post('fs:'+(document.fullscreenElement?1:0)));
if(!/^https?:$/.test(location.protocol)||location.hostname.startsWith('rb.')||allowed)return;
if(cfg.cos){const css='ins.adsbygoogle,[id^="google_ads_iframe"],[id^="div-gpt-ad"],[id^="taboola-"],.trc_related_container,.OUTBRAIN,[data-google-query-id],amp-ad,amp-embed[type="taboola"],iframe[src*="doubleclick.net"],iframe[src*="googlesyndication"],[aria-label="Advertisement"],.adsbox,.ad-container[data-ad],div[id^="ad_slot"],div[class^="ad-slot"],.GoogleActiveViewElement{display:none!important}';
 const add=()=>{const s=document.createElement('style');s.textContent=css;(document.head||document.documentElement).appendChild(s)};if(document.documentElement)add();else document.addEventListener('DOMContentLoaded',add)}
if(cfg.yt&&/(^|\.)youtube\.com$/.test(location.hostname)){
 const css='ytd-ad-slot-renderer,ytd-in-feed-ad-layout-renderer,ytd-promoted-sparkles-web-renderer,ytd-display-ad-renderer,ytd-banner-promo-renderer,ytd-statement-banner-renderer,ytd-companion-slot-renderer,ytd-player-legacy-desktop-watch-ads-renderer,#player-ads,#masthead-ad,.ytp-ad-overlay-container,ytd-rich-item-renderer:has(ytd-ad-slot-renderer),ytd-search-pyv-renderer,tp-yt-paper-dialog:has(#feedback.ytd-enforcement-message-view-model){display:none!important}';
 const add=()=>{const s=document.createElement('style');s.textContent=css;(document.head||document.documentElement).appendChild(s)};if(document.documentElement)add();else document.addEventListener('DOMContentLoaded',add);
 let inAd=false,pm=false,pr=1;
 setInterval(()=>{const p=document.querySelector('.html5-video-player');const v=p&&p.querySelector('video');const ad=!!p&&p.classList.contains('ad-showing');
  if(ad&&v){if(!inAd){inAd=true;pm=v.muted;pr=v.playbackRate>=16?1:v.playbackRate}v.muted=true;v.playbackRate=16;if(isFinite(v.duration)&&v.duration>0)v.currentTime=Math.max(v.duration-0.1,0);
   document.querySelectorAll('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button,.ytp-ad-skip-button-slot button').forEach(b=>b.click())}
  else if(inAd&&v){inAd=false;v.muted=pm;v.playbackRate=pr}},250)}
})();"###;

pub const GPC: &str = r###"(()=>{try{Object.defineProperty(Navigator.prototype,'globalPrivacyControl',{get:()=>true,configurable:true});Object.defineProperty(Navigator.prototype,'doNotTrack',{get:()=>'1',configurable:true})}catch(e){}})();"###;

pub const FINGERPRINT: &str = r###"(()=>{
const seed=(Math.random()*4294967296)>>>0;let s=seed;const rnd=()=>{s^=s<<13;s^=s>>>17;s^=s<<5;return (s>>>0)/4294967296};
const def=(o,k,v)=>{try{Object.defineProperty(o,k,{get:()=>v,configurable:true})}catch(e){}};
def(Navigator.prototype,'hardwareConcurrency',4);def(Navigator.prototype,'deviceMemory',8);
const noise=d=>{for(let i=0;i<d.length;i+=4){if(rnd()<0.08){d[i]^=1}}};
const gid=CanvasRenderingContext2D.prototype.getImageData;
CanvasRenderingContext2D.prototype.getImageData=function(){const r=gid.apply(this,arguments);try{noise(r.data)}catch(e){}return r};
const dirty=c=>{try{const x=c.getContext('2d');if(!x||c.width<2||c.height<2)return;const w=Math.min(c.width,16),h=Math.min(c.height,16);const r=gid.call(x,0,0,w,h);noise(r.data);x.putImageData(r,0,0)}catch(e){}};
const tdu=HTMLCanvasElement.prototype.toDataURL;HTMLCanvasElement.prototype.toDataURL=function(){dirty(this);return tdu.apply(this,arguments)};
const tb=HTMLCanvasElement.prototype.toBlob;HTMLCanvasElement.prototype.toBlob=function(){dirty(this);return tb.apply(this,arguments)};
const gp=k=>{const o=k.prototype.getParameter;k.prototype.getParameter=function(p){if(p===37445)return 'Google Inc.';if(p===37446)return 'ANGLE (Generic GPU)';return o.call(this,p)}};
if(window.WebGLRenderingContext)gp(WebGLRenderingContext);if(window.WebGL2RenderingContext)gp(WebGL2RenderingContext);
if(window.AudioBuffer){const gc=AudioBuffer.prototype.getChannelData;AudioBuffer.prototype.getChannelData=function(){const d=gc.apply(this,arguments);try{for(let i=0;i<d.length;i+=97)d[i]+=(rnd()-0.5)*1e-7}catch(e){}return d}}
if(navigator.getBattery)def(Navigator.prototype,'getBattery',undefined);
})();"###;
pub const COOKIES: &str = r###"(()=>{const mode=window.__rbck;if(!mode||!/^https?:$/.test(location.protocol)||location.hostname.startsWith('rb.'))return;
const post=m=>{try{window.ipc.postMessage(m)}catch(e){}};
const R=['#onetrust-reject-all-handler','.ot-pc-refuse-all-handler','#CybotCookiebotDialogBodyButtonDecline','#CybotCookiebotDialogBodyLevelButtonLevelOptinDeclineAll','#didomi-notice-disagree-button','.didomi-continue-without-agreeing','.qc-cmp2-summary-buttons button[mode="secondary"]','.sp_choice_type_13','.fc-cta-do-not-consent','#uc-btn-deny-banner','[data-testid="uc-deny-all-button"]','.cky-btn-reject','#cookiescript_reject','.cmplz-deny','.osano-cm-denyAll','.iubenda-cs-reject-btn','#truste-consent-required','#W0wltc','button[aria-label="Reject all"]','button[aria-label="Reject All"]','.cc-deny','#cookie-reject','#reject-all-cookies','[data-cookiebanner="reject_button"]'];
const A=['#onetrust-accept-btn-handler','#CybotCookiebotDialogBodyLevelButtonLevelOptinAllowAll','#CybotCookiebotDialogBodyButtonAccept','#didomi-notice-agree-button','.qc-cmp2-summary-buttons button[mode="primary"]','.sp_choice_type_11','.fc-cta-consent','#uc-btn-accept-banner','[data-testid="uc-accept-all-button"]','.cky-btn-accept','#cookiescript_accept','.cmplz-accept','.osano-cm-accept-all','.iubenda-cs-accept-btn','#truste-consent-button','#L2AGLb','button[aria-label="Accept all"]','button[aria-label="Accept All"]','.cc-allow','.cc-dismiss','#cookie-accept','#accept-all-cookies','[data-cookiebanner="accept_button"]'];
const RT=/^(reject|decline|deny|refuse|disagree)( all| additional| optional| non[- ]essential| everything)?( cookies)?$|^(only |use )?(strictly )?(necessary|essential|required)( cookies)?( only)?$|^continue without (accepting|agreeing)$|^(alle )?ablehnen$|^nur (notwendige|erforderliche)( cookies)?$|^(tout )?refuser( tout)?$|^rechazar( todo| todas)?$|^rifiuta( tutto)?$|^(alles )?weigeren$/i;
const AT=/^(accept|allow|agree)( all| everything)?( cookies)?$|^i (agree|accept)$|^(ok|okay|got it)$|^accept and (close|continue)$|^(alle )?(cookies )?akzeptieren$|^(tout )?accepter( tout)?$|^aceptar( todo| todas)?$|^accetta( tutto)?$|^(alles )?accepteren$/i;
const roots=()=>{const r=[document];for(const s of ['#usercentrics-root','#usercentrics-cmp-ui','#cmpwrapper','#cmpbox']){const h=document.querySelector(s);if(h&&h.shadowRoot)r.push(h.shadowRoot)}return r};
const vis=e=>{const r=e.getBoundingClientRect();if(r.width<2||r.height<2)return false;const s=getComputedStyle(e);return s.visibility!=='hidden'&&s.display!=='none'&&+s.opacity>0.05};
const ctx=e=>{for(let p=e,i=0;p&&i<9;p=p.parentElement||(p.getRootNode&&p.getRootNode().host),i++){const c=typeof p.className==='string'?p.className:'';if(/cookie|consent|gdpr|privacy|cmp/i.test((p.id||'')+' '+c))return true;if(i>=2&&p.innerText&&p.innerText.length<4000&&/cookie|consent/i.test(p.innerText))return true}return false};
let clicks=0,busy=false;
const click=e=>{clicks++;busy=true;try{e.click()}catch(x){}post('ck:1');setTimeout(()=>{busy=false},1500)};
function scan(){if(busy||clicks>=2)return;
 for(const root of roots()){for(const s of (mode==='accept'?A:R)){const e=root.querySelector(s);if(e&&vis(e)){click(e);return}}}
 for(const root of roots()){for(const b of root.querySelectorAll('button,[role=button],a[role=button],input[type=button],input[type=submit]')){const t=(b.innerText||b.value||b.getAttribute('aria-label')||'').trim().replace(/\s+/g,' ');if(!t||t.length>40)continue;if((mode==='accept'?AT:RT).test(t)&&vis(b)&&ctx(b)){click(b);return}}}}
let t=0;const go=()=>{scan();const mo=new MutationObserver(()=>{if(!t)t=setTimeout(()=>{t=0;scan()},400)});mo.observe(document.documentElement,{childList:true,subtree:true});setTimeout(scan,1500);setTimeout(scan,4000);setTimeout(()=>mo.disconnect(),20000)};
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',go);else go()})();"###;

pub const CLIPGUARD: &str = r###"(()=>{if(!/^https?:$/.test(location.protocol)||location.hostname.startsWith('rb.'))return;
const post=m=>{try{window.ipc.postMessage(m)}catch(e){}};let sel='',warned=0;
const warn=()=>{const n=Date.now();if(n-warned>3000){warned=n;post('clip:block')}};
document.addEventListener('copy',()=>{sel=String(getSelection()||'').trim()},true);
const sd=DataTransfer.prototype.setData;
DataTransfer.prototype.setData=function(type,val){try{if(/^text(\/plain)?$/i.test(type)&&sel.length>=8){const v=String(val).trim();if(!v.includes(sel)&&!sel.includes(v)){warn();return sd.call(this,type,sel)}}}catch(e){}return sd.call(this,type,val)};
if(navigator.clipboard&&navigator.clipboard.writeText){const wt=navigator.clipboard.writeText;navigator.clipboard.writeText=function(t){if(navigator.userActivation&&!navigator.userActivation.isActive){warn();return Promise.reject(new DOMException('Blocked by Brust','NotAllowedError'))}return wt.call(this,t)}}})();"###;

pub const PWCHECK: &str = r###"(()=>{if(window.top!==window||location.protocol!=='https:'||!(window.crypto&&crypto.subtle))return;
const post=m=>{try{window.ipc.postMessage(m)}catch(e){}};let last='';
const check=async f=>{try{const p=[...(f||document).querySelectorAll('input[type=password]')].map(i=>i.value).find(v=>v&&v.length>=4);if(!p||p===last)return;last=p;
 const h=await crypto.subtle.digest('SHA-1',new TextEncoder().encode(p));post('pw:'+[...new Uint8Array(h)].map(b=>b.toString(16).padStart(2,'0')).join(''))}catch(e){}};
document.addEventListener('submit',e=>check(e.target),true);
document.addEventListener('keydown',e=>{if(e.key==='Enter'&&e.target&&e.target.type==='password')check(e.target.form)},true);
document.addEventListener('click',e=>{const b=e.target&&e.target.closest&&e.target.closest('button,input[type=submit],[role=button]');if(b&&(b.form||document).querySelector('input[type=password]'))check(b.form)},true)})();"###;

pub const MEDIA: &str = r###"(()=>{if(window.top!==window)return;const post=m=>{try{window.ipc.postMessage(m)}catch(e){}};let st=false;
const upd=()=>{const on=[...document.querySelectorAll('video')].some(v=>!v.paused&&!v.ended&&v.readyState>2&&v.videoWidth>0);if(on!==st){st=on;post('vid:'+(on?1:0))}};
for(const ev of ['play','playing','pause','ended','emptied'])document.addEventListener(ev,()=>setTimeout(upd,50),true);
if(location.hostname==='chromewebstore.google.com'){let b=null;setInterval(()=>{const m=location.pathname.match(/\/detail\/(?:[^\/]+\/)?([a-p]{32})/);
 if(!m){if(b){b.remove();b=null}return}
 if(!b||!b.isConnected){b=document.createElement('button');b.id='rb-add';b.style.cssText='position:fixed;right:28px;bottom:28px;z-index:2147483647;height:46px;padding:0 22px;border-radius:23px;border:none;background:#00acff;color:#fff;font:600 14px var(--uif,"Segoe UI",sans-serif);box-shadow:0 8px 28px #0007;cursor:pointer';document.documentElement.appendChild(b);b.dataset.id=''}
 if(b.dataset.id!==m[1]){b.dataset.id=m[1];b.textContent='Add to Brust';b.disabled=false;b.onclick=()=>{b.textContent='Adding\u2026';b.disabled=true;post('ext:add:'+m[1])}}},700)}})();"###;

pub const MINI_ON: &str = r###"(()=>{try{if(document.documentElement.classList.contains('rbmini'))return true;
const vs=[...document.querySelectorAll('video')].filter(v=>v.videoWidth>0);if(!vs.length)return false;
const v=vs.find(v=>!v.paused)||vs.sort((a,b)=>b.clientWidth*b.clientHeight-a.clientWidth*a.clientHeight)[0];
v.setAttribute('data-rbmini','1');window.__rbAnc=[];for(let p=v.parentElement;p&&p!==document.documentElement;p=p.parentElement){window.__rbAnc.push([p,p.style.cssText]);for(const k of ['transform','contain','filter','will-change','perspective'])p.style.setProperty(k,'none','important')}
const st=document.createElement('style');st.id='rbmini-css';st.textContent='html.rbmini,html.rbmini body{overflow:hidden!important}html.rbmini body *{visibility:hidden!important}html.rbmini [data-rbmini],html.rbmini #rbmini-ui,html.rbmini #rbmini-ui *{visibility:visible!important}html.rbmini [data-rbmini]{position:fixed!important;left:0!important;top:0!important;width:100vw!important;height:100vh!important;max-width:none!important;max-height:none!important;margin:0!important;z-index:2147483646!important;background:#000!important;object-fit:contain!important;transform:none!important}#rbmini-ui{position:fixed;inset:0;z-index:2147483647;font:16px "Segoe Fluent Icons","Segoe MDL2 Assets"}#rbmini-ui .d,#rbmini-ui .pp{opacity:0;transition:opacity .15s}#rbmini-ui:hover .d,#rbmini-ui:hover .pp{opacity:1}#rbmini-ui .d{position:absolute;inset:0;background:linear-gradient(#0009,transparent 40%);cursor:move}#rbmini-ui .bar{position:absolute;top:8px;right:8px;display:flex;gap:6px;opacity:.8;transition:opacity .15s}#rbmini-ui:hover .bar{opacity:1}#rbmini-ui button{width:30px;height:30px;border-radius:7px;border:none;background:#000b;color:#fff;font:inherit;cursor:pointer}#rbmini-ui button:hover{background:#333d}#rbmini-ui .pp{position:absolute;left:50%;top:50%;width:52px;height:52px;margin:-26px 0 0 -26px;border-radius:50%;font-size:20px}';
document.documentElement.appendChild(st);const post=m=>{try{window.ipc.postMessage(m)}catch(e){}};
const el=(tag,cls,txt,title)=>{const e=document.createElement(tag);if(cls)e.className=cls;if(txt)e.textContent=txt;if(title)e.title=title;return e};
const ui=el('div');ui.id='rbmini-ui';const bar=el('div','bar');bar.append(el('button','bk','\uE8A7','Back to tab'),el('button','cl','\uE8BB','Close'));ui.append(el('div','d'),el('button','pp'),bar);
document.documentElement.appendChild(ui);const pp=ui.querySelector('.pp');const sync=()=>{pp.textContent=v.paused?'\uE768':'\uE769'};sync();v.addEventListener('play',sync);v.addEventListener('pause',sync);
pp.onclick=()=>{v.paused?v.play():v.pause()};ui.querySelector('.bk').onclick=()=>post('mini:back');ui.querySelector('.cl').onclick=()=>post('mini:close');
ui.querySelector('.d').addEventListener('mousedown',e=>{if(e.button===0){e.preventDefault();post(e.detail===2?'mini:back':'mini:drag')}});
document.documentElement.classList.add('rbmini');return true}catch(e){try{document.documentElement.classList.remove('rbmini');const s=document.getElementById('rbmini-css');if(s)s.remove();const u=document.getElementById('rbmini-ui');if(u)u.remove()}catch(_){}return false}})();"###;

pub const MINI_OFF: &str = r###"(()=>{document.documentElement.classList.remove('rbmini');for(const id of ['rbmini-css','rbmini-ui']){const e=document.getElementById(id);if(e)e.remove()}
const v=document.querySelector('[data-rbmini]');if(v)v.removeAttribute('data-rbmini');for(const [p,c] of (window.__rbAnc||[]))p.style.cssText=c;window.__rbAnc=[]})();"###;