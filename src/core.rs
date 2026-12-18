//! ARA 1939 Compost Kitchen Notebook — core logic (local, offline, no crates).
//! Simplified documented model: greens C:N 15:1, browns C:N 60:1, target 30:1.
use crate::json::{escape, field_num, field_str, objects};

pub const PORT: u16 = 19390;
pub const ACCENT: &str = "#f87171";
pub const NAME_EN: &str = "Compost Kitchen Notebook";
pub const GREEN_RATIO: f64 = 15.0;
pub const BROWN_RATIO: f64 = 60.0;
pub const TARGET: f64 = 30.0;
pub const AVOID_WORDS: &[&str] = &[
    "meat", "carne", "dairy", "laticinio", "lácteo", "lacteo", "cheese", "queijo", "queso",
    "oil", "óleo", "oleo", "aceite", "bone", "osso", "hueso", "fish", "peixe", "pescado",
    "butter", "manteiga", "mantequilla", "milk", "leite", "leche",
];

#[derive(Clone, Debug)]
pub struct Scrap { pub name: String, pub kind: String, pub kg: f64 }

#[derive(Clone, Debug)]
pub struct Row { pub name: String, pub detail: String, pub value: f64, pub tag: String }

#[derive(Clone, Debug)]
pub struct Summary {
    pub cn: f64,
    pub green_kg: f64,
    pub brown_kg: f64,
    pub add_kg: f64,
    pub add_kind: String,
    pub rows: Vec<Row>,
}

pub fn is_avoid(name: &str) -> bool {
    let n = name.to_lowercase();
    AVOID_WORDS.iter().any(|w| n.contains(w))
}

pub fn tag_of(sc: &Scrap) -> &'static str {
    if is_avoid(&sc.name) { "avoid" }
    else if sc.kind == "green" { "green" }
    else if sc.kind == "brown" { "brown" }
    else { "neutral" }
}

pub fn plan(scraps: &[Scrap]) -> Result<Summary, String> {
    if scraps.is_empty() { return Err("no scraps".into()); }
    let (mut green, mut brown) = (0.0f64, 0.0f64);
    for sc in scraps {
        if sc.name.trim().is_empty() { return Err("scrap name is empty".into()); }
        if sc.kg <= 0.0 { return Err(format!("{} kg must be > 0", sc.name)); }
        if !["green", "brown", "other"].contains(&sc.kind.as_str()) {
            return Err(format!("{} kind must be green, brown or other", sc.name));
        }
        if !is_avoid(&sc.name) {
            match sc.kind.as_str() {
                "green" => green += sc.kg,
                "brown" => brown += sc.kg,
                _ => {}
            }
        }
    }
    if green + brown <= 0.0 { return Err("need at least one green or brown scrap".into()); }
    let weighted = green * GREEN_RATIO + brown * BROWN_RATIO;
    let mass = green + brown;
    let cn = weighted / mass;
    // Solve (weighted + ratio*x) / (mass + x) = TARGET for the missing side.
    let (add_kg, add_kind) = if cn > TARGET {
        ((weighted - TARGET * mass) / (TARGET - GREEN_RATIO), "green")
    } else if cn < TARGET {
        ((TARGET * mass - weighted) / (BROWN_RATIO - TARGET), "brown")
    } else {
        (0.0, "none")
    };
    let mut sorted: Vec<Scrap> = scraps.to_vec();
    sorted.sort_by(|a, b| b.kg.partial_cmp(&a.kg).unwrap());
    let rows = sorted.iter().map(|sc| Row {
        name: sc.name.clone(),
        detail: format!("{:.1} kg · {}", sc.kg, tag_of(sc)),
        value: sc.kg,
        tag: tag_of(sc).to_string(),
    }).collect();
    Ok(Summary { cn, green_kg: green, brown_kg: brown, add_kg, add_kind: add_kind.into(), rows })
}

pub fn demo() -> Vec<Scrap> {
    let mk = |name: &str, kind: &str, kg: f64| Scrap { name: name.into(), kind: kind.into(), kg };
    vec![
        mk("Vegetable peels", "green", 2.4),
        mk("Coffee grounds", "green", 0.8),
        mk("Dry leaves", "brown", 2.2),
        mk("Shredded cardboard", "brown", 1.2),
        mk("Grass clippings", "green", 1.8),
        mk("Eggshells", "other", 0.3),
        mk("Meat scraps", "green", 0.5),
    ]
}

pub fn parse_input(input: &str) -> Result<Vec<Scrap>, String> {
    let mut out = Vec::new();
    for obj in objects(input) {
        if let Some(name) = field_str(&obj, "name") {
            out.push(Scrap {
                name,
                kind: field_str(&obj, "kind").ok_or("missing kind")?,
                kg: field_num(&obj, "kg").ok_or("missing kg")?,
            });
        }
    }
    if out.is_empty() { return Err("no scraps found".into()); }
    Ok(out)
}

pub fn summary_json(s: &Summary) -> String {
    let rows: Vec<String> = s.rows.iter().map(|r| format!(
        "{{\"name\":\"{}\",\"detail\":\"{}\",\"value\":{:.1},\"tag\":\"{}\"}}",
        escape(&r.name), escape(&r.detail), r.value, r.tag)).collect();
    format!("{{\"kpis\":[\"{:.1}\",\"{:.1}\",\"{:.1}\"],\"rows\":[{}],\"add_kg\":{:.2},\"add_kind\":\"{}\"}}",
        s.cn, s.green_kg, s.brown_kg, rows.join(","), s.add_kg, s.add_kind)
}

pub fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1939 — Caderno de Compostagem da Cozinha (demo, 2026-12-18)",
        "es" => "ARA 1939 — Cuaderno de Compostaje de Cocina (demo, 2026-12-18)",
        _ => "ARA 1939 — Compost Kitchen Notebook (demo, 2026-12-18)",
    };
    println!("{}", title);
    for r in &s.rows {
        println!("- {:<22} {:>5.1} kg  {}", r.name, r.value, r.tag);
    }
    println!("C:N {:.1}:1 · greens {:.1} kg · browns {:.1} kg · add {:.2} kg of {} to reach 30:1",
        s.cn, s.green_kg, s.brown_kg, s.add_kg, s.add_kind);
}
