//! Windows starts this after the logon. It only starts `gpu-unlock.exe after-start` next to it,
//! hidden, because gpu-unlock.exe itself is a console program and would open a black window.
#![windows_subsystem = "windows"]

use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn main() {
    let Some(exe) = std::env::current_exe().ok().map(|p| p.with_file_name("gpu-unlock.exe")) else {
        return;
    };
    let _ = Command::new(exe).args(["after-start", "--wait"]).creation_flags(CREATE_NO_WINDOW).spawn();
}
