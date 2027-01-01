//! Calls the vendor DLL. Only used from the firmware thread in `queue.rs`.

use super::{
    Block, Error, Firmware,
    commands::{Query, Read},
};
use libloading::Library;
use std::path::PathBuf;

const DLL: &str = "InsydeDCHU.dll";
const EC_FUNCTIONS: i32 = 4;

type GetBuffer = unsafe extern "system" fn(i32, *mut u8) -> i32;
type SetEx = unsafe extern "system" fn(i32, *const u8, i32, *mut u8) -> i32;

pub struct Real {
    get_buffer: GetBuffer,
    set_ex: SetEx,
    // Keeps the DLL loaded for as long as the function pointers live.
    _library: Library,
}

impl Real {
    pub fn load() -> Result<Self, Error> {
        let path = dll_path()?;
        let fail = |e: libloading::Error| Error::Library(e.to_string());
        // SAFETY: full path to the known vendor DLL, and the signatures match docs/hardware/README.md.
        unsafe {
            let library = Library::new(path).map_err(fail)?;
            let get_buffer = *library.get::<GetBuffer>(b"GetDCHU_Data_Buffer\0").map_err(fail)?;
            let set_ex = *library.get::<SetEx>(b"SetDCHU_DataEx\0").map_err(fail)?;
            Ok(Self { get_buffer, set_ex, _library: library })
        }
    }
}

impl Firmware for Real {
    fn read(&self, command: Read) -> Result<Block, Error> {
        let mut out = [0; 256];
        // SAFETY: the DLL writes at most 256 bytes into the buffer.
        let code = unsafe { (self.get_buffer)(command as i32, out.as_mut_ptr()) };
        accept(command as i32, code, out)
    }

    fn query(&self, function: Query) -> Result<Block, Error> {
        let mut input: Block = [0; 256];
        input[0] = function as u8;
        let mut out = [0; 256];
        // SAFETY: both buffers are 256 bytes, the size the DLL expects.
        let code = unsafe { (self.set_ex)(EC_FUNCTIONS, input.as_ptr(), 256, out.as_mut_ptr()) };
        accept(EC_FUNCTIONS, code, out)
    }
}

/// The DLL returns the command number when it worked.
fn accept(command: i32, code: i32, block: Block) -> Result<Block, Error> {
    if code == command { Ok(block) } else { Err(Error::Rejected { command, code }) }
}

/// The build copies the DLL next to the program.
fn dll_path() -> Result<PathBuf, Error> {
    let path =
        std::env::current_exe().map_err(|e| Error::Library(e.to_string()))?.with_file_name(DLL);
    if path.is_file() { Ok(path) } else { Err(Error::Library(format!("{DLL} not found"))) }
}
