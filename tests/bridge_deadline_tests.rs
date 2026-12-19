#![cfg(unix)]
use plugin_render_bridge::bridge::{BridgeError, BridgeRenderer};
use std::path::Path;
use std::time::{Duration, Instant};

fn script(dir: &Path, body: &str) -> std::path::PathBuf {
    let path = dir.join("fixture-child");
    std::fs::write(&path, format!("#!/usr/bin/env python3\n{body}")).unwrap();
    path
}

#[test]
fn noisy_startup_cannot_accept_late_ready() {
    let dir = tempfile::tempdir().unwrap();
    let child = script(
        dir.path(),
        r#"import sys, time
end = time.monotonic() + 7
line = '{"noise":"' + 'x' * 60000 + '"}\n'
while time.monotonic() < end:
    sys.stdout.write(line)
    sys.stdout.flush()
print('{"status":"ready","name":"too-late"}', flush=True)
time.sleep(30)
"#,
    );
    let start = Instant::now();
    let result = BridgeRenderer::spawn(Path::new("python3"), &child, 44100, 512, None);
    assert!(matches!(result, Err(BridgeError::ReadyTimeout)));
    assert!(start.elapsed() < Duration::from_secs(10));
}

fn stalled_command(read_command: bool) {
    let dir = tempfile::tempdir().unwrap();
    let script_body = format!(
        r#"import sys, time, pathlib
marker = pathlib.Path(__file__).with_suffix(".marker")
first = not marker.exists()
marker.touch()
print('{{"status":"ready","name":"fixture"}}', flush=True)
if first:
    {read}
    time.sleep(90)
for line in sys.stdin:
    print('{{"ok":true}}', flush=True)
"#,
        read = if read_command {
            "sys.stdin.readline()"
        } else {
            "pass"
        }
    );
    let child = script(dir.path(), &script_body);
    let mut bridge = BridgeRenderer::spawn(Path::new("python3"), &child, 44100, 512, None).unwrap();
    let data = vec![1; if read_command { 8 } else { 16 * 1024 * 1024 }];
    let start = Instant::now();
    assert!(matches!(
        bridge.bridge_set_state(&data),
        Err(BridgeError::CommandTimeout)
    ));
    assert!(start.elapsed() < Duration::from_secs(35));
    assert!(!bridge.is_alive());
    bridge.respawn().unwrap();
    bridge.bridge_set_state(&[1, 2, 3]).unwrap();
    let start = Instant::now();
    drop(bridge);
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn response_stall_is_bounded_and_respawnable() {
    stalled_command(true);
}

#[test]
fn blocked_large_state_write_is_bounded_and_respawnable() {
    stalled_command(false);
}

#[test]
fn stalled_child_drop_is_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let child = script(
        dir.path(),
        "import time\nprint('{\"status\":\"ready\",\"name\":\"fixture\"}', flush=True)\ntime.sleep(90)\n",
    );
    let bridge = BridgeRenderer::spawn(Path::new("python3"), &child, 44100, 512, None).unwrap();
    let start = Instant::now();
    drop(bridge);
    assert!(start.elapsed() < Duration::from_secs(2));
}

/// A fixture child that reports ready, answers commands, and on `quit`
/// exits with `exit_code` (or ignores it and sleeps when `None`).
fn quitting_child(dir: &Path, exit_code: Option<i32>) -> std::path::PathBuf {
    let on_quit = match exit_code {
        Some(code) => format!("sys.exit({code})"),
        None => "time.sleep(90)".to_string(),
    };
    script(
        dir,
        &format!(
            r#"import sys, time, json
print('{{"status":"ready","name":"fixture"}}', flush=True)
for line in sys.stdin:
    if json.loads(line).get("cmd") == "quit":
        {on_quit}
    print('{{"ok":true}}', flush=True)
"#
        ),
    )
}

#[test]
fn shutdown_reports_clean_exit() {
    let dir = tempfile::tempdir().unwrap();
    let child = quitting_child(dir.path(), Some(0));
    let mut bridge = BridgeRenderer::spawn(Path::new("python3"), &child, 44100, 512, None).unwrap();
    bridge.bridge_set_state(&[1, 2, 3]).unwrap();
    let status = bridge.shutdown(Duration::from_secs(5)).unwrap();
    assert!(status.success(), "{status:?}");
}

#[test]
fn shutdown_with_unbounded_timeout_waits_for_exit() {
    let dir = tempfile::tempdir().unwrap();
    let child = quitting_child(dir.path(), Some(0));
    let bridge = BridgeRenderer::spawn(Path::new("python3"), &child, 44100, 512, None).unwrap();
    let status = bridge.shutdown(Duration::MAX).unwrap();
    assert!(status.success(), "{status:?}");
}

#[test]
fn shutdown_reports_failed_exit() {
    let dir = tempfile::tempdir().unwrap();
    let child = quitting_child(dir.path(), Some(3));
    let bridge = BridgeRenderer::spawn(Path::new("python3"), &child, 44100, 512, None).unwrap();
    let status = bridge.shutdown(Duration::from_secs(5)).unwrap();
    assert_eq!(status.code(), Some(3));
}

#[test]
fn shutdown_of_hung_child_times_out_and_kills_it() {
    let dir = tempfile::tempdir().unwrap();
    let child = quitting_child(dir.path(), None);
    let bridge = BridgeRenderer::spawn(Path::new("python3"), &child, 44100, 512, None).unwrap();
    let pid = bridge.child_id();
    let start = Instant::now();
    assert!(matches!(
        bridge.shutdown(Duration::from_millis(300)),
        Err(BridgeError::CommandTimeout)
    ));
    assert!(start.elapsed() < Duration::from_secs(2));
    // The child was killed and reaped, so the PID no longer refers to it.
    assert_ne!(unsafe { libc::kill(pid as i32, 0) }, 0);
}
