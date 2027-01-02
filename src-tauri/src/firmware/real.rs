//! Calls the vendor DLL. Owned by the firmware child or the elevated GPU helper.

use super::{
    Block, Error, Firmware,
    commands::{CAMERA, CURVE, FUNCTION, LIGHT, Query, REPORT_KEYS, Read, SETTING, Write},
};
use libloading::Library;
use std::path::PathBuf;

const DLL: &str = "InsydeDCHU.dll";

/// The DLL writes 257 bytes into its 256-byte reply (measured on 1 Jan 2027), which damaged the
/// stack and crashed the app now and then. So it always gets far more room than it asks for.
const ROOM: usize = 4096;

/// What the fan curve command returns when it worked, seen in the log of the old app.
const CURVE_ANSWER: i32 = 20;

type GetInteger = unsafe extern "system" fn(i32, *mut i32) -> i32;
type GetBuffer = unsafe extern "system" fn(i32, *mut u8) -> i32;
type SetData = unsafe extern "system" fn(i32, *const u8, i32) -> i32;
type SetEx = unsafe extern "system" fn(i32, *const u8, i32, *mut u8) -> i32;

pub struct Real {
    get_integer: GetInteger,
    get_buffer: GetBuffer,
    set_data: SetData,
    set_ex: SetEx,
    // Keeps the DLL loaded for as long as the function pointers live.
    _library: Library,
}

// Covers the desktop and the separate elevated GPU helper, one DLL call at a time.
fn ownership() -> Result<crate::os::nvidia_power::SwitchGuard, Error> {
    crate::os::nvidia_power::SwitchGuard::firmware().map_err(|_| Error::Disconnected)
}

impl Real {
    pub fn load() -> Result<Self, Error> {
        let _owner = ownership()?;
        let path = dll_path()?;
        let fail = |e: libloading::Error| Error::Library(e.to_string());
        // SAFETY: full path to the known vendor DLL, and the signatures match docs/hardware/README.md.
        unsafe {
            let library = Library::new(path).map_err(fail)?;
            let get_integer =
                *library.get::<GetInteger>(b"GetDCHU_Data_Integer\0").map_err(fail)?;
            let get_buffer = *library.get::<GetBuffer>(b"GetDCHU_Data_Buffer\0").map_err(fail)?;
            let set_data = *library.get::<SetData>(b"SetDCHU_Data\0").map_err(fail)?;
            let set_ex = *library.get::<SetEx>(b"SetDCHU_DataEx\0").map_err(fail)?;
            Ok(Self { get_integer, get_buffer, set_data, set_ex, _library: library })
        }
    }
}

impl Firmware for Real {
    fn read(&self, command: Read) -> Result<Block, Error> {
        let _owner = ownership()?;
        let mut out = [0; ROOM];
        // SAFETY: the buffer is much larger than the reply.
        let code = unsafe { (self.get_buffer)(command as i32, out.as_mut_ptr()) };
        accept(command as i32, code, &out)
    }

    fn query(&self, function: Query) -> Result<Block, Error> {
        let _owner = ownership()?;
        let mut input: Block = [0; 256];
        input[0] = function as u8;
        let mut out = [0; ROOM];
        // SAFETY: the input is the 256 bytes whose length is passed; the output has room to spare.
        let code = unsafe { (self.set_ex)(FUNCTION, input.as_ptr(), 256, out.as_mut_ptr()) };
        accept(FUNCTION, code, &out)
    }

    fn write(&self, command: Write) -> Result<(), Error> {
        let _owner = ownership()?;
        let (number, data) = command.encode();
        let mut out = [0; ROOM];
        let code = if number == SETTING || number == LIGHT || number == CAMERA {
            // SAFETY: the DLL reads the 4 bytes whose length is passed.
            unsafe { (self.set_data)(number, data.as_ptr(), 4) }
        } else {
            let mut input: Block = [0; 256];
            input[..data.len()].copy_from_slice(&data);
            if number == CURVE {
                // SAFETY: the DLL reads the 256 bytes whose length is passed.
                let code = unsafe { (self.set_data)(number, input.as_ptr(), 256) };
                // This one answers with another number than its own.
                let worked = code == CURVE_ANSWER;
                return worked.then_some(()).ok_or(Error::Rejected { command: number, code });
            }
            // SAFETY: as in `query`.
            unsafe { (self.set_ex)(number, input.as_ptr(), 256, out.as_mut_ptr()) }
        };
        accept(number, code, &out).map(drop)
    }

    fn report_keys(&self) -> Result<(), Error> {
        let _owner = ownership()?;
        let mut out = [0; ROOM / 4];
        // SAFETY: the DLL writes one number; the buffer has room to spare.
        let code = unsafe { (self.get_integer)(REPORT_KEYS, out.as_mut_ptr()) };
        // This one answers with its data, 8448 here, and with a negative number when it failed.
        if code < 0 { Err(Error::Rejected { command: REPORT_KEYS, code }) } else { Ok(()) }
    }
}

/// The DLL returns the command number when it worked.
fn accept(command: i32, code: i32, reply: &[u8; ROOM]) -> Result<Block, Error> {
    if code != command {
        return Err(Error::Rejected { command, code });
    }
    let mut block = [0; 256];
    block.copy_from_slice(&reply[..256]);
    Ok(block)
}

/// `build.rs` or the installer puts the DLL next to the program.
fn dll_path() -> Result<PathBuf, Error> {
    let path =
        std::env::current_exe().map_err(|e| Error::Library(e.to_string()))?.with_file_name(DLL);
    if path.is_file() {
        Ok(path)
    } else {
        Err(Error::Library(format!("{DLL} is not next to the app, install it again")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs `InsydeDCHU.dll` next to the test program.
    #[test]
    #[ignore = "needs the laptop"]
    fn real_laptop_reports_keys() {
        assert_eq!(Real::load().unwrap().report_keys(), Ok(()));
    }

    /// Puts the owner's light back, also after a failure.
    struct Back(Real);
    impl Drop for Back {
        fn drop(&mut self) {
            let light = crate::config::Store::open(false).get().light;
            println!("restoring the saved light");
            for write in crate::ipc::restore_writes(&light) {
                println!("{write:?}: {:?}", self.0.write(write));
            }
        }
    }

    fn processor_time() -> std::time::Duration {
        use windows::Win32::{Foundation::FILETIME, System::Threading};
        let mut times = [FILETIME::default(); 4];
        let [a, b, kernel, user] = &mut times;
        // SAFETY: four places for four times of this process.
        unsafe {
            Threading::GetProcessTimes(Threading::GetCurrentProcess(), a, b, kernel, user).unwrap();
        }
        let of = |t: &FILETIME| (u64::from(t.dwHighDateTime) << 32) + u64::from(t.dwLowDateTime);
        std::time::Duration::from_nanos((of(kernel) + of(user)) * 100)
    }

    /// 0 is said to mean that the light is off.
    fn saved_light(real: &Real) -> (i32, u8) {
        type ReadSettings = unsafe extern "system" fn(i32, i32, i32, *mut u8) -> i32;
        let mut out = [0xee; ROOM];
        // SAFETY: the signature is in docs/hardware/README.md, and the buffer has room to spare.
        let code = unsafe {
            let read = real._library.get::<ReadSettings>(b"ReadAppSettings\0").unwrap();
            read(2, 0x50, 1, out.as_mut_ptr())
        };
        (code, out[0])
    }

    #[test]
    #[ignore = "needs the laptop"]
    fn real_saved_light() {
        println!("{:?}", saved_light(&Real::load().unwrap()));
    }

    /// Shows each built-in effect for some seconds. Somebody has to watch the keyboard.
    #[test]
    #[ignore = "changes the keyboard light and needs somebody to watch it"]
    fn real_light_effects() {
        use super::super::commands::BuiltIn::{Cycle, Dance, Flash, Random, Tempo, Wave};
        use std::{thread::sleep, time::Duration};
        let back = Back(Real::load().unwrap());
        for effect in [Wave, Cycle, Dance, Tempo, Flash, Random] {
            back.0.write(Write::Backlight(false)).unwrap();
            sleep(Duration::from_secs(1));
            back.0.write(Write::Backlight(true)).unwrap();
            println!("{effect:?}: {:?}", back.0.write(Write::BuiltIn(effect)));
            sleep(Duration::from_secs(8));
        }
    }

    /// How long colours take, and if the sensors still answer meanwhile.
    #[test]
    #[ignore = "changes the keyboard light"]
    fn real_light_speed() {
        use super::super::commands::{Brightness, Zone};
        use std::{
            thread::sleep,
            time::{Duration, Instant},
        };
        let back = Back(Real::load().unwrap());
        let real = &back.0;
        println!("light on: {:?}", saved_light(real));
        let processor = processor_time;
        let (start, before) = (Instant::now(), processor());
        let (mut slowest, mut total, mut count) = (Duration::ZERO, Duration::ZERO, 0u32);
        let mut sensors = Vec::new();
        while start.elapsed() < Duration::from_secs(10) {
            let round = Instant::now();
            let turn = (start.elapsed().as_millis() / 15 % 256) as u8;
            for (zone, shift) in [(Zone::Left, 0u8), (Zone::Middle, 85), (Zone::Right, 170)] {
                let at = turn.wrapping_add(shift);
                let one = Instant::now();
                real.write(Write::Colour(zone, [at, 255 - at, 120])).unwrap();
                let took = one.elapsed();
                (slowest, total, count) = (slowest.max(took), total + took, count + 1);
            }
            if count.is_multiple_of(90) {
                let one = Instant::now();
                real.read(Read::Sensors).unwrap();
                sensors.push(one.elapsed());
            }
            sleep(Duration::from_millis(66).saturating_sub(round.elapsed()));
        }
        println!("{count} colours, {:?} each, slowest {slowest:?}", total / count);
        println!("processor time {:?} in {:?}", processor() - before, start.elapsed());
        println!("sensor reads {sensors:?}");
        for level in [Brightness::Off, Brightness::Two] {
            real.write(Write::Brightness(level)).unwrap();
            real.write(Write::Backlight(level != Brightness::Off)).unwrap();
            sleep(Duration::from_secs(1));
            println!("{level:?}: {:?}", saved_light(real));
        }
    }
}
