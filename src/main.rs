use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use travel::*;

fn main() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let zones = [
        "UTC",
        "Asia/Kolkata",
        "America/New_York",
        "Europe/London",
        "Asia/Tokyo",
    ];
    println!("now (unix {now}):");
    for z in zones {
        match load_zone(Path::new("/"), z) {
            Some(tz) => println!("  {z:20} {}", fmt_local(now, offset_at(&tz, now))),
            None => println!("  {z:20} <missing>"),
        }
    }
}
