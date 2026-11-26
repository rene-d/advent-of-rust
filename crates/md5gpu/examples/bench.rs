use std::time::Instant;
fn main() {
    let t = Instant::now();
    let gpu = md5gpu::Md5Gpu::new().unwrap();
    println!("init      : {:?}", t.elapsed());
    for n in [1u32 << 23, 1 << 23, 1 << 26] {
        let t = Instant::now();
        let r = gpu.search(b"abbhdwsy", 0, n, 0x00F0_FFFF);
        let e = t.elapsed();
        println!(
            "search {n:>9} : {e:?}  ({:.2} GH/s, {} hits)",
            f64::from(n) / e.as_secs_f64() / 1e9,
            r.len()
        );
    }
    let t = Instant::now();
    let r = gpu.stretch(b"abc", 0, 1 << 15, 2016);
    let e = t.elapsed();
    println!(
        "stretch 32768×2017 : {e:?}  ({:.2} GH/s) {}",
        32768.0 * 2017.0 / e.as_secs_f64() / 1e9,
        r.len()
    );
}
