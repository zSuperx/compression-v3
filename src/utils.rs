use std::time::Instant;

pub fn print_bytes(arr: &[u8]) {
    let mut s = String::new();
    for &c in arr {
        if c.is_ascii_alphanumeric() {
            s.push(c as char);
            s.push_str(", ");
        } else {
            s.push('\\');
            s.push_str(&format!("{c}, "));
        }
    }
    let s = s.strip_suffix(", ").unwrap_or("");
    println!("[{s}]");
}


pub fn perf(time: &mut Instant, msg: &str) {
    let now = Instant::now();
    log::info!("{msg}\t Took {:?} ms", (now - *time).as_millis());
    *time = Instant::now();
}
