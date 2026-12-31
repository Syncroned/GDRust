use gd_level::LevelPackage;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&args[1]).unwrap();
    let lo: f32 = args[2].parse().unwrap();
    let hi: f32 = args[3].parse().unwrap();
    let pkg = LevelPackage::from_bytes(&bytes, "gmd").unwrap();
    let mut hits: Vec<(f32, f32, i32, String)> = vec![];
    for o in &pkg.level.objects {
        let x = o.x().unwrap_or(0.0);
        let y = o.y().unwrap_or(0.0);
        if x >= lo && x <= hi {
            hits.push((x, y, o.id().unwrap_or(0), o.get("6").unwrap_or("").to_string()));
        }
    }
    hits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    for h in hits {
        println!("x{:.1} y{:.1} id{} rot{}", h.0, h.1, h.2, h.3);
    }
}
