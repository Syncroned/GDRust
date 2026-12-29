fn main() {
    let library = gd_render::assets::SpriteLibrary::load_hd("/home/ubuntu/gd2091/resources-backup").unwrap();
    for name in ["player_01_001.png", "player_01_2_001.png", "ship_01_001.png", "square.png", "block_01_001.png"] {
        if let Some(frame) = library.frame(name) {
            frame.save(format!("/tmp/frame_{}", name)).unwrap();
            println!("{} {}x{}", name, frame.width(), frame.height());
        } else {
            println!("{} MISSING", name);
        }
    }
}
