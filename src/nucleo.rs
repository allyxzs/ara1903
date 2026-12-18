//! Recipe Scaler Lab core: scale by servings, convert units, baker's %.

use crate::json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Ingredient {
    pub name: String,
    pub orig_qty: f64,
    pub orig_unit: String,
    pub scaled_qty: f64,
    pub scaled_unit: String,
    pub practical_qty: f64,
    pub base_qty: f64, // g / ml / un after scaling
    pub base_unit: String,
    pub kind: String, // mass | volume | count
    pub bakers_pct: Option<f64>,
    pub per_serving: f64,
}

#[derive(Debug, Clone)]
pub struct Scaled {
    pub name: String,
    pub base_servings: f64,
    pub target_servings: f64,
    pub factor: f64,
    pub ingredients: Vec<Ingredient>,
    pub total_mass_g: f64,
    pub total_volume_ml: f64,
    pub total_count: f64,
}

/// (kind, factor to base g/ml/un)
fn unit_info(unit: &str) -> Result<(&'static str, f64), String> {
    Ok(match unit.to_lowercase().trim() {
        "g" => ("mass", 1.0),
        "kg" => ("mass", 1000.0),
        "mg" => ("mass", 0.001),
        "ml" => ("volume", 1.0),
        "l" => ("volume", 1000.0),
        "cup" => ("volume", 240.0),
        "tbsp" => ("volume", 15.0),
        "tsp" => ("volume", 5.0),
        "un" | "unit" | "pc" => ("count", 1.0),
        "dz" | "dozen" => ("count", 12.0),
        other => return Err(format!("unknown unit '{}' (use g, kg, ml, l, cup, tbsp, tsp, un)", other)),
    })
}

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

fn is_flour(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("flour") || n.contains("farinha") || n.contains("harina")
}

pub fn scale_recipe(req: &Value) -> Result<Scaled, String> {
    let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("recipe").to_string();
    let base = req.get("base_servings").and_then(|v| v.as_f64())
        .ok_or("base_servings is required")?;
    let target = req.get("target_servings").and_then(|v| v.as_f64())
        .ok_or("target_servings is required")?;
    if base <= 0.0 || target <= 0.0 {
        return Err("servings must be > 0".into());
    }
    let list = req.get("ingredients").and_then(|v| v.as_arr())
        .ok_or("ingredients list is required")?;
    if list.is_empty() {
        return Err("ingredients list is empty".into());
    }
    let factor = target / base;
    let mut ingredients = Vec::new();
    let (mut mass, mut volume, mut count, mut flour_g) = (0.0, 0.0, 0.0, 0.0);
    for raw in list {
        let iname = raw.get("name").and_then(|v| v.as_str())
            .ok_or("ingredient needs a name")?.to_string();
        let qty = raw.get("qty").and_then(|v| v.as_f64())
            .ok_or("ingredient needs qty")?;
        let unit = raw.get("unit").and_then(|v| v.as_str()).unwrap_or("un").to_string();
        if qty <= 0.0 {
            return Err(format!("ingredient {} needs qty > 0", iname));
        }
        let (kind, to_base) = unit_info(&unit)?;
        let base_qty = qty * factor * to_base;
        // sensible display unit: kg/l once past 1000 base, else original unit
        let (scaled_qty, scaled_unit) = match kind {
            "mass" if base_qty >= 1000.0 => (base_qty / 1000.0, "kg".to_string()),
            "volume" if base_qty >= 1000.0 && unit != "cup" => (base_qty / 1000.0, "l".to_string()),
            _ => (qty * factor, unit.clone()),
        };
        let practical = if kind == "count" {
            (scaled_qty * 2.0).round() / 2.0 // eggs to nearest half
        } else if scaled_qty < 10.0 {
            (scaled_qty * 4.0).round() / 4.0 // quarter spoons/cups
        } else {
            scaled_qty.round()
        };
        match kind {
            "mass" => { mass += base_qty; if is_flour(&iname) { flour_g += base_qty; } }
            "volume" => volume += base_qty,
            _ => count += base_qty,
        }
        ingredients.push(Ingredient {
            name: iname,
            orig_qty: qty,
            orig_unit: unit,
            scaled_qty: round2(scaled_qty),
            scaled_unit,
            practical_qty: round2(practical),
            base_qty: round2(base_qty),
            base_unit: match kind { "mass" => "g", "volume" => "ml", _ => "un" }.into(),
            kind: kind.into(),
            bakers_pct: None,
            per_serving: round2(base_qty / target),
        });
    }
    if flour_g > 0.0 {
        for ing in ingredients.iter_mut() {
            if ing.kind == "mass" {
                ing.bakers_pct = Some(round2(ing.base_qty / flour_g * 100.0));
            }
        }
    }
    Ok(Scaled {
        name,
        base_servings: base,
        target_servings: target,
        factor: round2(factor),
        ingredients,
        total_mass_g: round2(mass),
        total_volume_ml: round2(volume),
        total_count: round2(count),
    })
}

pub fn demo_request() -> Value {
    crate::json::parse(r#"{"name":"Bolo de cenoura","base_servings":4,"target_servings":10,"ingredients":[
      {"name":"farinha de trigo","qty":200,"unit":"g"},
      {"name":"acucar","qty":1,"unit":"cup"},
      {"name":"cenoura","qty":250,"unit":"g"},
      {"name":"ovos","qty":2,"unit":"un"},
      {"name":"oleo","qty":120,"unit":"ml"},
      {"name":"fermento","qty":1,"unit":"tbsp"},
      {"name":"leite","qty":0.5,"unit":"l"},
      {"name":"sal","qty":1,"unit":"tsp"}]}"#).expect("demo json")
}

fn num(v: f64) -> Value { Value::Num(v) }
fn text(v: &str) -> Value { Value::Str(v.to_string()) }

pub fn scaled_json(s: &Scaled) -> Value {
    let mut m = BTreeMap::new();
    m.insert("name".into(), text(&s.name));
    m.insert("base_servings".into(), num(s.base_servings));
    m.insert("target_servings".into(), num(s.target_servings));
    m.insert("factor".into(), num(s.factor));
    m.insert("total_mass_g".into(), num(s.total_mass_g));
    m.insert("total_volume_ml".into(), num(s.total_volume_ml));
    m.insert("total_count".into(), num(s.total_count));
    let ings: Vec<Value> = s.ingredients.iter().map(|i| {
        let mut o = BTreeMap::new();
        o.insert("name".into(), text(&i.name));
        o.insert("orig_qty".into(), num(i.orig_qty));
        o.insert("orig_unit".into(), text(&i.orig_unit));
        o.insert("scaled_qty".into(), num(i.scaled_qty));
        o.insert("scaled_unit".into(), text(&i.scaled_unit));
        o.insert("practical_qty".into(), num(i.practical_qty));
        o.insert("base_qty".into(), num(i.base_qty));
        o.insert("base_unit".into(), text(&i.base_unit));
        o.insert("kind".into(), text(&i.kind));
        o.insert("bakers_pct".into(), i.bakers_pct.map(num).unwrap_or(Value::Null));
        o.insert("per_serving".into(), num(i.per_serving));
        Value::Obj(o)
    }).collect();
    m.insert("ingredients".into(), Value::Arr(ings));
    Value::Obj(m)
}
