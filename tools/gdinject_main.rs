use gdlib::cclocallevels::gdlevel::version::GDVersion;
use gdlib::cclocallevels::gdlevel::{CCLocalLevels, GDLevel};
use gdlib::core::io::{decrypt_file, encrypt_savefile_str};
use std::path::PathBuf;

fn main() {
    let dat = "/home/ubuntu/.wine12/drive_c/users/ubuntu/AppData/Local/GeometryDash/CCLocalLevels.dat";
    let dat_path = PathBuf::from(dat);
    let mut levels = CCLocalLevels::from_decrypted(decrypt_file(dat_path.clone()).expect("decrypt")).expect("parse");
    levels.levels.clear();
    let mut n = 0;
    for f in std::fs::read_dir("/home/ubuntu/repos/gd-runtime/fixtures/official").unwrap() {
        #[allow(unused)]
        let p = f.unwrap().path();
        if p.file_name().map(|e| e == "clubstep.gmd").unwrap_or(false) {
            match GDLevel::from_gmd(p.clone()) {
                Ok(mut level) => {
                    level.identity.binary_version = GDVersion::GD22091;
                    level.flags.is_editable = true;
                    levels.add_level(level);
                    n += 1;
                }
                Err(e) => eprintln!("skip {}: {e:?}", p.display()),
            }
        }
    }
    let s = levels.serialise_to_string();
    std::fs::write(&dat_path, encrypt_savefile_str(&s)).expect("write");
    println!("injected {} official levels", n);
}
