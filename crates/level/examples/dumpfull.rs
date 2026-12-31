use gd_level::LevelPackage;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&args[1]).unwrap();
    let lo: f32 = args[2].parse().unwrap();
    let hi: f32 = args[3].parse().unwrap();
    let pkg = LevelPackage::from_bytes(&bytes, "gmd").unwrap();
    for o in &pkg.level.objects {
        let x = o.x().unwrap_or(0.0);
        if x >= lo && x <= hi {
            println!("x{} y{} id{} :: {}", x, o.y().unwrap_or(0.0), o.id().unwrap_or(0), o.serialize());
        }
    }
}
