use ara1903::grafico::grafico_svg;
use ara1903::json;
use ara1903::nucleo::{demo_request, scale_recipe, Scaled};
use ara1903::web;
use std::process::exit;

fn print_scaled(s: &Scaled) {
    println!("{} · {} -> {} servings · factor x{}", s.name, s.base_servings, s.target_servings, s.factor);
    for i in &s.ingredients {
        let bakers = i.bakers_pct.map(|p| format!(" · baker {}%", p)).unwrap_or_default();
        println!("{:<18} {} {} -> {} {} (practical {}) · {} {}{} · per serving {} {}",
            i.name, i.orig_qty, i.orig_unit, i.scaled_qty, i.scaled_unit, i.practical_qty,
            i.base_qty, i.base_unit, bakers, i.per_serving, i.base_unit);
    }
    println!("totals: mass {} g · volume {} ml · count {} un",
        s.total_mass_g, s.total_volume_ml, s.total_count);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1903 1.0.0"),
            "demo" => {
                println!("ARA 1903 — Recipe Scaler Lab (demo, 2026-12-18)");
                print_scaled(&scale_recipe(&demo_request())?);
            }
            "scale" => {
                let file = args.get(1).ok_or("usage: ara1903 scale exemplo/receita.json")?;
                let raw = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
                print_scaled(&scale_recipe(&json::parse(&raw)?)?);
            }
            "grafico" => {
                let svg = grafico_svg(&scale_recipe(&demo_request())?);
                if let Some(path) = args.get(1) {
                    std::fs::write(path, &svg).map_err(|e| e.to_string())?;
                    println!("grafico written to {}", path);
                } else {
                    print!("{}", svg);
                }
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            _ => return Err("usage: ara1903 [demo|scale <file>|grafico [path]|serve|--version]".into()),
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("{}", e);
        exit(1);
    }
}
