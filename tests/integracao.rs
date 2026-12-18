use ara1939::core::{demo, is_avoid, parse_input, plan, tag_of, Scrap};
use ara1939::grafico::chart_svg;
use ara1939::web::PAGE;

fn scrap(name: &str, kind: &str, kg: f64) -> Scrap {
    Scrap { name: name.into(), kind: kind.into(), kg }
}

#[test]
fn demo_balance() {
    let s = plan(&demo()).unwrap();
    assert!((s.green_kg - 5.0).abs() < 1e-9);
    assert!((s.brown_kg - 3.4).abs() < 1e-9);
    assert!((s.cn - 33.2).abs() < 0.05);
    assert_eq!(s.add_kind, "green");
    assert!((s.add_kg - 1.8).abs() < 0.01);
}

#[test]
fn adding_suggestion_hits_target() {
    let mut items = demo();
    let s = plan(&items).unwrap();
    items.push(scrap("More peels", "green", s.add_kg));
    let s2 = plan(&items).unwrap();
    assert!((s2.cn - 30.0).abs() < 0.01);
}

#[test]
fn brown_heavy_needs_greens_green_heavy_needs_browns() {
    let s = plan(&[scrap("Leaves", "brown", 4.0)]).unwrap();
    assert_eq!(s.add_kind, "green");
    let s = plan(&[scrap("Peels", "green", 4.0)]).unwrap();
    assert_eq!(s.add_kind, "brown");
    assert!((s.add_kg - 2.0).abs() < 0.01);
}

#[test]
fn avoid_list_trilingual() {
    assert!(is_avoid("Meat scraps"));
    assert!(is_avoid("Restos de carne"));
    assert!(is_avoid("Aceite usado"));
    assert!(!is_avoid("Vegetable peels"));
    assert_eq!(tag_of(&scrap("Meat scraps", "green", 0.5)), "avoid");
    assert_eq!(tag_of(&scrap("Eggshells", "other", 0.3)), "neutral");
}

#[test]
fn avoid_excluded_from_balance() {
    let s = plan(&[scrap("Peels", "green", 1.0), scrap("Meat", "green", 9.0),
                   scrap("Leaves", "brown", 1.0)]).unwrap();
    assert!((s.green_kg - 1.0).abs() < 1e-9);
}

#[test]
fn validation_errors() {
    assert!(plan(&[]).is_err());
    assert!(plan(&[scrap("a", "green", 0.0)]).is_err());
    assert!(plan(&[scrap("a", "purple", 1.0)]).is_err());
    assert!(plan(&[scrap("Eggshells", "other", 1.0)]).is_err());
}

#[test]
fn parse_example_shape() {
    let items = parse_input(r#"{"scraps":[{"name":"Peels","kind":"green","kg":2.0}]}"#).unwrap();
    assert_eq!(items.len(), 1);
    assert!(parse_input("{}").is_err());
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Compost Kitchen Notebook"));
}

fn dict_keys(lang: &str) -> Vec<String> {
    let marker = format!("\"{}\":{{", lang);
    let start = PAGE.find(&marker).unwrap() + marker.len();
    let seg = &PAGE[start..];
    let end = [seg.find("},\""), seg.find("}};")].into_iter().flatten().min().unwrap_or(seg.len());
    let seg = &seg[..end];
    let mut keys = Vec::new();
    let mut rest = seg;
    while let Some(i) = rest.find("\":\"") {
        let before = &rest[..i];
        if let Some(q) = before.rfind('"') { keys.push(before[q + 1..].to_string()); }
        rest = &rest[i + 3..];
    }
    keys.sort();
    keys
}

#[test]
fn trilingual_page() {
    assert!(PAGE.contains("data-lang=\"en\"") && PAGE.contains("data-lang=\"pt\"")
        && PAGE.contains("data-lang=\"es\""));
    assert!(PAGE.contains("localStorage") && PAGE.contains("ara1939-lang"));
    assert_eq!(dict_keys("en"), dict_keys("pt"));
    assert_eq!(dict_keys("en"), dict_keys("es"));
    assert!(dict_keys("en").len() >= 15);
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{}/README.md", root)).unwrap();
    let pt = std::fs::read_to_string(format!("{}/README.pt-BR.md", root)).unwrap();
    let es = std::fs::read_to_string(format!("{}/README.es.md", root)).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(pt.contains("README.md") && pt.contains("README.es.md"));
    assert!(es.contains("README.md") && es.contains("README.pt-BR.md"));
}
