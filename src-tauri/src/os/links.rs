//! The only place that opens an address, in the browser or in the Windows settings. Each one is
//! written here; the page can name one, never pass its own.

use crate::news::Version;
use serde::Deserialize;
use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::{HSTRING, PCWSTR, w},
};

/// This project on GitHub.
pub const REPOSITORY: &str = "prasanna4149/acer-aspire-7-control-center";

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Link {
    NightLight,
    /// Has "Colour profile", which has no address of its own in Windows 11.
    Display,
    /// Acer's own page for this model. Acer has no address that suits every country; this laptop is
    /// sold in India.
    AcerSupport,
    NewProblem,
    #[serde(skip)]
    Airplane,
    /// Made from three numbers, so nothing GitHub answered gets into the address.
    #[serde(skip)]
    Release(Version),
}

impl Link {
    fn address(self) -> String {
        match self {
            Self::NightLight => "ms-settings:nightlight".into(),
            Self::Display => "ms-settings:display".into(),
            Self::Airplane => "ms-settings:network-airplanemode".into(),
            Self::AcerSupport => {
                "https://www.acer.com/in-en/support/product-support/Aspire_A715-79G".into()
            }
            Self::NewProblem => {
                format!("https://github.com/{REPOSITORY}/issues/new?template=bug.yml")
            }
            Self::Release(version) => {
                format!("https://github.com/{REPOSITORY}/releases/tag/v{version}")
            }
        }
    }

    pub fn open(self) -> Result<(), String> {
        let address = HSTRING::from(self.address());
        // Windows hands it to another program through COM, which each thread has to start first.
        let opened = std::thread::spawn(move || {
            // SAFETY: the text outlives the call, and COM is ended only if it was started.
            unsafe {
                let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                let none = PCWSTR::null();
                let answer = ShellExecuteW(None, w!("open"), &address, none, none, SW_SHOWNORMAL);
                if com.is_ok() {
                    CoUninitialize();
                }
                answer.0 as usize
            }
        });
        match opened.join() {
            // What Windows calls success here.
            Ok(33..) => Ok(()),
            Ok(code) => Err(format!("Windows could not open the page (error {code})")),
            Err(_) => Err("Windows could not open the page".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_places_are_opened() {
        let version = Version::parse("10.20.30").unwrap();
        let ours = format!("https://github.com/{REPOSITORY}/");
        assert_eq!(Link::Release(version).address(), format!("{ours}releases/tag/v10.20.30"));
        assert_eq!(Link::NewProblem.address(), format!("{ours}issues/new?template=bug.yml"));
        assert!(Link::AcerSupport.address().starts_with("https://www.acer.com/"));
        for page in [Link::NightLight, Link::Display, Link::Airplane] {
            let address = page.address();
            let name = address.strip_prefix("ms-settings:").unwrap();
            assert!(name.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
        }
        assert!(include_str!("../../Cargo.toml").contains(&format!("github.com/{REPOSITORY}\"")));
    }

    #[test]
    fn the_page_can_only_name_one() {
        let link = |text: &str| serde_json::from_str::<Link>(text).ok();
        assert_eq!(link(r#""night_light""#), Some(Link::NightLight));
        for other in [
            r#""https://example.com""#,
            r#""ms-settings:display""#,
            r#""airplane""#,
            r#""release""#,
            r#"{"release":[9,9,9]}"#,
            r#"{"Release":[9,9,9]}"#,
        ] {
            assert_eq!(link(other), None, "{other}");
        }
    }
}
