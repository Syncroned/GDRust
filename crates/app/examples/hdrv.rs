fn main() {
    for path in ["fixtures/external/gamemode-test.gmd", "fixtures/minimal.gmd", "fixtures/external/signal-drift.gmd"] {
        let package = gd_level::LevelPackage::open(path).unwrap();
        let get = |k: &str| package.level.header.get(k).unwrap_or("-").to_string();
        println!("{} kA22={} kA4={} kA2={}", path, get("kA22"), get("kA4"), get("kA2"));
    }
}
