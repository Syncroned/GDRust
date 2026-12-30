use gd_level::package::LevelPackage;
use std::collections::BTreeSet;
fn main() {
    let anim: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string("/home/ubuntu/repos/gdplayer-source/assets/animations.json").unwrap()
    ).unwrap();
    let anim_ids: BTreeSet<i64> = anim.as_object().unwrap().keys()
        .filter_map(|k| k.parse::<i64>().ok().map(|v| v.abs())).collect();
    for entry in std::fs::read_dir("fixtures/official").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().map(|e| e != "gmd").unwrap_or(true) { continue; }
        let Ok(package) = LevelPackage::open(&path) else { continue };
        let ids: BTreeSet<i64> = package.level.objects.iter().filter_map(|o| o.id()).map(|v| v as i64).collect();
        let found: Vec<i64> = ids.intersection(&anim_ids).copied().collect();
        println!("{}: {} unique ids, animated: {:?}", path.file_name().unwrap().to_string_lossy(), ids.len(), found);
    }
}
