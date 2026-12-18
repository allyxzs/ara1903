use ara1903::grafico::grafico_svg;
use ara1903::json;
use ara1903::nucleo::{demo_request, scale_recipe};
use ara1903::web::PAGE;

#[test]
fn demo_scales_by_two_and_a_half() {
    let s = scale_recipe(&demo_request()).unwrap();
    assert_eq!(s.factor, 2.5);
    let flour = &s.ingredients[0];
    assert_eq!(flour.scaled_qty, 500.0);
    assert_eq!(flour.bakers_pct, Some(100.0));
    let carrot = s.ingredients.iter().find(|i| i.name == "cenoura").unwrap();
    assert_eq!(carrot.bakers_pct, Some(125.0)); // 625g / 500g flour
    let eggs = s.ingredients.iter().find(|i| i.name == "ovos").unwrap();
    assert_eq!(eggs.scaled_qty, 5.0);
    let milk = s.ingredients.iter().find(|i| i.name == "leite").unwrap();
    assert_eq!(milk.scaled_qty, 1.25);
    assert_eq!(milk.scaled_unit, "l");
    assert_eq!(s.total_mass_g, 1125.0); // flour 500 + carrot 625
}

#[test]
fn unit_conversions_and_practical_rounding() {
    let req = json::parse(r#"{"name":"x","base_servings":2,"target_servings":3,"ingredients":[
        {"name":"milk","qty":1,"unit":"cup"},
        {"name":"egg","qty":1,"unit":"un"},
        {"name":"sugar","qty":800,"unit":"g"}]}"#).unwrap();
    let s = scale_recipe(&req).unwrap();
    assert_eq!(s.ingredients[0].base_qty, 360.0); // 1.5 cup = 360 ml
    assert_eq!(s.ingredients[1].practical_qty, 1.5);
    assert_eq!(s.ingredients[2].scaled_qty, 1.2);
    assert_eq!(s.ingredients[2].scaled_unit, "kg");
    assert!(s.ingredients[2].bakers_pct.is_none()); // no flour
}

#[test]
fn errors_are_reported() {
    let bad = json::parse(r#"{"base_servings":0,"target_servings":2,"ingredients":[{"name":"a","qty":1,"unit":"g"}]}"#).unwrap();
    assert!(scale_recipe(&bad).is_err());
    let bad = json::parse(r#"{"base_servings":1,"target_servings":2,"ingredients":[{"name":"a","qty":1,"unit":"bucket"}]}"#).unwrap();
    assert!(scale_recipe(&bad).is_err());
    let bad = json::parse(r#"{"base_servings":1,"target_servings":2,"ingredients":[]}"#).unwrap();
    assert!(scale_recipe(&bad).is_err());
}

#[test]
fn grafico_deterministic() {
    let s = scale_recipe(&demo_request()).unwrap();
    assert_eq!(grafico_svg(&s), grafico_svg(&s));
}

#[test]
fn page_trilingual_and_readmes_linked() {
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "ara1903-lang", "\"en\":{", "\"pt\":{", "\"es\":{"] {
        assert!(PAGE.contains(frag), "page missing {}", frag);
    }
    let seg = PAGE.split("const I18N=").nth(1).unwrap().split(";\nlet lang").next().unwrap();
    for key in ["title", "subtitle", "hero", "ingredients", "factor", "servings", "mass", "volume", "bakers", "perserving", "practical", "tryit", "tryhint", "run", "ok", "err", "limits"] {
        assert_eq!(seg.matches(&format!("\"{}\":", key)).count(), 3, "key {}", key);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
