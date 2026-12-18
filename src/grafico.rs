use crate::nucleo::Scaled;

/// Deterministic SVG: scaled base quantity per ingredient, colored by kind.
pub fn grafico_svg(s: &Scaled) -> String {
    let max = s.ingredients.iter().map(|i| i.base_qty).fold(1.0f64, f64::max);
    let h = 90 + s.ingredients.len() * 54;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" font-family=\"sans-serif\"><rect width=\"760\" height=\"{}\" fill=\"#0b1220\"/><text x=\"32\" y=\"44\" fill=\"#eef4fb\" font-size=\"24\" font-weight=\"bold\">ARA 1903 · scaled base quantity (x{})</text>",
        h, h, s.factor);
    for (idx, ing) in s.ingredients.iter().enumerate() {
        let y = 72 + idx * 54;
        let w = (ing.base_qty / max * 360.0).max(6.0);
        let color = match ing.kind.as_str() {
            "mass" => "#f472b6",
            "volume" => "#fb923c",
            _ => "#facc15",
        };
        out += &format!(
            "<text x=\"32\" y=\"{}\" fill=\"#c8d6e4\" font-size=\"15\">{}</text><rect x=\"250\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"13\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#eef4fb\" font-size=\"16\" font-weight=\"bold\">{} {}</text>",
            y + 20, ing.name, y, w, color, 262.0 + w, y + 20, ing.base_qty, ing.base_unit);
    }
    out += "</svg>\n";
    out
}
