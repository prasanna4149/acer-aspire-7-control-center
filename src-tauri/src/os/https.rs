//! One plain question to a website, through Windows itself. Nothing is sent besides the address, the
//! name of the app and the kind of answer wanted: no cookies, no sign-in, and no second address if the
//! site points elsewhere.

use std::{
    ffi::c_void,
    time::{Duration, Instant},
};
use windows::{
    Win32::Networking::WinHttp::*,
    core::{HSTRING, PCWSTR, w},
};

/// For each step: finding the address, connecting, sending, and every part of the answer.
const STEP_MS: i32 = 10_000;
/// For the whole answer, so that a slow site cannot hold on to the thread.
const ANSWER: Duration = Duration::from_secs(30);

#[derive(Debug, PartialEq)]
pub enum Failed {
    /// There was no connection, so nothing was asked.
    NotSent(String),
    Answer(String),
}

/// Closes itself. Made in the order in which the next one needs it, and dropped the other way round.
struct Handle(*mut c_void);

impl Handle {
    fn new(raw: *mut c_void) -> Result<Self, Failed> {
        if raw.is_null() {
            Err(not_sent(windows::core::Error::from_thread()))
        } else {
            Ok(Self(raw))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle is open and nobody else has it.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn not_sent(why: windows::core::Error) -> Failed {
    Failed::NotSent(format!("no connection ({:#010x})", why.code().0))
}

fn no_answer(why: windows::core::Error) -> Failed {
    Failed::Answer(format!("no answer ({:#010x})", why.code().0))
}

/// The answer to a GET over https, refused when it is longer than `limit` bytes.
pub fn get(host: &str, path: &str, accept: &str, limit: usize) -> Result<Vec<u8>, Failed> {
    let (host, path) = (HSTRING::from(host), HSTRING::from(path));
    let accept: Vec<u16> = format!("Accept: {accept}\r\n").encode_utf16().collect();
    let off = WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_AUTHENTICATION;
    // SAFETY: the handles and texts live until the end, and every buffer is passed with its real length.
    unsafe {
        let session = Handle::new(WinHttpOpen(
            w!("Control-Center"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, STEP_MS, STEP_MS, STEP_MS, STEP_MS).map_err(not_sent)?;
        let site = Handle::new(WinHttpConnect(session.0, &host, 443, 0))?;
        let question = Handle::new(WinHttpOpenRequest(
            site.0,
            w!("GET"),
            &path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSetOption(
            Some(question.0.cast_const()),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(&off.to_le_bytes()),
        )
        .map_err(not_sent)?;
        WinHttpSendRequest(question.0, Some(&accept), None, 0, 0, 0).map_err(not_sent)?;
        WinHttpReceiveResponse(question.0, std::ptr::null_mut()).map_err(no_answer)?;

        let (mut status, mut size) = (0u32, size_of::<u32>() as u32);
        WinHttpQueryHeaders(
            question.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
        .map_err(no_answer)?;
        if status != 200 {
            return Err(Failed::Answer(format!("the site answered {status}")));
        }
        let end = Instant::now() + ANSWER;
        let mut answer = Vec::new();
        let mut part = [0u8; 8192];
        loop {
            let mut read = 0;
            WinHttpReadData(question.0, part.as_mut_ptr().cast(), part.len() as u32, &mut read)
                .map_err(no_answer)?;
            if read == 0 {
                return Ok(answer);
            }
            answer.extend_from_slice(&part[..read as usize]);
            if answer.len() > limit {
                return Err(Failed::Answer("the answer is too long".into()));
            }
            if Instant::now() > end {
                return Err(Failed::Answer("the answer takes too long".into()));
            }
        }
    }
}
