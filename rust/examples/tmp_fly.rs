use claude_mascot::platform::{initialize, NativeHost};
use std::time::{Duration, Instant};
fn main() {
    initialize().unwrap();
    let mut a = std::env::args().skip(1).map(|v| v.parse::<f64>().unwrap());
    let (floor, speed, seconds) = (a.next().unwrap(), a.next().unwrap(), a.next().unwrap());
    let mut host = NativeHost::new("fly", 60, 60).unwrap().with_room().unwrap();
    let picture = vec![0xFFFF_00C8u32; 3600];
    let start = Instant::now();
    let mut n = 0u32;
    while start.elapsed().as_secs_f64() < seconds {
        let t = start.elapsed().as_secs_f64() * speed;
        let way = t % 2400.0;
        let x = 200.0 + if way < 1200.0 { way } else { 2400.0 - way };
        host.present_changed(&picture, None, x as i32, floor as i32)
            .unwrap();
        host.set_visible(true);
        NativeHost::pump();
        n += 1;
        let next = start + Duration::from_secs_f64(f64::from(n) / 120.0);
        NativeHost::wait_precise(next.saturating_duration_since(Instant::now()));
    }
}
