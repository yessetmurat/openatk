use std::process;
use std::sync::mpsc;
use std::time::Duration;

use super::*;

#[test]
fn a_second_start_asks_the_first_for_its_window() {
    let name = format!("openatk-test-{}", process::id());
    let (sender, requests) = mpsc::channel();

    let is_first = claim_single_instance(&name, true, move || sender.send(()).unwrap());
    let is_second_silent = claim_single_instance(&name, false, || {});
    assert!(is_first);
    assert!(!is_second_silent);
    assert!(requests.recv_timeout(Duration::from_millis(200)).is_err());

    let is_third = claim_single_instance(&name, true, || {});
    assert!(!is_third);
    assert!(requests.recv_timeout(Duration::from_secs(5)).is_ok());
}
