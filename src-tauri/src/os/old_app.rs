//! Switches the old Control Center off, and back on. Nothing is removed or renamed.
//!
//! The vendor service stays, because it reports the keys, and `LaunchFnkey.exe` stays, because the
//! service copies it back. Only running `AddFn.exe`, whose job is to start the old app, is denied.

use std::{
    fs::OpenOptions, io::ErrorKind, os::windows::fs::OpenOptionsExt,
    os::windows::process::CommandExt, process::Command,
};

pub const ARGUMENT: &str = "--old-app";
const STARTER: &str = r"C:\Program Files (x86)\ControlCenter\DCHU\AddFn.exe";
/// The right to run a file.
const FILE_EXECUTE: u32 = 0x20;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// True while Windows refuses to run the starter.
pub fn is_blocked() -> bool {
    let open = OpenOptions::new().access_mode(FILE_EXECUTE).open(STARTER);
    matches!(open, Err(e) if e.kind() == ErrorKind::PermissionDenied)
}

/// Asks for admin rights unless it already is as wanted.
pub fn set_blocked(blocked: bool) -> Result<(), String> {
    if is_blocked() == blocked {
        return Ok(());
    }
    super::elevate::run(&format!("{ARGUMENT} {}", if blocked { "off" } else { "on" }))?;
    if is_blocked() == blocked {
        Ok(())
    } else {
        Err("Windows did not change the permission".into())
    }
}

/// The elevated side. `*S-1-1-0` is Everyone: the starter may run with system rights.
pub fn helper(blocked: bool) -> i32 {
    if blocked && !super::system::is_this_laptop() {
        return 1;
    }
    let change: [&str; 2] =
        if blocked { ["/deny", "*S-1-1-0:(X)"] } else { ["/remove:d", "*S-1-1-0"] };
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let icacls = std::path::PathBuf::from(system).join(r"System32\icacls.exe");
    let result =
        Command::new(icacls).arg(STARTER).args(change).creation_flags(CREATE_NO_WINDOW).status();
    i32::from(!result.is_ok_and(|status| status.success()))
}
