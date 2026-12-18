use crate::json;
use crate::nucleo::{demo_request, scale_recipe, scaled_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19030;
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1903 — Recipe Scaler Lab</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#f472b633,transparent),radial-gradient(820px 520px at 112% 112%,#fb923c2b,transparent),#070b14;color:#eef4fb}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f472b6,#fb923c);color:#0a0e16}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px;line-height:1.08}.sub{color:#a9bccd;max-width:780px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0;margin-top:20px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:#a9bccd;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #f472b6}
.row.warn{border-left-color:#f87171}.row.best{border-left-color:#fb923c;background:rgba(255,255,255,.1)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050a12;color:#eef4fb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#f472b6,#fb923c);color:#0a0e16;cursor:pointer;margin-top:12px}
.note{color:#93a7ba;font-size:14px;line-height:1.55;margin-top:18px}
.bar{height:12px;border-radius:999px;background:rgba(255,255,255,.12);overflow:hidden;flex:1 1 140px;min-width:110px}
.bar i{display:block;height:100%;border-radius:999px;background:linear-gradient(90deg,#f472b6,#fb923c)}
.chip{display:inline-block;padding:4px 12px;border-radius:999px;background:rgba(255,255,255,.1);border:1px solid rgba(255,255,255,.18);font-size:13px;margin:2px}

.cups{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-end}
.cup{flex:1 1 120px;min-width:104px;text-align:center}
.cup .glass{margin:auto;width:104px;border:3px solid rgba(255,255,255,.4);border-top:0;border-radius:0 0 26px 26px;position:relative;overflow:hidden;background:rgba(255,255,255,.05)}
.cup .fill{position:absolute;left:0;right:0;bottom:0;background:linear-gradient(180deg,#f472b6,#db2777)}
.cup.vol .fill{background:linear-gradient(180deg,#fb923c,#ea580c)}
.cup.cnt .fill{background:linear-gradient(180deg,#facc15,#ca8a04)}
.cup b{display:block;margin-top:8px;overflow-wrap:anywhere}.cup span{color:#a9bccd;font-size:13px}

</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1903</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="hero"></h2><div class="cups" id="cups"></div><h2 data-i18n="ingredients"></h2><div id="rows"></div></section>
<div class="kpis"><div class="kpi"><span data-i18n="factor"></span><b id="k-factor">–</b></div><div class="kpi"><span data-i18n="servings"></span><b id="k-serv">–</b></div><div class="kpi"><span data-i18n="mass"></span><b id="k-mass">–</b></div><div class="kpi"><span data-i18n="volume"></span><b id="k-vol">–</b></div></div>
<section class="card"><h2 data-i18n="tryit"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en":{"title":"Recipe Scaler Lab","subtitle":"Scale by servings with unit conversion and baker's percentages — private and offline.","hero":"Measuring cup stack","ingredients":"Scaled ingredients","factor":"Scale factor","servings":"Servings","mass":"Total mass","volume":"Total volume","bakers":"baker %","perserving":"per serving","practical":"practical","tryit":"Scale your recipe","tryhint":"Paste JSON like the example (name, base_servings, target_servings, ingredients) and scale locally.","run":"Scale recipe","ok":"Recipe scaled.","err":"Invalid JSON, servings or units.","limits":"Honest limits: linear arithmetic, not cooking judgement. Salt, leavening and times may not scale linearly; cup density is not modeled."},"pt":{"title":"Laboratório de Escala de Receitas","subtitle":"Escale por porções com conversão de unidades e percentuais de padeiro — privado e offline.","hero":"Pilha de copos medidores","ingredients":"Ingredientes escalados","factor":"Fator de escala","servings":"Porções","mass":"Massa total","volume":"Volume total","bakers":"% padeiro","perserving":"por porção","practical":"prático","tryit":"Escale sua receita","tryhint":"Cole JSON como o exemplo (name, base_servings, target_servings, ingredients) e escale localmente.","run":"Escalar receita","ok":"Receita escalada.","err":"JSON, porções ou unidades inválidos.","limits":"Limites honestos: aritmética linear, não juízo culinário. Sal, fermento e tempos podem não escalar linearmente; densidade da xícara não é modelada."},"es":{"title":"Laboratorio de Escalado de Recetas","subtitle":"Escala por porciones con conversión de unidades y porcentajes de panadero — privado y sin conexión.","hero":"Pila de tazas medidoras","ingredients":"Ingredientes escalados","factor":"Factor de escala","servings":"Porciones","mass":"Masa total","volume":"Volumen total","bakers":"% panadero","perserving":"por porción","practical":"práctico","tryit":"Escala tu receta","tryhint":"Pega JSON como el ejemplo (name, base_servings, target_servings, ingredients) y escala localmente.","run":"Escalar receta","ok":"Receta escalada.","err":"JSON, porciones o unidades no válidos.","limits":"Límites honestos: aritmética lineal, no juicio culinario. La sal, la levadura y los tiempos pueden no escalar linealmente; la densidad de la taza no se modela."}};
let lang=localStorage.getItem("ara1903-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||"");
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function el(id){return document.getElementById(id);}
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}

function render(){const d=data,t=I18N[lang];
 el("k-factor").textContent="x"+d.factor;
 el("k-serv").textContent=d.base_servings+" → "+d.target_servings;
 el("k-mass").textContent=d.total_mass_g+" g";
 el("k-vol").textContent=d.total_volume_ml+" ml";
 const max=Math.max.apply(null,d.ingredients.map(i=>i.base_qty));
 el("cups").innerHTML=d.ingredients.map(i=>{
  const h=70+Math.round(110*Math.sqrt(i.base_qty/max));
  const cls=i.kind==="volume"?" vol":(i.kind==="count"?" cnt":"");
  return '<div class="cup'+cls+'"><div class="glass" style="height:'+h+'px"><div class="fill" style="height:72%"></div></div>'
   +"<b>"+esc(i.name)+"</b><span>"+i.scaled_qty+" "+esc(i.scaled_unit)+"</span></div>";}).join("");
 el("rows").innerHTML=d.ingredients.map(i=>'<div class="row"><strong>'+esc(i.name)+"</strong><span>"
  +i.orig_qty+" "+esc(i.orig_unit)+" → "+i.scaled_qty+" "+esc(i.scaled_unit)
  +" · "+t.practical+" "+i.practical_qty+" "+esc(i.scaled_unit)
  +(i.bakers_pct===null?"":" · "+t.bakers+" "+i.bakers_pct+"%")
  +" · "+t.perserving+" "+i.per_serving+" "+esc(i.base_unit)+"</span><strong>"
  +i.base_qty+" "+esc(i.base_unit)+"</strong></div>").join("");}

document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1903-lang",lang);apply();});
el("run").onclick=async()=>{try{const r=await fetch("/api/scale",{method:"POST",headers:{"Content-Type":"application/json"},body:el("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); el("msg").textContent=I18N[lang].ok;}
 catch(e){el("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
el("input").value=JSON.stringify({"name": "Bolo de cenoura", "base_servings": 4, "target_servings": 10, "ingredients": [{"name": "farinha de trigo", "qty": 200, "unit": "g"}, {"name": "acucar", "qty": 1, "unit": "cup"}, {"name": "cenoura", "qty": 250, "unit": "g"}, {"name": "ovos", "qty": 2, "unit": "un"}, {"name": "oleo", "qty": 120, "unit": "ml"}, {"name": "fermento", "qty": 1, "unit": "tbsp"}, {"name": "leite", "qty": 0.5, "unit": "l"}, {"name": "sal", "qty": 1, "unit": "tsp"}]},null,2);
apply();
</script></body></html>
"#;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        code, ctype, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1903 Recipe Scaler Lab at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1903\",\"porta\":{}}}", PORT)),
            ("GET", "/api/demo") => {
                let s = scale_recipe(&demo_request()).expect("demo");
                respond(&mut stream, 200, "application/json", &scaled_json(&s).to_json())
            }
            ("POST", "/api/scale") => match json::parse(body).and_then(|v| scale_recipe(&v)) {
                Ok(s) => respond(&mut stream, 200, "application/json", &scaled_json(&s).to_json()),
                Err(e) => respond(&mut stream, 400, "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            },
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
