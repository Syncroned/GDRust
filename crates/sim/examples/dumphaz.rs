use gd_level::LevelPackage;
use gd_sim::level::StaticLevelCollision;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&args[1]).unwrap();
    let lo: f64 = args[2].parse().unwrap();
    let hi: f64 = args[3].parse().unwrap();
    let pkg = LevelPackage::from_bytes(&bytes, "gmd").unwrap();
    let collision = StaticLevelCollision::from_level(&pkg.level);
    for h in collision.hazards.iter() {
        let b = match h {
            gd_sim::world::HazardObject::Rect(b) => *b,
            gd_sim::world::HazardObject::Circle(c) => c.bounds,
        };
        let cx = (b.left + b.right) / 2.0;
        if cx >= lo && cx <= hi {
            println!("x{:.2}-{:.2} y{:.2}-{:.2} (cx{:.1} cy{:.1} w{:.2} h{:.2})", b.left, b.right, b.bottom, b.top, cx, (b.bottom+b.top)/2.0, b.right-b.left, b.top-b.bottom);
        }
    }
}
