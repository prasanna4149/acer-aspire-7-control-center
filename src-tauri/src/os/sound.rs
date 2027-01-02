//! How loud the sound is that the laptop plays. Windows measures it; no sound is recorded.

use std::time::{Duration, Instant};
use windows::Win32::{
    Media::Audio::{
        Endpoints::IAudioMeterInformation, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole,
        eRender,
    },
    System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx},
};

/// The output may change, for example to headphones.
const LOOK_AGAIN: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct Meter {
    open: Option<(IAudioMeterInformation, usize)>,
    looked: Option<Instant>,
}

impl Meter {
    /// Left and right, 0 to 1. Silence when there is no output.
    pub fn peaks(&mut self) -> [f32; 2] {
        if self.looked.is_none_or(|at| at.elapsed() >= LOOK_AGAIN) {
            self.looked = Some(Instant::now());
            self.open = open().ok();
        }
        let Some((meter, channels)) = &self.open else { return [0.0; 2] };
        let mut peaks = vec![0.0; *channels];
        // SAFETY: a place for each channel.
        if unsafe { meter.GetChannelsPeakValues(&mut peaks) }.is_err() {
            self.open = None;
            return [0.0; 2];
        }
        match peaks[..] {
            [] => [0.0; 2],
            [one] => [one; 2],
            [left, right, ..] => [left, right],
        }
    }
}

fn open() -> windows::core::Result<(IAudioMeterInformation, usize)> {
    // SAFETY: plain COM calls. Starting COM twice on one thread does no harm.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let output = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let meter: IAudioMeterInformation = output.Activate(CLSCTX_ALL, None)?;
        let channels = meter.GetMeteringChannelCount()? as usize;
        Ok((meter, channels))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "reads from Windows"]
    fn real_peaks() {
        let (mut meter, start) = (Meter::default(), Instant::now());
        let first = meter.peaks();
        let opened = start.elapsed();
        for _ in 0..100 {
            meter.peaks();
        }
        println!("{first:?}, open {opened:?}, 100 more {:?}", start.elapsed() - opened);
        assert!(meter.open.is_some());
    }
}
