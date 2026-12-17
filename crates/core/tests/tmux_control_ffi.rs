//! Exercises the tmux control-mode FFI surface against real tmux.
//! Ignored by default (needs tmux >= 3.3): run with `--ignored`.
#![cfg(unix)]

use std::process::Command;
use std::time::Duration;

use moonterm_core::ffi::{
    MoonTermFfiBytes, MoonTermFfiStatus, MoonTermFfiTmuxNotificationBatch, moonterm_buffer_free,
    moonterm_tmux_control_close, moonterm_tmux_control_notifications_free, moonterm_tmux_control_open,
    moonterm_tmux_control_poll, moonterm_tmux_control_send,
};
use moonterm_core::tmux_control_core::session::ControlSession;

#[test]
#[ignore = "requires tmux >= 3.3"]
fn ffi_control_open_poll_send_close() {
    let binary = b"tmux";
    let socket = format!("moonterm-ffi-tmux-{}", std::process::id());
    let session_name = b"moontermffi";

    let mut handle: *mut ControlSession = std::ptr::null_mut();
    let status = unsafe {
        moonterm_tmux_control_open(
            binary.as_ptr(),
            binary.len(),
            socket.as_ptr(),
            socket.len(),
            session_name.as_ptr(),
            session_name.len(),
            &mut handle,
        )
    };
    assert_eq!(status, MoonTermFfiStatus::Ok);
    assert!(!handle.is_null());

    let mut received = false;
    for _ in 0..40 {
        let mut batch = MoonTermFfiTmuxNotificationBatch {
            notifications_ptr: std::ptr::null_mut(),
            notifications_len: 0,
            notifications_capacity: 0,
        };
        assert_eq!(
            unsafe { moonterm_tmux_control_poll(handle, &mut batch) },
            MoonTermFfiStatus::Ok
        );
        if batch.notifications_len > 0 {
            received = true;
        }
        unsafe { moonterm_tmux_control_notifications_free(&mut batch) };
        if received {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(received, "expected control notifications via FFI");

    let command = b"display-message -p moonterm-ffi-ok";
    let mut output = MoonTermFfiBytes {
        ptr: std::ptr::null_mut(),
        len: 0,
        capacity: 0,
    };
    assert_eq!(
        unsafe { moonterm_tmux_control_send(handle, command.as_ptr(), command.len(), &mut output) },
        MoonTermFfiStatus::Ok
    );
    unsafe { moonterm_buffer_free(output) };

    // A newline would make tmux run a second, injected command.
    let injected = b"display-message -p one\nkill-server";
    assert_eq!(
        unsafe { moonterm_tmux_control_send(handle, injected.as_ptr(), injected.len(), &mut output) },
        MoonTermFfiStatus::InvalidArgument
    );
    let command = b"display-message -p still-alive";
    assert_eq!(
        unsafe { moonterm_tmux_control_send(handle, command.as_ptr(), command.len(), &mut output) },
        MoonTermFfiStatus::Ok
    );
    let alive = unsafe { std::slice::from_raw_parts(output.ptr, output.len) };
    assert!(String::from_utf8_lossy(alive).contains("still-alive"));
    unsafe { moonterm_buffer_free(output) };

    unsafe { moonterm_tmux_control_close(handle) };
    let _ = Command::new("tmux")
        .args(["-L", &socket, "kill-server"])
        .output();
}
