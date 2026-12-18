
//! ARA 2039 Disaster Response Robot Planner — core planner, stdlib only.
#[derive(Clone, Debug)]
pub struct Item { pub name: String, pub demand: f64, pub capacity: f64, pub urgency: f64 }
#[derive(Clone, Debug)]
pub struct Row { pub name: String, pub demand: f64, pub capacity: f64, pub urgency: f64,
  pub utilization: f64, pub headroom: f64, pub score: f64, pub status: String }
#[derive(Clone, Debug)]
pub struct Result2 { pub items: Vec<Row>, pub total_demand: f64, pub total_capacity: f64,
  pub utilization: f64, pub alerts: usize, pub top_priority: String, pub recommendation: String }
pub const PORT: u16 = 20390;
pub fn demo_items() -> Vec<Item> { vec![Item{name:"Sector A1".into(),demand:46.0,capacity:50.0,urgency:5.0},
Item{name:"Sector A2".into(),demand:38.0,capacity:50.0,urgency:4.0},
Item{name:"Sector B1".into(),demand:49.0,capacity:50.0,urgency:5.0},
Item{name:"Sector B2".into(),demand:27.0,capacity:45.0,urgency:3.0},
Item{name:"Comms relay".into(),demand:8.6,capacity:10.0,urgency:4.0},
Item{name:"Medical cache".into(),demand:5.2,capacity:8.0,urgency:3.0}] }
fn r2(x: f64) -> f64 { ((x + 1e-9) * 100.0).round() / 100.0 }
pub fn plan(items: &[Item]) -> Result<Result2, String> {
  if items.is_empty() { return Err("items must be a non-empty array".into()); }
  let mut rows = Vec::new(); let (mut td, mut tc) = (0.0, 0.0);
  for it in items {
    if it.name.trim().is_empty() { return Err("each item needs a name".into()); }
    if it.capacity <= 0.0 { return Err(format!("capacity must be > 0: {}", it.name)); }
    if it.demand < 0.0 { return Err(format!("demand must be >= 0: {}", it.name)); }
    if !(1.0..=5.0).contains(&it.urgency) { return Err(format!("urgency must be 1-5: {}", it.name)); }
    let u = r2(it.demand / it.capacity * 100.0);
    let status = if u >= 95.0 || (it.urgency >= 5.0 && u >= 85.0) { "critical" } else if u >= 75.0 { "watch" } else { "ok" };
    rows.push(Row { name: it.name.clone(), demand: it.demand, capacity: it.capacity, urgency: it.urgency,
      utilization: u, headroom: r2(it.capacity - it.demand), score: r2(it.urgency * u.min(150.0) / 10.0), status: status.into() });
    td += it.demand; tc += it.capacity;
  }
  rows.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap());
  let alerts = rows.iter().filter(|r| r.status != "ok").count();
  let rec = if rows.iter().any(|r| r.status == "critical") { "expand" } else if alerts > 0 { "rebalance" } else { "monitor" };
  Ok(Result2 { top_priority: rows[0].name.clone(), items: rows, total_demand: r2(td), total_capacity: r2(tc),
    utilization: r2(td / tc * 100.0), alerts, recommendation: rec.into() })
}
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
fn num(x: f64) -> String { if x == x.trunc() { format!("{}", x as i64) } else { format!("{}", x) } }
pub fn result_json(r: &Result2) -> String {
  let items: Vec<String> = r.items.iter().map(|i| format!(
    "{{\"name\":\"{}\",\"demand\":{},\"capacity\":{},\"urgency\":{},\"utilization\":{},\"headroom\":{},\"score\":{},\"status\":\"{}\"}}",
    esc(&i.name), num(i.demand), num(i.capacity), num(i.urgency), num(i.utilization), num(i.headroom), num(i.score), i.status)).collect();
  format!("{{\"items\":[{}],\"total_demand\":{},\"total_capacity\":{},\"utilization\":{},\"alerts\":{},\"top_priority\":\"{}\",\"recommendation\":\"{}\"}}",
    items.join(","), num(r.total_demand), num(r.total_capacity), num(r.utilization), r.alerts, esc(&r.top_priority), r.recommendation)
}
/// Minimal parser for the documented input shape: objects with name/demand/capacity/urgency.
pub fn parse_items(src: &str) -> Result<Vec<Item>, String> {
  let mut items = Vec::new(); let mut rest = src;
  loop {
    let Some(p) = rest.find("\"name\"") else { break };
    rest = &rest[p..];
    let name = extract_str(rest).ok_or("bad name")?;
    let demand = extract_num(rest, "\"demand\"").ok_or("missing demand")?;
    let capacity = extract_num(rest, "\"capacity\"").ok_or("missing capacity")?;
    let urgency = extract_num(rest, "\"urgency\"").ok_or("missing urgency")?;
    items.push(Item { name, demand, capacity, urgency });
    rest = &rest[6..];
  }
  if items.is_empty() { return Err("items must be a non-empty array".into()); }
  Ok(items)
}
fn extract_str(s: &str) -> Option<String> {
  let colon = s.find(':')?; let after = &s[colon + 1..];
  let start = after.find('"')? + 1; let end = after[start..].find('"')? + start;
  Some(after[start..end].to_string())
}
fn extract_num(s: &str, key: &str) -> Option<f64> {
  let p = s.find(key)?; let after = &s[p + key.len()..];
  let colon = after.find(':')?; let tail = after[colon + 1..].trim_start();
  let end = tail.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(tail.len());
  tail[..end].parse().ok()
}
pub fn grafico() -> String {
  let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 400\"><rect width=\"900\" height=\"400\" rx=\"24\" fill=\"#070b14\"/><text x=\"20\" y=\"36\" font-family=\"sans-serif\" font-size=\"24\" fill=\"#ffffff\">ARA 2039 — Disaster Response Robot Planner utilization</text>\n");
  for (i, it) in demo_items().iter().enumerate() {
    let u = r2(it.demand / it.capacity * 100.0); let w = u.min(120.0) / 120.0 * 560.0;
    s += &format!("<text x=\"20\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#eef2ff\">{}</text><rect x=\"230\" y=\"{}\" width=\"560\" height=\"24\" rx=\"12\" fill=\"#ffffff22\"/><rect x=\"230\" y=\"{}\" width=\"{:.2}\" height=\"24\" rx=\"12\" fill=\"#facc15\"/><text x=\"800\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#eef2ff\">{:.2}%</text>\n",
      70 + i * 52, it.name, 52 + i * 52, 52 + i * 52, w, 70 + i * 52, u);
  }
  s + "</svg>\n"
}
pub fn demo_text() -> String {
  let r = plan(&demo_items()).unwrap(); let mut s = format!("ARA 2039 — Disaster Response Robot Planner (demo, 2026-12-18)\n");
  for i in &r.items { s += &format!("- {:<22} {}/{} cells  {}%  headroom {}  score {}  {}\n", i.name, num(i.demand), num(i.capacity), num(i.utilization), num(i.headroom), num(i.score), i.status); }
  s += &format!("total {}/{} cells · utilization {}% · {} alerts · top {} · {}", num(r.total_demand), num(r.total_capacity), num(r.utilization), r.alerts, r.top_priority, r.recommendation);
  s
}
pub const PAGE: &str = r##"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2039 — Disaster Response Robot Planner</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#facc1533,transparent),#070b14;color:#eef2ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{font-size:clamp(26px,4vw,44px);margin:4px 0}.pill{display:inline-block;padding:6px 12px;border:1px solid #facc15;border-radius:999px;color:#facc15}
.langs button,button.act{background:#ffffff14;color:#fff;border:1px solid #ffffff33;border-radius:999px;padding:9px 16px;cursor:pointer;flex-wrap:wrap}
.langs button.on{background:#facc15;color:#0b0f1a;font-weight:700}button.act{background:#facc15;color:#0b0f1a;font-weight:700;border:0}
.grid{display:grid;grid-template-columns:1.3fr .7fr;gap:18px;margin-top:18px}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.card{background:linear-gradient(160deg,#ffffff17,#ffffff08);border:1px solid #ffffff24;border-radius:24px;padding:20px;backdrop-filter:blur(10px);min-width:0}
.hero svg{width:100%;height:auto}.big{font-size:clamp(30px,5vw,54px);font-weight:800;color:#facc15}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-top:18px}
textarea{width:100%;min-height:170px;background:#05080f;color:#dbeafe;border:1px solid #ffffff2e;border-radius:16px;padding:12px}
table{width:100%;border-collapse:collapse;overflow-wrap:anywhere}td,th{padding:9px;border-bottom:1px solid #ffffff1c;text-align:left}
.bar{height:10px;background:#ffffff1c;border-radius:99px;overflow:hidden;min-width:70px}.bar i{display:block;height:100%;background:linear-gradient(90deg,#facc15,#fff)}
.muted{color:#aab4cc}.row{display:flex;flex-wrap:wrap;gap:10px;margin:14px 0}
</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 2039 · 127.0.0.1:20390</span><h1>Disaster Response Robot Planner</h1><div class="muted" data-i="subtitle"></div></div>
<div><div class="muted" data-i="lang"></div><div class="langs row"><button data-l="en">EN</button><button data-l="pt">PT</button><button data-l="es">ES</button></div></div></header>
<section class="grid"><div class="card hero"><svg viewBox="0 0 400 320" role="img" aria-label="rubble search grid"><rect x="60" y="60" width="54" height="54" rx="8" fill="#ffffff22" stroke="#facc15" stroke-width="3"/><rect x="60" y="122" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="60" y="184" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="60" y="246" width="54" height="54" rx="8" fill="#ffffff22" stroke="#facc15" stroke-width="3"/><rect x="122" y="60" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="122" y="122" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="122" y="184" width="54" height="54" rx="8" fill="#ffffff22" stroke="#facc15" stroke-width="3"/><rect x="122" y="246" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="184" y="60" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="184" y="122" width="54" height="54" rx="8" fill="#ffffff22" stroke="#facc15" stroke-width="3"/><rect x="184" y="184" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="184" y="246" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="246" y="60" width="54" height="54" rx="8" fill="#ffffff22" stroke="#facc15" stroke-width="3"/><rect x="246" y="122" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="246" y="184" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="246" y="246" width="54" height="54" rx="8" fill="#ffffff22" stroke="#facc15" stroke-width="3"/><rect x="308" y="60" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="308" y="122" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><rect x="308" y="184" width="54" height="54" rx="8" fill="#ffffff22" stroke="#facc15" stroke-width="3"/><rect x="308" y="246" width="54" height="54" rx="8" fill="#ffffff08" stroke="#facc15" stroke-width="3"/><circle cx="211" cy="183" r="16" fill="#facc15"/></svg><div class="muted">rubble search grid · cells</div></div>
<div class="card"><h2 data-i="title"></h2><div class="row"><button class="act" id="demo" data-i="demo"></button><span class="muted" id="health"></span></div>
<label data-i="input"></label><textarea id="inp">{
 "items": [
  {
   "name": "Sector A1",
   "demand": 46,
   "capacity": 50,
   "urgency": 5
  },
  {
   "name": "Sector A2",
   "demand": 38,
   "capacity": 50,
   "urgency": 4
  },
  {
   "name": "Sector B1",
   "demand": 49,
   "capacity": 50,
   "urgency": 5
  },
  {
   "name": "Sector B2",
   "demand": 27,
   "capacity": 45,
   "urgency": 3
  },
  {
   "name": "Comms relay",
   "demand": 8.6,
   "capacity": 10.0,
   "urgency": 4
  },
  {
   "name": "Medical cache",
   "demand": 5.2,
   "capacity": 8.0,
   "urgency": 3
  }
 ]
}</textarea>
<div class="row"><button class="act" id="plan" data-i="plan"></button><span class="muted" data-i="unit_note"></span></div><div id="err"></div></div></section>
<section class="stats" id="stats"></section>
<section class="card" style="margin-top:18px"><h2 data-i="results"></h2><div id="out"></div></section>
</div><script>
const I18N={"en": {"title": "Capacity planner", "subtitle": "Demand vs capacity, headroom and priority — local only.", "demo": "Run demo", "plan": "Plan from JSON", "input": "Input JSON (name, demand, capacity, urgency 1-5)", "results": "Results", "total_demand": "Total demand", "total_capacity": "Total capacity", "utilization": "Utilization", "alerts": "Alerts", "top": "Top priority", "recommendation": "Recommendation", "item": "Item", "demand": "Demand", "capacity": "Capacity", "headroom": "Headroom", "status": "Status", "score": "Priority score", "ok": "OK", "watch": "Watch", "critical": "Critical", "expand": "Expand capacity or shed load now.", "rebalance": "Rebalance demand toward headroom.", "monitor": "Monitor; capacity is comfortable.", "error": "Could not plan: check the JSON.", "health": "Local service OK", "lang": "Language", "unit_note": "Units as provided in the input."}, "pt": {"title": "Planejador de capacidade", "subtitle": "Demanda versus capacidade, folga e prioridade — só local.", "demo": "Rodar demo", "plan": "Planejar do JSON", "input": "JSON de entrada (name, demand, capacity, urgency 1-5)", "results": "Resultados", "total_demand": "Demanda total", "total_capacity": "Capacidade total", "utilization": "Utilização", "alerts": "Alertas", "top": "Prioridade máxima", "recommendation": "Recomendação", "item": "Item", "demand": "Demanda", "capacity": "Capacidade", "headroom": "Folga", "status": "Estado", "score": "Pontuação de prioridade", "ok": "OK", "watch": "Atenção", "critical": "Crítico", "expand": "Amplie a capacidade ou reduza a carga agora.", "rebalance": "Rebalanceie a demanda para onde há folga.", "monitor": "Monitore; a capacidade está confortável.", "error": "Não foi possível planejar: confira o JSON.", "health": "Serviço local OK", "lang": "Idioma", "unit_note": "Unidades como fornecidas na entrada."}, "es": {"title": "Planificador de capacidad", "subtitle": "Demanda frente a capacidad, margen y prioridad — solo local.", "demo": "Ejecutar demo", "plan": "Planificar desde JSON", "input": "JSON de entrada (name, demand, capacity, urgency 1-5)", "results": "Resultados", "total_demand": "Demanda total", "total_capacity": "Capacidad total", "utilization": "Utilización", "alerts": "Alertas", "top": "Prioridad máxima", "recommendation": "Recomendación", "item": "Elemento", "demand": "Demanda", "capacity": "Capacidad", "headroom": "Margen", "status": "Estado", "score": "Puntuación de prioridad", "ok": "OK", "watch": "Atención", "critical": "Crítico", "expand": "Amplíe la capacidad o reduzca la carga ahora.", "rebalance": "Reequilibre la demanda hacia donde hay margen.", "monitor": "Monitoree; la capacidad es cómoda.", "error": "No se pudo planificar: revise el JSON.", "health": "Servicio local OK", "lang": "Idioma", "unit_note": "Unidades como se proporcionan en la entrada."}};
let lang=localStorage.getItem("ara2039-lang")||"en"; if(!I18N[lang])lang="en"; let last=null;
function t(k){return I18N[lang][k]||k}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;localStorage.setItem("ara2039-lang",lang);
document.querySelectorAll("[data-i]").forEach(e=>e.textContent=t(e.dataset.i));
document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.l===lang)); if(last)render(last);}
document.querySelectorAll(".langs button").forEach(b=>b.onclick=()=>{lang=b.dataset.l;apply();});
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]))}
function render(r){last=r;const s=[["total_demand",r.total_demand],["total_capacity",r.total_capacity],["utilization",r.utilization+"%"],["alerts",r.alerts],["top",r.top_priority]];
document.getElementById("stats").innerHTML=s.map(x=>'<div class="card"><div class="muted">'+t(x[0])+'</div><div class="big">'+esc(x[1])+'</div></div>').join("");
let h='<p><b>'+t("recommendation")+':</b> '+t(r.recommendation)+'</p><div style="overflow-x:auto"><table><tr><th>'+t("item")+'</th><th>'+t("demand")+'</th><th>'+t("capacity")+'</th><th>'+t("headroom")+'</th><th>'+t("utilization")+'</th><th></th><th>'+t("score")+'</th><th>'+t("status")+'</th></tr>';
r.items.forEach(i=>{h+='<tr><td>'+esc(i.name)+'</td><td>'+i.demand+'</td><td>'+i.capacity+'</td><td>'+i.headroom+'</td><td>'+i.utilization+'%</td><td><div class="bar"><i style="width:'+Math.min(i.utilization,100)+'%"></i></div></td><td>'+i.score+'</td><td>'+t(i.status)+'</td></tr>';});
document.getElementById("out").innerHTML=h+'</table></div>';}
async function run(url,opts){try{const r=await fetch(url,opts);const j=await r.json();if(!r.ok)throw 0;document.getElementById("err").textContent="";render(j);}catch(e){document.getElementById("err").textContent=t("error");}}
document.getElementById("demo").onclick=()=>run("/api/demo");
document.getElementById("plan").onclick=()=>run("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("inp").value});
fetch("/api/health").then(r=>r.json()).then(j=>document.getElementById("health").textContent=t("health")+" · "+j.agente+" · "+j.porta);
apply();run("/api/demo");
</script></body></html>"##;
