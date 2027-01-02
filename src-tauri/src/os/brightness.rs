//! The brightness of the laptop's own screen, in percent, as the Windows slider has it. Through WMI,
//! because that is what moves the slider too. No admin rights needed. A read takes about 10 ms.

use std::{
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::System::{
        Com::{
            CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
            CoSetProxyBlanket, CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
        },
        Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE},
        Variant::VARIANT,
        Wmi::{
            IWbemClassObject, IWbemLocator, IWbemServices, WBEM_FLAG_FORWARD_ONLY,
            WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_FLAG_RETURN_WBEM_COMPLETE, WbemLocator,
        },
    },
    core::{BSTR, HSTRING, PCWSTR, w},
};

/// How long the screen may take to arrive at the new value.
const ARRIVES_WITHIN: Duration = Duration::from_secs(2);
/// For one answer of WMI, in milliseconds.
const PATIENCE: i32 = 3000;

/// `None` without a screen of its own, as with the lid closed.
pub fn read() -> Option<u8> {
    with_wmi(now).ok().flatten()
}

/// Sets it and waits until the screen is there. Does nothing while the laptop's own screen is off.
pub fn set(pct: u8) -> Result<(), String> {
    let pct = pct.min(100);
    with_wmi(move |wmi| {
        if now(wmi)?.is_none_or(|now| now == pct) {
            return Ok(());
        }
        send(wmi, pct).map_err(|e| e.message())?;
        let start = Instant::now();
        while now(wmi)? != Some(pct) {
            if start.elapsed() > ARRIVES_WITHIN {
                return Err("Windows kept another brightness".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    })
}

/// On a thread of its own, because COM has to be set up for each thread.
fn with_wmi<T: Send + 'static>(
    work: impl FnOnce(&IWbemServices) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let thread = thread::spawn(move || {
        // SAFETY: closed again below, after everything that uses it is gone.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok().map_err(|e| e.message())?;
        let result = connect().map_err(|e| e.message()).and_then(|wmi| work(&wmi));
        // SAFETY: matches the call above.
        unsafe { CoUninitialize() };
        result
    });
    thread.join().unwrap_or_else(|_| Err("the brightness thread ended".into()))
}

fn connect() -> windows::core::Result<IWbemServices> {
    let none = BSTR::new();
    // SAFETY: plain COM calls with values that outlive them.
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let place = BSTR::from(r"root\WMI");
        let wmi = locator.ConnectServer(&place, &none, &none, &none, 0, &none, None)?;
        CoSetProxyBlanket(
            &wmi,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )?;
        Ok(wmi)
    }
}

/// The first one in use of this class. Only built-in screens are in these classes.
fn screen(wmi: &IWbemServices, class: &str) -> windows::core::Result<Option<IWbemClassObject>> {
    let query = BSTR::from(format!("SELECT * FROM {class} WHERE Active = TRUE"));
    let (mut found, mut count) = ([None], 0);
    // SAFETY: plain COM calls with values that outlive them.
    unsafe {
        let flags = WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY;
        let list = wmi.ExecQuery(&BSTR::from("WQL"), &query, flags, None)?;
        list.Next(PATIENCE, &mut found, &mut count).ok()?;
    }
    Ok(found[0].take())
}

fn value(object: &IWbemClassObject, name: PCWSTR) -> windows::core::Result<VARIANT> {
    let mut value = VARIANT::default();
    // SAFETY: `value` is a valid out pointer, and the name is a constant.
    unsafe { object.Get(name, 0, &mut value, None, None) }?;
    Ok(value)
}

/// An error of WMI here means that there is no such screen.
fn now(wmi: &IWbemServices) -> Result<Option<u8>, String> {
    let Ok(Some(screen)) = screen(wmi, "WmiMonitorBrightness") else { return Ok(None) };
    let pct = value(&screen, w!("CurrentBrightness")).map_err(|e| e.message())?;
    let pct = u32::try_from(&pct).map_err(|e| e.message())?;
    Ok(u8::try_from(pct).ok().filter(|pct| *pct <= 100))
}

fn send(wmi: &IWbemServices, pct: u8) -> windows::core::Result<()> {
    const CLASS: &str = "WmiMonitorBrightnessMethods";
    let method = BSTR::from("WmiSetBrightness");
    let Some(screen) = screen(wmi, CLASS)? else { return Ok(()) };
    let path = BSTR::try_from(&value(&screen, w!("__RELPATH"))?)?;
    let (mut class, mut shape) = (None, None);
    // SAFETY: plain COM calls with values that outlive them.
    unsafe {
        let whole = WBEM_FLAG_RETURN_WBEM_COMPLETE;
        wmi.GetObject(&BSTR::from(CLASS), whole, None, Some(&mut class), None)?;
        let class = class.ok_or_else(windows::core::Error::empty)?;
        class.GetMethod(&HSTRING::from(&*method.to_string()), 0, &mut shape, &mut None)?;
        let input = shape.ok_or_else(windows::core::Error::empty)?.SpawnInstance(0)?;
        // Seconds.
        input.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0)?;
        input.Put(w!("Brightness"), 0, &VARIANT::from(pct), 0)?;
        wmi.ExecMethod(&path, &method, whole, None, &input, None, None)
    }
}

#[cfg(test)]
mod tests {
    /// Only reads. Without a built-in screen there is nothing to see.
    #[test]
    fn a_reading_is_a_percentage() {
        let start = std::time::Instant::now();
        let pct = super::read();
        println!("{pct:?} in {:?}", start.elapsed());
        assert!(pct.is_none_or(|pct| pct <= 100));
    }
}
