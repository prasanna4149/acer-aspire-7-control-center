//! Tells the app when the laptop wakes up.

use windows::Win32::{
    Foundation::HANDLE,
    System::Power::{DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, PowerRegisterSuspendResumeNotification},
    UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC},
};

type Woke = Box<dyn Fn() + Send + Sync>;

/// The registration lasts as long as the app.
pub fn watch(woke: impl Fn() + Send + Sync + 'static) {
    let context = Box::into_raw(Box::new(Box::new(woke) as Woke));
    let parameters = Box::into_raw(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
        Callback: Some(changed),
        Context: context.cast(),
    }));
    let mut registration = core::ptr::null_mut();
    // SAFETY: both boxes are never freed, so they are valid for every callback.
    let _ = unsafe {
        PowerRegisterSuspendResumeNotification(
            DEVICE_NOTIFY_CALLBACK,
            HANDLE(parameters.cast()),
            &mut registration,
        )
    };
}

unsafe extern "system" fn changed(
    context: *const core::ffi::c_void,
    event: u32,
    _setting: *const core::ffi::c_void,
) -> u32 {
    if event == PBT_APMRESUMEAUTOMATIC {
        // SAFETY: the closure made in `watch`.
        let woke = unsafe { &*context.cast::<Woke>() };
        woke();
    }
    0
}
