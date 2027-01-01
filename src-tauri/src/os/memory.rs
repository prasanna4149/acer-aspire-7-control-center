use super::{u16_at, u32_at};
use serde::Serialize;
use windows::Win32::System::SystemInformation::{
    GetSystemFirmwareTable, GlobalMemoryStatusEx, MEMORYSTATUSEX, RSMB,
};

const ARRAY: u8 = 16;
const STICK: u8 = 17;
const END: u8 = 127;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Usage {
    used_mb: u64,
    total_mb: u64,
}

pub fn usage() -> Option<Usage> {
    let mut status =
        MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: the structure has its length set, as the call requires.
    unsafe { GlobalMemoryStatusEx(&mut status).ok()? };
    let total_mb = status.ullTotalPhys >> 20;
    Some(Usage { used_mb: total_mb - (status.ullAvailPhys >> 20), total_mb })
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Memory {
    slots: u16,
    max_gb: u32,
    sticks: Vec<Stick>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Stick {
    size_gb: u32,
    kind: &'static str,
    speed_mts: u16,
    maker: String,
    part: String,
}

pub fn info() -> Memory {
    // SAFETY: the first call reports the size, the second fills a buffer of that size.
    let table = unsafe {
        let size = GetSystemFirmwareTable(RSMB, 0, None);
        let mut table = vec![0; size as usize];
        GetSystemFirmwareTable(RSMB, 0, Some(&mut table));
        table
    };
    // The first 8 bytes are a header from Windows.
    parse(table.get(8..).unwrap_or_default())
}

/// Reads the SMBIOS table: records of `type, length, ...` followed by their texts.
fn parse(mut table: &[u8]) -> Memory {
    let mut memory = Memory::default();
    while let [kind, length, ..] = *table {
        let length = usize::from(length);
        if kind == END || length < 4 || table.len() < length {
            break;
        }
        let (record, rest) = table.split_at(length);
        // The texts end with an empty one, so with two zeros.
        let Some(end) = rest.windows(2).position(|w| w == [0, 0]) else { break };
        match kind {
            ARRAY => {
                memory.slots += u16_at(record, 0x0d).unwrap_or(0);
                memory.max_gb += u32_at(record, 0x07).unwrap_or(0) >> 20;
            }
            STICK => memory.sticks.extend(stick(record, &rest[..end])),
            _ => {}
        }
        table = &rest[end + 2..];
    }
    memory
}

fn stick(record: &[u8], texts: &[u8]) -> Option<Stick> {
    let size_mb = match u16_at(record, 0x0c)? {
        0 | 0xffff => return None,
        0x7fff => u32_at(record, 0x1c)?,
        // The top bit means the size is in KB.
        size if size & 0x8000 != 0 => u32::from(size & 0x7fff) / 1024,
        size => u32::from(size),
    };
    let text = |at: usize| {
        let index = usize::from(*record.get(at)?).checked_sub(1)?;
        Some(String::from_utf8_lossy(texts.split(|&b| b == 0).nth(index)?).trim().to_owned())
    };
    let speed = u16_at(record, 0x20).filter(|&s| s != 0).or_else(|| u16_at(record, 0x15));
    Some(Stick {
        size_gb: size_mb / 1024,
        kind: match record.get(0x12)? {
            0x18 => "DDR3",
            0x1a => "DDR4",
            0x22 => "DDR5",
            _ => "",
        },
        speed_mts: speed.unwrap_or(0),
        maker: text(0x17).unwrap_or_default(),
        part: text(0x1a).unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_slots_and_sticks() {
        let mut array = [0; 0x0f];
        array[0] = ARRAY;
        array[1] = 0x0f;
        array[0x07..0x0b].copy_from_slice(&(64u32 << 20).to_le_bytes());
        array[0x0d] = 2;
        let mut stick = [0; 0x22];
        stick[0] = STICK;
        stick[1] = 0x22;
        stick[0x0c..0x0e].copy_from_slice(&8192u16.to_le_bytes());
        stick[0x12] = 0x1a;
        stick[0x17] = 1;
        stick[0x1a] = 2;
        stick[0x20..0x22].copy_from_slice(&3200u16.to_le_bytes());
        let table =
            [&array[..], &[0, 0], &stick, b"Maker\0Part  \0\0", &[END, 4, 0, 0, 0, 0]].concat();
        let expected = Stick {
            size_gb: 8,
            kind: "DDR4",
            speed_mts: 3200,
            maker: "Maker".into(),
            part: "Part".into(),
        };
        assert_eq!(parse(&table), Memory { slots: 2, max_gb: 64, sticks: vec![expected] });
    }

    #[test]
    fn a_broken_table_does_not_crash() {
        assert_eq!(parse(&[17, 200, 1]), Memory::default());
        assert_eq!(parse(&[]), Memory::default());
    }
}
