//! tor-netdoc reads `SystemTime::min_value()` while parsing every consensus.
//! saturating-time before 0.6.0 never finished computing it on Windows, where
//! `SystemTime` has 100ns resolution, so bootstrap hung forever. This checks
//! the version Arti uses.

use saturating_time::SaturatingTime;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

#[test]
fn time_limits_are_found_on_this_platform() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let limits = (
            SystemTime::min_value(),
            SystemTime::max_value(),
            Instant::min_value(),
            Instant::max_value(),
        );
        tx.send(limits).unwrap();
    });

    let (min_time, max_time, min_instant, max_instant) = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("saturating-time limits did not resolve");

    assert!(min_time < SystemTime::UNIX_EPOCH);
    assert!(max_time > SystemTime::now());
    assert!(min_time.checked_sub(Duration::from_secs(1)).is_none());
    assert!(max_time.checked_add(Duration::from_secs(1)).is_none());
    assert!(min_instant < max_instant);
}
