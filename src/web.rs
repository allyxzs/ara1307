//! Trilingual page for ARA 1307 (EN default, PT, ES): filing-cabinet drawers.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1307 — Cultural Heritage Archive</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 8% -10%,#1d4ed8,transparent),radial-gradient(800px 500px at 112% 112%,#0c2a5e,transparent),#040b1c;color:#e3edff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(147,197,253,.10);border:1px solid rgba(147,197,253,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#bfdbfe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#38bdf8,#2563eb);color:#eff6ff;box-shadow:0 0 18px rgba(56,189,248,.55)}
.mono{font-family:ui-monospace,Menlo,Consolas,monospace}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a9c3ea;max-width:760px;line-height:1.55}
.stats{display:flex;flex-wrap:wrap;gap:12px;margin-top:18px}
.stat{flex:1 1 150px;background:rgba(147,197,253,.08);border:1px solid rgba(147,197,253,.22);border-radius:20px;padding:14px 18px;backdrop-filter:blur(12px)}
.stat small{display:block;color:#7fb0f0;letter-spacing:.08em;text-transform:uppercase;font-size:11px}
.stat b{font-size:34px}
.card{background:rgba(147,197,253,.07);border:1px solid rgba(147,197,253,.20);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.cabinet{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:16px}
.drawer{position:relative;border-radius:14px;padding:34px 18px 18px;cursor:pointer;background:linear-gradient(180deg,rgba(59,130,246,.16),rgba(15,35,75,.55));border:2px solid rgba(96,165,250,.35);transition:transform .15s}
.drawer:hover{transform:translateY(-3px)}
.drawer.sel{border-color:#38bdf8;box-shadow:0 0 22px rgba(56,189,248,.45)}
.tab{position:absolute;top:-2px;left:18px;background:#0b2450;border:1px solid rgba(147,197,253,.5);border-top:0;border-radius:0 0 10px 10px;padding:5px 14px;font-size:13px;letter-spacing:.06em;color:#93c5fd}
.handle{width:110px;height:14px;border-radius:99px;margin:14px auto 4px;background:linear-gradient(180deg,#dbeafe,#64748b);box-shadow:inset 0 2px 3px #fff8,0 3px 8px #0009}
.drawer h3{margin:8px 0 2px;font-size:17px;line-height:1.3}
.meta{color:#93b4e4;font-size:13px}
.badge{display:inline-block;border-radius:999px;padding:3px 12px;font-size:12px;font-weight:800;margin-top:10px}
.badge.low{background:#064e3b;color:#6ee7b7}.badge.moderate{background:#0c3a5e;color:#7dd3fc}
.badge.high{background:#5e2b0c;color:#fdba74}.badge.critical{background:#5e0c14;color:#fca5a5}
.dup{color:#fbbf24;font-weight:700;font-size:13px;margin-left:8px}
.bar{height:10px;border-radius:99px;background:rgba(147,197,253,.18);margin-top:12px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#2563eb,#38bdf8)}
.ficha{border-left:6px solid #38bdf8;background:rgba(4,18,43,.55);border-radius:16px;padding:18px}
.ficha ul{margin:8px 0;padding-left:20px;line-height:1.6}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(147,197,253,.3);background:#050f26;color:#e3edff;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#38bdf8,#2563eb);color:#eff6ff;cursor:pointer;margin-top:12px;box-shadow:0 0 18px rgba(56,189,248,.4)}
.note{color:#8fb0dd;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong class="mono" style="padding:8px 10px">ARA 1307 · 127.0.0.1:13070</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="stats">
<div class="stat"><small data-i18n="records"></small><b id="s-count">–</b></div>
<div class="stat"><small data-i18n="meancompleteness"></small><b id="s-comp">–</b></div>
<div class="stat"><small data-i18n="meanrisk"></small><b id="s-risk">–</b></div>
<div class="stat"><small data-i18n="athigh"></small><b id="s-high">–</b></div>
<div class="stat"><small data-i18n="duplicates"></small><b id="s-dup">–</b></div>
</div>
<section class="card"><h2 data-i18n="drawers"></h2><div class="cabinet" id="cabinet"></div></section>
<section class="card"><h2 data-i18n="detail"></h2><div class="ficha" id="ficha"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="auditbtn"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Cultural Heritage Archive",subtitle:"An archive-blue filing cabinet for cultural heritage: metadata completeness, preservation risk, duplicate detection and preservation recommendations per record — private and offline.",records:"Records",meancompleteness:"Mean metadata",meanrisk:"Mean risk",athigh:"High / critical",duplicates:"Duplicate groups",drawers:"Archive drawers (highest risk first)",detail:"Record card",completeness:"metadata",risk:"risk",copies:"copies",checksum:"checksum",yes:"yes",no:"no",condition:"condition",missing:"Missing metadata fields",recommendations:"Preservation recommendations",nomissing:"No missing fields — card complete.",duplicateflag:"possible duplicate",try:"Audit your records",tryhint:"Paste JSON like the example ({records:[...]}) with id, title, format, year, metadata, copies, checksum and condition, and audit locally.",auditbtn:"Audit records",limits:"Honest limits: a local preservation organizer based on the record data you provide. It does not replace archivists, conservators or official heritage bodies, and it does not verify the files themselves.",low:"low",moderate:"moderate",high:"high",critical:"critical",good:"good",fair:"fair",poor:"poor",fragile:"fragile",complete_metadata:"Complete the missing metadata fields",add_copies:"Keep at least 3 storage copies (3-2-1 rule)",create_checksum:"Create and record a checksum (fixity)",migrate_format:"Migrate to an open preservation format",stabilize_condition:"Stabilize the physical/digital condition",resolve_duplicate:"Review and merge the possible duplicate",monitor_periodically:"Monitor periodically — no urgent action",ok:"Audit updated.",err:"Invalid JSON or record data."},
pt:{title:"Arquivo de Patrimônio Cultural",subtitle:"Fichário azul arquivo para o patrimônio cultural: completude de metadados, risco de preservação, detecção de duplicados e recomendações de preservação por registro — privado e offline.",records:"Registros",meancompleteness:"Metadados médios",meanrisk:"Risco médio",athigh:"Alto / crítico",duplicates:"Grupos duplicados",drawers:"Gavetas do arquivo (maior risco primeiro)",detail:"Ficha do registro",completeness:"metadados",risk:"risco",copies:"cópias",checksum:"checksum",yes:"sim",no:"não",condition:"estado",missing:"Campos de metadados faltando",recommendations:"Recomendações de preservação",nomissing:"Nenhum campo faltando — ficha completa.",duplicateflag:"possível duplicado",try:"Audite seus registros",tryhint:"Cole JSON como o exemplo ({records:[...]}) com id, title, format, year, metadata, copies, checksum e condition, e audite localmente.",auditbtn:"Auditar registros",limits:"Limites honestos: organizador local de preservação a partir dos dados que você fornece. Não substitui arquivistas, conservadores nem órgãos oficiais de patrimônio, e não verifica os arquivos em si.",low:"baixo",moderate:"moderado",high:"alto",critical:"crítico",good:"bom",fair:"regular",poor:"ruim",fragile:"frágil",complete_metadata:"Completar os campos de metadados faltando",add_copies:"Manter pelo menos 3 cópias de armazenamento (regra 3-2-1)",create_checksum:"Criar e registrar um checksum (fixidez)",migrate_format:"Migrar para formato aberto de preservação",stabilize_condition:"Estabilizar o estado físico/digital",resolve_duplicate:"Revisar e fundir o possível duplicado",monitor_periodically:"Monitorar periodicamente — sem urgência",ok:"Auditoria atualizada.",err:"JSON ou dados de registro inválidos."},
es:{title:"Archivo de Patrimonio Cultural",subtitle:"Fichero azul archivo para el patrimonio cultural: completitud de metadatos, riesgo de preservación, detección de duplicados y recomendaciones de preservación por registro — privado y sin conexión.",records:"Registros",meancompleteness:"Metadatos medios",meanrisk:"Riesgo medio",athigh:"Alto / crítico",duplicates:"Grupos duplicados",drawers:"Cajones del archivo (mayor riesgo primero)",detail:"Ficha del registro",completeness:"metadatos",risk:"riesgo",copies:"copias",checksum:"checksum",yes:"sí",no:"no",condition:"estado",missing:"Campos de metadatos faltantes",recommendations:"Recomendaciones de preservación",nomissing:"Ningún campo faltante — ficha completa.",duplicateflag:"posible duplicado",try:"Audita tus registros",tryhint:"Pega JSON como el ejemplo ({records:[...]}) con id, title, format, year, metadata, copies, checksum y condition, y audita localmente.",auditbtn:"Auditar registros",limits:"Límites honestos: organizador local de preservación a partir de los datos que aportas. No sustituye a archiveros, conservadores ni organismos oficiales de patrimonio, y no verifica los archivos en sí.",low:"bajo",moderate:"moderado",high:"alto",critical:"crítico",good:"bueno",fair:"regular",poor:"malo",fragile:"frágil",complete_metadata:"Completar los campos de metadatos faltantes",add_copies:"Mantener al menos 3 copias de almacenamiento (regla 3-2-1)",create_checksum:"Crear y registrar un checksum (fijeza)",migrate_format:"Migrar a un formato abierto de preservación",stabilize_condition:"Estabilizar el estado físico/digital",resolve_duplicate:"Revisar y fusionar el posible duplicado",monitor_periodically:"Monitorear periódicamente — sin urgencia",ok:"Auditoría actualizada.",err:"JSON o datos de registro no válidos."}};
let lang=localStorage.getItem("ara1307-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("s-count").textContent=data.count;
 document.getElementById("s-comp").textContent=data.mean_completeness.toFixed(0)+"%";
 document.getElementById("s-risk").textContent=data.mean_risk.toFixed(1);
 document.getElementById("s-high").textContent=data.high_or_critical;
 document.getElementById("s-dup").textContent=data.duplicates.length;
 document.getElementById("cabinet").innerHTML=data.ranking.map((r,i)=>
  '<article class="drawer'+(i===sel?" sel":"")+'" data-i="'+i+'"><span class="tab mono">'+esc(r.id)+' · '+r.year+'</span>'+
  '<h3>'+esc(r.title)+'</h3><div class="meta mono">'+esc(r.format)+' · '+r.copies+' '+t.copies+' · '+t.checksum+' '+(r.checksum?t.yes:t.no)+' · '+t.condition+' '+t[r.condition]+'</div>'+
  '<span class="badge '+r.level+'">'+t.risk+' '+r.risk.toFixed(1)+' · '+t[r.level]+'</span>'+(r.duplicate?'<span class="dup">'+t.duplicateflag+'</span>':"")+
  '<div class="bar"><i style="width:'+r.completeness+'%"></i></div><div class="meta">'+t.completeness+' '+r.completeness.toFixed(0)+'%</div>'+
  '<div class="handle"></div></article>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 const a=data.ranking[sel];
 document.getElementById("ficha").innerHTML='<strong class="mono">'+esc(a.id)+'</strong> — '+esc(a.title)+' ('+a.year+', '+esc(a.format)+')'+
  '<p class="meta">'+t.completeness+' '+a.completeness.toFixed(0)+'% · '+t.risk+' '+a.risk.toFixed(2)+' · '+t[a.level]+'</p>'+
  '<strong>'+t.missing+'</strong><p class="mono">'+(a.missing.length?a.missing.join(" · "):t.nomissing)+'</p>'+
  '<strong>'+t.recommendations+'</strong><ul>'+a.recommendations.map(x=>"<li>"+t[x]+"</li>").join("")+"</ul>";}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1307-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/audit",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({records:[{id:"HER-101",title:"Town Band Photograph",format:"TIFF",year:1954,metadata:["title","date","identifier"],copies:1,checksum:false,condition:"fair"}]},null,2);
apply();
</script></body></html>
"#;
