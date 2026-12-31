// scanmem: scan a process's rw memory for f32 values in a range.
// modes:
//   scanmem PID scan LO HI            -> write all addrs with f32 in [lo,hi] to hits.bin (u64 list)
//   scanmem PID narrow LO HI          -> read hits.bin, keep addrs whose current f32 in [lo,hi]
//   scanmem PID delta LO HI           -> read hits.bin+vals.bin, keep addrs whose value delta in [lo,hi]
//   scanmem PID read                  -> print first 30 hits with values
// vals.bin stores f32 bits (u32) parallel to hits.bin from the last scan/narrow.
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::convert::TryInto;

fn regions(pid: u32) -> Vec<(u64, u64)> {
    let maps = fs::read_to_string(format!("/proc/{}/maps", pid)).unwrap();
    let mut out = Vec::new();
    for line in maps.lines() {
        let mut it = line.split_whitespace();
        let range = it.next().unwrap();
        let perms = it.next().unwrap();
        if !perms.starts_with("rw") { continue; }
        let mut ab = range.split('-');
        let a = u64::from_str_radix(ab.next().unwrap(), 16).unwrap();
        let b = u64::from_str_radix(ab.next().unwrap(), 16).unwrap();
        // skip tiny and huge-framebuffer-ish regions > 200MB (graphics)
        if b - a < 8 || b - a > 220 * 1048576 { continue; }
        out.push((a, b));
    }
    out
}

fn read_region(pid: u32, a: u64, b: u64) -> Vec<u8> {
    let mut mem = fs::File::open(format!("/proc/{}/mem", pid)).unwrap();
    use std::os::unix::fs::FileExt;
    let mut buf = vec![0u8; (b - a) as usize];
    let _ = mem.read_at(&mut buf, a);
    buf
}

fn save(hits: &[u64], vals: &[u32]) {
    let mut h = fs::File::create("/tmp/hits.bin").unwrap();
    for x in hits { h.write_all(&x.to_le_bytes()).unwrap(); }
    let mut v = fs::File::create("/tmp/vals.bin").unwrap();
    for x in vals { v.write_all(&x.to_le_bytes()).unwrap(); }
}

fn load() -> (Vec<u64>, Vec<u32>) {
    let hb = fs::read("/tmp/hits.bin").unwrap();
    let vb = fs::read("/tmp/vals.bin").unwrap();
    let hits = hb.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let vals = vb.chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    (hits, vals)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let pid: u32 = args[1].parse().unwrap();
    let mode = args[2].as_str();
    match mode {
        "scan" | "narrow" => {
            let lo: f32 = args[3].parse().unwrap();
            let hi: f32 = args[4].parse().unwrap();
            let mut hits = Vec::new();
            let mut vals = Vec::new();
            if mode == "scan" {
                for (a, b) in regions(pid) {
                    let buf = read_region(pid, a, b);
                    for off in (0..buf.len().saturating_sub(4)).step_by(4) {
                        let bits = u32::from_le_bytes(buf[off..off+4].try_into().unwrap());
                        let f = f32::from_bits(bits);
                        if f >= lo && f <= hi {
                            hits.push(a + off as u64);
                            vals.push(bits);
                        }
                    }
                }
            } else {
                let (old, _) = load();
                let mem = fs::File::open(format!("/proc/{}/mem", pid)).unwrap();
                use std::os::unix::fs::FileExt;
                for &addr in &old {
                    let mut b4 = [0u8; 4];
                    if mem.read_at(&mut b4, addr).is_ok() {
                        let bits = u32::from_le_bytes(b4);
                        let f = f32::from_bits(bits);
                        if f >= lo && f <= hi {
                            hits.push(addr);
                            vals.push(bits);
                        }
                    }
                }
            }
            println!("{} hits", hits.len());
            save(&hits, &vals);
        }
        "delta" => {
            let lo: f32 = args[3].parse().unwrap();
            let hi: f32 = args[4].parse().unwrap();
            let (old, oldvals) = load();
            let mem = fs::File::open(format!("/proc/{}/mem", pid)).unwrap();
            use std::os::unix::fs::FileExt;
            let mut hits = Vec::new();
            let mut vals = Vec::new();
            for (i, &addr) in old.iter().enumerate() {
                let mut b4 = [0u8; 4];
                if mem.read_at(&mut b4, addr).is_ok() {
                    let bits = u32::from_le_bytes(b4);
                    let f = f32::from_bits(bits);
                    let fold = f32::from_bits(oldvals[i]);
                    let d = f - fold;
                    if d >= lo && d <= hi {
                        hits.push(addr);
                        vals.push(bits);
                    }
                }
            }
            println!("{} hits", hits.len());
            save(&hits, &vals);
        }
        "read" => {
            let (old, _) = load();
            let mem = fs::File::open(format!("/proc/{}/mem", pid)).unwrap();
            use std::os::unix::fs::FileExt;
            for &addr in old.iter().take(40) {
                let mut b4 = [0u8; 4];
                if mem.read_at(&mut b4, addr).is_ok() {
                    println!("{:#x} = {}", addr, f32::from_bits(u32::from_le_bytes(b4)));
                }
            }
            println!("total {}", old.len());
        }
        _ => eprintln!("bad mode"),
    }
}
