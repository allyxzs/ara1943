//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, plan_seeds, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19430;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Seed to Plate Notebook · ara1943</title>
<style>
:root{--acc:#f472b6}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f472b633,transparent),#0b0f17;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(25px,4.2vw,40px);margin:0;letter-spacing:-.02em}h1 .num{color:#f472b6}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px);max-width:760px}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f472b6;color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero{text-align:center}.hero svg{max-width:560px}.hero p{color:#f472b6;font-weight:700;margin:8px 0 0}
.form{display:grid;gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#f472b6;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#f472b6;border:1.5px solid #f472b6;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#f472b614;border:1px solid #f472b655;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px;text-align:left}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px;min-width:0}
.stat b{display:block;font-size:clamp(19px,2.6vw,27px);color:#f472b6;word-break:break-word;line-height:1.25}
.stat b.long{font-size:16px;color:#e8edf5;font-weight:650}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:1fr;gap:18px;max-width:860px;margin:0 auto}.form{grid-template-columns:repeat(auto-fit,minmax(150px,1fr))!important}.grid{grid-template-columns:repeat(auto-fit,minmax(200px,1fr))}.stat{border-left:5px solid var(--acc)}
</style></head><body>
<header><div><h1><span class="num">ara1943</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 200" width="100%" height="200" role="img" aria-label="hero"><rect x="18" y="34" width="52" height="104" rx="8" fill="#1d1420" stroke="#f472b6" stroke-width="3" transform="rotate(-4 44 86)"/><rect x="25" y="46" width="38" height="34" rx="6" fill="#f472b6" opacity="0.85"/><circle cx="44" cy="63" r="9" fill="#0b0f17"/><rect x="28" y="92" width="32" height="6" rx="3" fill="#9fb0c7"/><rect x="32" y="106" width="24" height="6" rx="3" fill="#5b6b82"/><rect x="80" y="60" width="52" height="104" rx="8" fill="#1d1420" stroke="#f59e0b" stroke-width="3" transform="rotate(-2 106 112)"/><rect x="87" y="72" width="38" height="34" rx="6" fill="#f59e0b" opacity="0.85"/><circle cx="106" cy="89" r="9" fill="#0b0f17"/><rect x="90" y="118" width="32" height="6" rx="3" fill="#9fb0c7"/><rect x="94" y="132" width="24" height="6" rx="3" fill="#5b6b82"/><rect x="142" y="34" width="52" height="104" rx="8" fill="#1d1420" stroke="#4ade80" stroke-width="3" transform="rotate(0 168 86)"/><rect x="149" y="46" width="38" height="34" rx="6" fill="#4ade80" opacity="0.85"/><circle cx="168" cy="63" r="9" fill="#0b0f17"/><rect x="152" y="92" width="32" height="6" rx="3" fill="#9fb0c7"/><rect x="156" y="106" width="24" height="6" rx="3" fill="#5b6b82"/><rect x="204" y="60" width="52" height="104" rx="8" fill="#1d1420" stroke="#38bdf8" stroke-width="3" transform="rotate(2 230 112)"/><rect x="211" y="72" width="38" height="34" rx="6" fill="#38bdf8" opacity="0.85"/><circle cx="230" cy="89" r="9" fill="#0b0f17"/><rect x="214" y="118" width="32" height="6" rx="3" fill="#9fb0c7"/><rect x="218" y="132" width="24" height="6" rx="3" fill="#5b6b82"/><rect x="262" y="34" width="52" height="104" rx="8" fill="#1d1420" stroke="#a78bfa" stroke-width="3" transform="rotate(4 288 86)"/><rect x="269" y="46" width="38" height="34" rx="6" fill="#a78bfa" opacity="0.85"/><circle cx="288" cy="63" r="9" fill="#0b0f17"/><rect x="272" y="92" width="32" height="6" rx="3" fill="#9fb0c7"/><rect x="276" y="106" width="24" height="6" rx="3" fill="#5b6b82"/></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Seed to Plate Notebook", "subtitle": "A tasting notebook for saved seed: germination, flavour, keep or refresh.", "hero": "Packets in a row, notes on the back", "run": "Score the packet", "demo": "Load demo", "result": "Notebook verdict", "note": "Dry seed fully, label variety and year, store cool and dark.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "r_warnings": "Warnings", "f_variety": "Variety type", "f_seeds_saved": "Seeds saved", "f_germination_pct": "Germination (%)", "f_taste_score": "Taste score (1–10)", "f_plants_wanted": "Plants wanted", "f_years_stored": "Years stored", "opt_tomato": "Tomato", "opt_lettuce": "Lettuce", "opt_pepper": "Pepper", "opt_onion": "Onion", "opt_carrot": "Carrot", "opt_basil": "Basil", "opt_squash": "Squash", "opt_pea": "Pea", "r_variety": "Variety", "r_adjusted_germination_pct": "Adjusted germination (%)", "r_viable_seeds": "Viable seeds", "r_sow_seeds": "Sow this many", "r_reserve_seeds": "Reserve after sowing", "r_overall_score": "Overall score", "r_storage_years_left": "Storage years left", "r_verdict": "Verdict", "w_low_germination": "Low germination: sow thickly or refresh the lot.", "w_old_seed": "Past typical shelf life: test before trusting it.", "w_great_taste": "Outstanding taste: save seed from the best plants again.", "w_sow_extra": "Germination under 85%: the sow count already adds a buffer.", "w_share_surplus": "Big reserve: share packets with neighbours.", "w_not_enough": "Not enough viable seed for the plants wanted."}, "pt": {"title": "Seed to Plate Notebook", "subtitle": "Um caderno de degustação para sementes guardadas: germinação, sabor, manter ou renovar.", "hero": "Pacotinhos em fila, anotações no verso", "run": "Pontuar o pacotinho", "demo": "Carregar demo", "result": "Veredito do caderno", "note": "Seque bem as sementes, rotule variedade e ano, guarde em local fresco e escuro.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "r_warnings": "Alertas", "f_variety": "Tipo de variedade", "f_seeds_saved": "Sementes guardadas", "f_germination_pct": "Germinação (%)", "f_taste_score": "Nota de sabor (1–10)", "f_plants_wanted": "Plantas desejadas", "f_years_stored": "Anos guardada", "opt_tomato": "Tomate", "opt_lettuce": "Alface", "opt_pepper": "Pimentão", "opt_onion": "Cebola", "opt_carrot": "Cenoura", "opt_basil": "Manjericão", "opt_squash": "Abóbora", "opt_pea": "Ervilha", "r_variety": "Variedade", "r_adjusted_germination_pct": "Germinação ajustada (%)", "r_viable_seeds": "Sementes viáveis", "r_sow_seeds": "Semear esta quantidade", "r_reserve_seeds": "Reserva após semear", "r_overall_score": "Nota geral", "r_storage_years_left": "Anos de guarda restantes", "r_verdict": "Veredito", "w_low_germination": "Germinação baixa: semeie denso ou renove o lote.", "w_old_seed": "Além da validade típica: teste antes de confiar.", "w_great_taste": "Sabor excepcional: guarde sementes das melhores plantas de novo.", "w_sow_extra": "Germinação abaixo de 85%: a conta de semeadura já inclui margem.", "w_share_surplus": "Reserva grande: compartilhe pacotinhos com vizinhos.", "w_not_enough": "Sementes viáveis insuficientes para as plantas desejadas."}, "es": {"title": "Seed to Plate Notebook", "subtitle": "Un cuaderno de cata para semillas guardadas: germinación, sabor, guardar o renovar.", "hero": "Sobres en fila, notas al dorso", "run": "Puntuar el sobre", "demo": "Cargar demo", "result": "Veredicto del cuaderno", "note": "Seca bien las semillas, etiqueta variedad y año, guarda en lugar fresco y oscuro.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "r_warnings": "Avisos", "f_variety": "Tipo de variedad", "f_seeds_saved": "Semillas guardadas", "f_germination_pct": "Germinación (%)", "f_taste_score": "Nota de sabor (1–10)", "f_plants_wanted": "Plantas deseadas", "f_years_stored": "Años guardada", "opt_tomato": "Tomate", "opt_lettuce": "Lechuga", "opt_pepper": "Pimiento", "opt_onion": "Cebolla", "opt_carrot": "Zanahoria", "opt_basil": "Albahaca", "opt_squash": "Calabaza", "opt_pea": "Guisante", "r_variety": "Variedad", "r_adjusted_germination_pct": "Germinación ajustada (%)", "r_viable_seeds": "Semillas viables", "r_sow_seeds": "Sembrar esta cantidad", "r_reserve_seeds": "Reserva tras sembrar", "r_overall_score": "Nota general", "r_storage_years_left": "Años de guardado restantes", "r_verdict": "Veredicto", "w_low_germination": "Germinación baja: siembra denso o renueva el lote.", "w_old_seed": "Más allá de la vida útil típica: prueba antes de confiar.", "w_great_taste": "Sabor excepcional: guarda semillas de las mejores plantas otra vez.", "w_sow_extra": "Germinación bajo 85%: la cuenta de siembra ya añade margen.", "w_share_surplus": "Reserva grande: comparte sobres con vecinos.", "w_not_enough": "Semillas viables insuficientes para las plantas deseadas."}};
var FIELDS=[{"id": "variety", "type": "select", "options": ["tomato", "lettuce", "pepper", "onion", "carrot", "basil", "squash", "pea"], "default": "tomato"}, {"id": "seeds_saved", "type": "number", "options": null, "default": 240}, {"id": "germination_pct", "type": "number", "options": null, "default": 88}, {"id": "taste_score", "type": "number", "options": null, "default": 9}, {"id": "plants_wanted", "type": "number", "options": null, "default": 12}, {"id": "years_stored", "type": "number", "options": null, "default": 1}];
var lang=localStorage.getItem("ara1943-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type="number";inp.step="any";}
    inp.id="in-"+fd.id;inp.value=fd.default;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);if(el)vals[fd.id]=el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined)document.getElementById("in-"+fd.id).value=vals[fd.id];});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){return t("w_"+x)!==("w_"+x)?t("w_"+x):x;}).join(" ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  if(typeof v==="string"&&t("opt_"+v)!==("opt_"+v))return t("opt_"+v);
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");var s=fmt(data[k]);b.textContent=s;
      if(s.length>26)b.className="long";
      var sp=document.createElement("span");sp.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(sp);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="select"?v:Number(v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/seeds",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1943-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let _ = write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, status, ctype, body.len(), body);
}

fn handle(mut stream: std::net::TcpStream, port: u16) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut body_start = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if body_start.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        body_start = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(start) = body_start {
                    if buf.len() >= start + content_length {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara1943\",\"porta\":{}}}", port)),
        ("GET", "/api/demo") => {
            let r = plan_seeds(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/seeds") => match parse_input(body).and_then(|i| plan_seeds(&i)) {
            Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
            Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
        },
        _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1943 http://127.0.0.1:{}", actual);
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s, actual));
        }
    }
    Ok(())
}
