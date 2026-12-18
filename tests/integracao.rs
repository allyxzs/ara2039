
use ara2039::{demo_items, grafico, parse_items, plan, result_json, Item, PAGE, PORT};
#[test] fn demo_totals() { let r = plan(&demo_items()).unwrap();
  assert_eq!(r.total_demand, 173.8); assert_eq!(r.total_capacity, 213.0);
  assert_eq!(r.top_priority, "Sector B1"); assert_eq!(r.recommendation, "expand"); }
#[test] fn status_bands() { let r = plan(&[Item{name:"a".into(),demand:96.0,capacity:100.0,urgency:1.0},
  Item{name:"b".into(),demand:80.0,capacity:100.0,urgency:1.0}, Item{name:"c".into(),demand:10.0,capacity:100.0,urgency:1.0}]).unwrap();
  let mut s: Vec<_> = r.items.iter().map(|i| i.status.clone()).collect(); s.sort();
  assert_eq!(s, vec!["critical","ok","watch"]); }
#[test] fn validation() { assert!(plan(&[]).is_err());
  assert!(plan(&[Item{name:"x".into(),demand:1.0,capacity:0.0,urgency:1.0}]).is_err());
  assert!(plan(&[Item{name:"x".into(),demand:1.0,capacity:2.0,urgency:9.0}]).is_err()); }
#[test] fn math() { let r = plan(&[Item{name:"x".into(),demand:30.0,capacity:40.0,urgency:4.0}]).unwrap();
  assert_eq!((r.items[0].utilization, r.items[0].headroom, r.items[0].score), (75.0, 10.0, 30.0)); }
#[test] fn grafico_deterministic() { assert_eq!(grafico(), grafico()); assert!(grafico().contains("<svg")); }
#[test] fn parse_and_json() { let it = parse_items(r#"{"items":[{"name":"x","demand":1,"capacity":2,"urgency":3}]}"#).unwrap();
  assert!(result_json(&plan(&it).unwrap()).contains("\"utilization\":50")); assert!(parse_items("{}").is_err()); }
#[test] fn trilingual() {
  let start = PAGE.find("const I18N=").unwrap(); let seg = &PAGE[start..PAGE[start..].find("};").unwrap() + start];
  for key in ["title","subtitle","demo","plan","results","recommendation","critical","error"] {
    assert_eq!(seg.matches(&format!("\"{}\":", key)).count(), 3, "key {} in 3 langs", key); }
  assert!(PAGE.contains("localStorage") && PAGE.contains("data-l=\"pt\"") && PAGE.contains("data-l=\"es\""));
  assert_eq!(PORT, 20390); }
#[test] fn readmes() { for f in ["README.md","README.pt-BR.md","README.es.md"] {
  let t = std::fs::read_to_string(f).unwrap();
  assert!(t.contains("README.pt-BR.md") && t.contains("README.es.md") && t.contains("demo.gif")); } }
