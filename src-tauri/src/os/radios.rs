//! Airplane mode: the Wi-Fi and Bluetooth radios, through Windows' own interface.

use serde::{Deserialize, Serialize};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    WiFi,
    Bluetooth,
}

fn radios() -> windows::core::Result<Vec<(Kind, Radio)>> {
    Ok(Radio::GetRadiosAsync()?
        .join()?
        .into_iter()
        .filter_map(|radio| {
            let kind = match radio.Kind().ok()? {
                RadioKind::WiFi => Kind::WiFi,
                RadioKind::Bluetooth => Kind::Bluetooth,
                _ => return None,
            };
            Some((kind, radio))
        })
        .collect())
}

/// True when every radio is off. `None` while one is not ready, as shortly after a start.
pub fn airplane() -> Option<bool> {
    let states: Vec<_> = radios()
        .ok()?
        .into_iter()
        .map(|(kind, radio)| (kind, radio.State().unwrap_or(RadioState::Unknown)))
        .collect();
    all_off(&states)
}

fn all_off(states: &[(Kind, RadioState)]) -> Option<bool> {
    let wifi = states.iter().any(|(kind, _)| *kind == Kind::WiFi);
    let known = states.iter().all(|(_, state)| *state != RadioState::Unknown);
    (wifi && known).then(|| states.iter().all(|(_, state)| *state != RadioState::On))
}

/// Turns the radios off and answers with the ones that were on, or turns `restore` on again.
pub fn set_airplane(on: bool, restore: &[Kind]) -> Result<Vec<Kind>, String> {
    let text = |e: windows::core::Error| e.message();
    let access = Radio::RequestAccessAsync().map_err(text)?.join().map_err(text)?;
    if access != RadioAccessStatus::Allowed {
        return Err("Windows does not let the app switch the radios".into());
    }
    let mut changed = Vec::new();
    for (kind, radio) in radios().map_err(text)? {
        let was_on = radio.State().map_err(text)? == RadioState::On;
        // With nothing remembered, both come back.
        let wanted = !on && (restore.is_empty() || restore.contains(&kind));
        if (on && was_on) || (wanted && !was_on) {
            let state = if on { RadioState::Off } else { RadioState::On };
            let answer = radio.SetStateAsync(state).map_err(text)?.join().map_err(text)?;
            if answer != RadioAccessStatus::Allowed {
                return Err("Windows did not switch a radio".into());
            }
            changed.push(kind);
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airplane_is_only_shown_when_all_radios_are_known_to_be_off() {
        use Kind::{Bluetooth, WiFi};
        let (on, off, unknown) = (RadioState::On, RadioState::Off, RadioState::Unknown);
        assert_eq!(all_off(&[(WiFi, off), (Bluetooth, off)]), Some(true));
        assert_eq!(all_off(&[(WiFi, on), (Bluetooth, off)]), Some(false));
        assert_eq!(all_off(&[(WiFi, unknown), (Bluetooth, off)]), None);
        assert_eq!(all_off(&[(Bluetooth, off)]), None);
        assert_eq!(all_off(&[]), None);
    }
}
