//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1939 — Compost Kitchen Notebook</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:#f8fafc;
background:radial-gradient(900px 520px at 10% -10%,#f8717133,transparent),radial-gradient(820px 520px at 112% 112%,#f8717126,transparent),#07090d;min-height:100vh}
.wrap{max-width:980px;margin:auto;padding:22px 18px 40px}
header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill strong{padding:8px 12px;letter-spacing:.08em}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e2e8f0;font-weight:700;cursor:pointer}
.pill button.on{background:#f87171;color:#111827}
h1{font-size:clamp(30px,5vw,54px);margin:22px 0 6px;line-height:1.05}
.sub{color:#cbd5e1;max-width:760px;line-height:1.6;margin:0}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 24px 60px rgba(0,0,0,.35)}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:18px}
.kpi{border-radius:22px;padding:18px;background:linear-gradient(150deg,rgba(255,255,255,.10),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.13)}
.kpi small{color:#a8b3c2;text-transform:uppercase;letter-spacing:.09em;font-weight:700}
.kpi b{display:block;font-size:44px;margin-top:6px;color:#f87171}
h2{margin:0 0 14px;font-size:22px}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;align-items:center;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.055);margin-top:10px;border:1px solid rgba(255,255,255,.07)}
.row .d{color:#a8b3c2}.tag{border-radius:999px;padding:4px 12px;font-weight:800;font-size:13px;background:#f871712e;color:#f87171;border:1px solid #f8717166}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#0b0f16;color:#f1f5f9;padding:14px;font-family:ui-monospace,monospace;font-size:13px}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:#f87171;color:#111827;cursor:pointer;margin-top:12px;font-size:16px}
.note{color:#9fb0c3;font-size:14px;line-height:1.6;margin-top:16px}

.bin{max-width:640px;margin:auto;border:2px solid rgba(255,255,255,.2);border-top:0;border-radius:0 0 26px 26px;padding:14px;background:rgba(255,255,255,.04)}
.layer{border-radius:14px;padding:13px 16px;margin-top:9px;display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;color:#111827;font-weight:700}
.layer small{font-weight:800;text-transform:uppercase;letter-spacing:.08em}

</style></head><body><div class="wrap">
<header><div class="pill"><strong>ARA 1939</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="kpis">
<div class="kpi"><small data-i18n="k1"></small><b id="k1">–</b></div>
<div class="kpi"><small data-i18n="k2"></small><b id="k2">–</b></div>
<div class="kpi"><small data-i18n="k3"></small><b id="k3">–</b></div></div>
<section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div></section>
<section class="card"><h2 data-i18n="results"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input" spellcheck="false"></textarea><br>
<button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note" role="status"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en":{"try":"Try your own data","run":"Run planner","results":"Results in detail","ok":"Planner updated with your data.","err":"Invalid JSON or values — check the example format.","title":"Compost Kitchen Notebook","hero":"Compost bin layers","subtitle":"Log kitchen scraps by weight, estimate the C:N ratio and balance greens and browns. Private, offline, trilingual.","k1":"C:N ratio","k2":"Greens kg","k3":"Browns kg","tryhint":"Paste JSON like the example with scraps (name, kind green/brown/other, kg) and balance locally.","limits":"C:N figures come from a simplified model, not a laboratory analysis. Keep meat and dairy out of home bins and follow local composting guidance.","green":"green","brown":"brown","neutral":"neutral","avoid":"avoid"},"pt":{"try":"Teste com seus dados","run":"Rodar planejador","results":"Resultados em detalhe","ok":"Planejador atualizado com seus dados.","err":"JSON ou valores inválidos — confira o formato do exemplo.","title":"Caderno de Compostagem da Cozinha","hero":"Camadas da composteira","subtitle":"Registre as aparas da cozinha por peso, estime a relação C:N e equilibre verdes e marrons. Privado, offline, trilíngue.","k1":"Relação C:N","k2":"Verdes kg","k3":"Marrons kg","tryhint":"Cole JSON como o exemplo com scraps (name, kind green/brown/other, kg) e equilibre localmente.","limits":"Os números de C:N vêm de um modelo simplificado, não de análise laboratorial. Mantenha carne e laticínios fora da composteira doméstica e siga as orientações locais.","green":"verde","brown":"marrom","neutral":"neutro","avoid":"evitar"},"es":{"try":"Prueba con tus datos","run":"Ejecutar planificador","results":"Resultados en detalle","ok":"Planificador actualizado con tus datos.","err":"JSON o valores no válidos — revisa el formato del ejemplo.","title":"Cuaderno de Compostaje de Cocina","hero":"Capas de la compostera","subtitle":"Registra los recortes de cocina por peso, estima la relación C:N y equilibra verdes y marrones. Privado, sin conexión, trilingüe.","k1":"Relación C:N","k2":"Verdes kg","k3":"Marrones kg","tryhint":"Pega JSON como el ejemplo con scraps (name, kind green/brown/other, kg) y equilibra localmente.","limits":"Las cifras de C:N vienen de un modelo simplificado, no de un análisis de laboratorio. Mantén carne y lácteos fuera de la compostera doméstica y sigue las indicaciones locales.","green":"verde","brown":"marrón","neutral":"neutro","avoid":"evitar"}};
let lang=localStorage.getItem("ara1939-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 ["k1","k2","k3"].forEach((k,i)=>document.getElementById(k).textContent=data.kpis[i]);
 document.getElementById("hero").innerHTML=heroHTML(data.rows,t);
 document.getElementById("rows").innerHTML=data.rows.map(r=>
  '<div class="row"><strong>'+esc(r.name)+'</strong><span class="d">'+esc(r.detail)+'</span><span class="tag">'+esc(t[r.tag]||r.tag)+'</span></div>').join("");}

function heroHTML(rows,t){const cols=["#f87171","#fca5a5","#a3e635","#65a30d","#d6a35c","#92400e"];
 const max=Math.max(...rows.map(r=>r.value),1);
 return '<div class="bin">'+rows.map((r,i)=>'<div class="layer" style="background:'+cols[i%cols.length]+';width:'+(55+45*r.value/max)+'%">'+
  '<span>'+esc(r.name)+'</span><small>'+esc(t[r.tag]||r.tag)+" · "+r.value+'</small></div>').join("")+'</div>';}

document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1939-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{
 const r=await fetch("/api/balance",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw new Error(await r.text()); data=await r.json(); render();
 document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({"scraps": [{"name": "Vegetable peels", "kind": "green", "kg": 2.0}, {"name": "Dry leaves", "kind": "brown", "kg": 2.5}, {"name": "Coffee grounds", "kind": "green", "kg": 0.5}]},null,2);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();}).catch(()=>apply());
apply();
</script></body></html>
"##;
