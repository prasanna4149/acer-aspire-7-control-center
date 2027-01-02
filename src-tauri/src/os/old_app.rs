//! Switches the old Control Center off, and back on. Nothing is removed or renamed.
//!
//! The vendor service stays, because it reports the keys, and `LaunchFnkey.exe` stays, because the
//! service copies it back. Only running `AddFn.exe`, whose job is to start the old app, is denied.

use std::{
    ffi::c_void, fs::OpenOptions, io::ErrorKind, os::windows::fs::OpenOptionsExt,
    os::windows::process::CommandExt, path::Path, process::Command,
};
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree},
        Security::{
            ACCESS_ALLOWED_ACE, ACL,
            Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT, SetNamedSecurityInfoW},
            DACL_SECURITY_INFORMATION, DeleteAce, GetAce, INHERITED_ACE, IsWellKnownSid,
            PSECURITY_DESCRIPTOR, PSID, WinWorldSid,
        },
    },
    core::HSTRING,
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
    if !blocked {
        return i32::from(allow_running(Path::new(STARTER)).is_err());
    }
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let icacls = std::path::PathBuf::from(system).join(r"System32\icacls.exe");
    i32::from(!deny_running(&icacls, Path::new(STARTER)))
}

fn deny_running(icacls: &Path, file: &Path) -> bool {
    let mut command = Command::new(icacls);
    command.arg(file).args(["/deny", "*S-1-1-0:(X)"]).creation_flags(CREATE_NO_WINDOW);
    command.output().is_ok_and(|output| output.status.success())
}

/// ACE type of a deny entry.
const DENY: u8 = 1;

/// Takes back only the right to run from what Everyone is denied on the file itself. Other deny
/// entries were there before this app, and stay.
fn allow_running(file: &Path) -> windows::core::Result<()> {
    let name = HSTRING::from(file);
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: Windows makes the descriptor, and `dacl` points into it. It is freed below.
    unsafe {
        GetNamedSecurityInfoW(
            &name,
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(&mut dacl),
            None,
            &mut descriptor,
        )
        .ok()?;
    }
    let result = (|| {
        if dacl.is_null() {
            return Ok(());
        }
        // SAFETY: a valid ACL. Backwards, so that a deleted entry moves none still to be seen.
        unsafe {
            for index in (0..u32::from((*dacl).AceCount)).rev() {
                let mut entry: *mut c_void = std::ptr::null_mut();
                GetAce(dacl, index, &mut entry)?;
                // Allow and deny entries have the same layout.
                let entry = &mut *entry.cast::<ACCESS_ALLOWED_ACE>();
                let ours = entry.Header.AceType == DENY
                    && u32::from(entry.Header.AceFlags) & INHERITED_ACE.0 == 0
                    && entry.Mask & FILE_EXECUTE != 0
                    && IsWellKnownSid(PSID((&raw mut entry.SidStart).cast()), WinWorldSid)
                        .as_bool();
                if !ours {
                    continue;
                }
                entry.Mask &= !FILE_EXECUTE;
                if entry.Mask == 0 {
                    DeleteAce(dacl, index)?;
                }
            }
            SetNamedSecurityInfoW(
                &name,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(dacl),
                None,
            )
            .ok()
        }
    })();
    // SAFETY: made by Windows above.
    unsafe { LocalFree(Some(HLOCAL(descriptor.0))) };
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_to_run_is_given_back() {
        let folder = crate::test_folder("old-app");
        let file = folder.join("starter.exe");
        std::fs::write(&file, b"x").unwrap();
        let system = std::env::var_os("SystemRoot").unwrap();
        let icacls = std::path::PathBuf::from(system).join(r"System32\icacls.exe");
        let run = |args: &[&str]| {
            let output = Command::new(&icacls).arg(&file).args(args).output().unwrap();
            assert!(output.status.success());
            String::from_utf8_lossy(&output.stdout).into_owned()
        };
        let can_run = || OpenOptions::new().access_mode(FILE_EXECUTE).open(&file).map(drop).is_ok();
        let denied = |text: String| text.matches("(DENY)").count();

        // Only our entry: it goes.
        assert!(deny_running(&icacls, &file));
        assert!(!can_run());
        allow_running(&file).unwrap();
        assert!(can_run());
        assert_eq!(denied(run(&[])), 0);

        // One from before stays.
        run(&["/deny", "*S-1-1-0:(WEA)"]);
        assert!(deny_running(&icacls, &file));
        allow_running(&file).unwrap();
        assert!(can_run());
        assert_eq!(denied(run(&[])), 1);
        assert!(OpenOptions::new().access_mode(0x10).open(&file).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
