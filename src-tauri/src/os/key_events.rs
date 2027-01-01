//! Fn and lock keys. The vendor service writes each one to the Windows log `OutLog` as `Arg001^<code>`.
//! Reading it needs no admin rights. See docs/hardware/keys-and-events.md.

use windows::{
    Win32::System::EventLog::{
        EVT_HANDLE, EVT_SUBSCRIBE_NOTIFY_ACTION, EvtRender, EvtRenderEventXml, EvtSubscribe,
        EvtSubscribeActionDeliver, EvtSubscribeToFutureEvents,
    },
    core::w,
};

type Found = Box<dyn Fn(u16) + Send + Sync>;

/// Calls `found` with every code from now on. False when the log cannot be watched.
/// The subscription lasts as long as the app.
pub fn watch(found: impl Fn(u16) + Send + Sync + 'static) -> bool {
    let context = Box::into_raw(Box::new(Box::new(found) as Found));
    // SAFETY: the context is never freed, so it is valid for every callback.
    let subscription = unsafe {
        EvtSubscribe(
            None,
            None,
            w!("OutLog"),
            w!("*[System/Provider[@Name='PowerBIOSServer_Out']]"),
            None,
            Some(context as *const _),
            Some(deliver),
            EvtSubscribeToFutureEvents.0,
        )
    };
    subscription.is_ok()
}

unsafe extern "system" fn deliver(
    action: EVT_SUBSCRIBE_NOTIFY_ACTION,
    context: *const core::ffi::c_void,
    event: EVT_HANDLE,
) -> u32 {
    if action != EvtSubscribeActionDeliver {
        return 0;
    }
    let mut text = [0u16; 4096];
    let (mut used, mut values) = (0, 0);
    // SAFETY: the buffer length is passed in bytes.
    let rendered = unsafe {
        EvtRender(
            None,
            event,
            EvtRenderEventXml.0,
            size_of_val(&text) as u32,
            Some(text.as_mut_ptr().cast()),
            &mut used,
            &mut values,
        )
    };
    // A message too long for the buffer is not a key.
    if rendered.is_ok()
        && let Some(found) = code(&super::wide_text(&text))
    {
        // SAFETY: the closure made in `watch`.
        let report = unsafe { &*context.cast::<Found>() };
        report(found);
    }
    0
}

/// Only a message that is exactly `Arg001^<number>`.
fn code(xml: &str) -> Option<u16> {
    let rest = xml.split_once("<Data>Arg001^")?.1;
    let (number, _) = rest.split_once("</Data>")?;
    if number.bytes().all(|b| b.is_ascii_digit()) { number.parse().ok() } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_only_whole_key_messages() {
        let event =
            |data: &str| format!("<Event><EventData><Data>{data}</Data></EventData></Event>");
        assert_eq!(code(&event("Arg001^89")), Some(89));
        assert_eq!(code(&event("Arg001^202")), Some(202));
        for other in ["Arg001^", "Arg001^89 x", "Arg001^-1", "s^w_arg255^Arg001^89", "Arg001^99999"]
        {
            assert_eq!(code(&event(other)), None, "{other}");
        }
    }
}
