//! Profile execution and a local record of the latest attempt.

use super::*;
use crate::{
    mouse::Settings,
    os::{brightness, gpu_task},
};
use std::{path::PathBuf, sync::atomic::AtomicU64};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Part {
    Gpu,
    Brightness,
    Refresh,
    Boost,
    Charging,
    Lighting,
    Power,
    Fans,
    Mouse,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Status {
    Applied,
    Verified,
    Skipped,
    Failed,
    Unknown,
    Restored,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Row {
    part: Part,
    status: Status,
    detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    id: u64,
    name: String,
    manual: bool,
    rows: Vec<Row>,
    running: bool,
    interrupted: bool,
    retry: bool,
    before_brightness: Option<u8>,
    before_hz: Option<u32>,
    before_charge: Option<ChargeChoice>,
}

impl Report {
    pub(super) fn interrupted(&self) -> bool {
        self.interrupted
    }
    pub(super) fn hold_write(&self, write: Write) -> bool {
        match write {
            Write::Power(_) => {
                self.state(Part::Power) != Status::Skipped
                    || self.state(Part::Boost) != Status::Skipped
            }
            Write::Fan(_) => self.state(Part::Fans) != Status::Skipped,
            _ => self.state(Part::Lighting) != Status::Skipped,
        }
    }
    pub(super) fn hold_charge(&self) -> bool {
        self.state(Part::Charging) != Status::Skipped
    }

    fn new(name: &str, manual: bool, parts: Vec<Part>) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            name: name.into(),
            manual,
            running: true,
            interrupted: false,
            retry: false,
            before_brightness: None,
            before_hz: None,
            before_charge: None,
            rows: parts
                .into_iter()
                .map(|part| Row { part, status: Status::Skipped, detail: "Not started".into() })
                .collect(),
        }
    }

    fn set(&mut self, part: Part, status: Status, detail: &str) {
        if let Some(row) = self.rows.iter_mut().find(|r| r.part == part) {
            row.status = status;
            row.detail = detail.into();
        }
    }

    fn state(&self, part: Part) -> Status {
        self.rows.iter().find(|r| r.part == part).map_or(Status::Skipped, |r| r.status)
    }

    fn outcome(&self) -> Result<(), String> {
        let errors = self
            .rows
            .iter()
            .filter(|r| matches!(r.status, Status::Failed | Status::Unknown))
            .map(|r| format!("{:?}: {}", r.part, r.detail))
            .collect::<Vec<_>>();
        if errors.is_empty() { Ok(()) } else { Err(errors.join(". ")) }
    }
}

// Never deserialize a retry command from disk. Any change to the profile,
// configuration, observed screen or modes invalidates the in-memory offer.
struct Retry {
    id: u64,
    target: Profile,
    config: Config,
    modes: (Option<PowerMode>, Option<FanMode>),
    screen: Option<u8>,
    rate: Option<u32>,
    mouse: Option<Settings>,
    charge: Option<ChargeChoice>,
}

pub struct Application {
    file: Option<PathBuf>,
    sample: bool,
    lock: Mutex<()>,
    last: Mutex<Option<Report>>,
    retry: Mutex<Option<Retry>>,
    #[cfg(test)]
    fail_at: Mutex<Option<Part>>,
}

impl Application {
    pub(super) fn open(config: &config::Store, sample: bool) -> Self {
        let file = config.profile_journal();
        let mut last = file
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice::<Report>(&b).ok());
        if let Some(r) = &mut last {
            r.interrupted |= r.running;
            r.running = false;
            r.retry = false;
            for row in &mut r.rows {
                if row.status == Status::Unknown && r.interrupted {
                    row.detail =
                        "Interrupted. Check the device before making another change.".into();
                }
            }
        }
        Self {
            file,
            sample,
            lock: Mutex::new(()),
            last: Mutex::new(last),
            retry: Mutex::new(None),
            #[cfg(test)]
            fail_at: Mutex::new(None),
        }
    }

    pub(super) fn dismiss(&self, id: u64) -> Result<(), String> {
        let _lock = self.lock.try_lock().map_err(|_| "A profile is being applied")?;
        let mut last = self.last.lock().unwrap();
        if last.as_ref().is_none_or(|r| r.id != id) {
            return Err("The last attempt changed".into());
        }
        if let Some(path) = &self.file {
            match std::fs::remove_file(path) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(format!("Cannot remove the profile record: {e}")),
            }
        }
        self.retry.lock().unwrap().take();
        *last = None;
        Ok(())
    }

    pub fn latest(&self) -> Option<Report> {
        self.last.lock().unwrap().clone()
    }

    fn save(&self, report: &Report) -> Result<(), String> {
        let saved = if let Some(path) = &self.file {
            let bytes = serde_json::to_vec(report).map_err(|e| e.to_string())?;
            path.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| config::replace(path, &bytes))
                .map_err(|e| format!("Cannot save profile progress: {e}"))
        } else if self.sample {
            Ok(())
        } else {
            Err("No folder for profile recovery".into())
        };
        let mut published = report.clone();
        if saved.is_err() {
            published.interrupted = true;
            published.running = false;
            published.retry = false;
        }
        *self.last.lock().unwrap() = Some(published);
        saved
    }
}

fn requested(p: &Profile, mouse: bool, follow: bool) -> Vec<Part> {
    use Part::*;
    [
        (Gpu, p.power_mode.is_some()),
        (Brightness, p.screen_pct.is_some()),
        (Refresh, p.refresh_hz.is_some()),
        (Boost, p.boost.is_some()),
        (Charging, p.charge.is_some()),
        (Lighting, p.light != Default::default()),
        (Power, p.power_mode.is_some()),
        (Fans, p.fan_mode.is_some() || (p.power_mode.is_some() && follow)),
        (Mouse, mouse || p.mouse.is_some()),
    ]
    .into_iter()
    .filter_map(|(part, yes)| yes.then_some(part))
    .collect()
}

impl Control {
    pub fn profile_rate(&self) -> Option<u32> {
        if self.sample { Some(self.sample_switches().refresh_hz) } else { display::refresh_hz() }
    }

    pub(super) fn set_rate(&self, hz: u32) -> Result<(), String> {
        if self.sample {
            self.sample_switch(|s| s.refresh_hz = hz)
        } else {
            display::set_refresh_hz(hz)
        }
    }

    fn set_screen(&self, pct: u8) -> Result<(), String> {
        if self.sample {
            self.sample_switch(|s| s.screen_pct = pct)?;
        } else {
            brightness::set(pct)?;
        }
        if self.screen_pct() == Some(pct) {
            Ok(())
        } else {
            Err("Brightness could not be verified".into())
        }
    }

    fn observed_charge(&self) -> Option<ChargeChoice> {
        let limit = self.query_charge_limit().ok()?;
        Some(ChargeChoice {
            on: limit.on,
            start: if limit.on { limit.start_pct } else { 95 },
            stop: if limit.on { limit.stop_pct } else { 100 },
        })
    }

    fn preflight(
        &self,
        part: Part,
        p: &Profile,
        mouse: Option<&Settings>,
        r: &mut Report,
        may_ask: bool,
    ) -> Result<(), String> {
        if !self.known {
            return Err(Error::OtherLaptop.to_string());
        }
        if matches!(part, Part::Charging | Part::Lighting | Part::Power | Part::Fans | Part::Gpu)
            && self.firmware.health().problem.is_some()
        {
            return Err(Error::Disconnected.to_string());
        }
        match part {
            Part::Gpu if !self.sample => {
                let off = p.power_mode == Some(PowerMode::PowerSaving);
                if off != nvidia_power::is_off() && !may_ask && !gpu_task::is_ready() {
                    return Err("Switching the GPU needs administrator permission".into());
                }
            }
            Part::Brightness => {
                if p.screen_pct.unwrap() > 100 {
                    return Err("Brightness exceeds 100%".into());
                }
                r.before_brightness =
                    Some(self.screen_pct().ok_or("Cannot read the laptop screen brightness")?);
            }
            Part::Refresh => {
                let hz = p.refresh_hz.unwrap();
                let supported = if self.sample {
                    matches!(hz, 60 | 120 | 144 | 165)
                } else {
                    display::read().is_some_and(|d| d.rates.contains(&hz))
                };
                if !supported {
                    return Err(format!("The laptop display does not offer {hz} Hz"));
                }
                r.before_hz = Some(self.profile_rate().ok_or("Display is unavailable")?);
            }
            Part::Boost if !self.sample => boost::preflight()?,
            Part::Charging => {
                let wanted = p.charge.unwrap();
                let actual = self.query_charge_limit()?;
                if !wanted.is_possible()
                    || (wanted.on
                        && (!actual.starts.contains(&wanted.start)
                            || !actual.stops.contains(&wanted.stop)))
                {
                    return Err("Unsupported charging thresholds".into());
                }
                r.before_charge = self.observed_charge();
                if r.before_charge.is_none() {
                    return Err("Cannot read the charging limit".into());
                }
            }
            Part::Fans => {
                if let Some(c) = p.curve {
                    SafeCurve::new(c)?;
                }
                if p.fan_mode.or(self.sent().1) == Some(FanMode::Custom) {
                    SafeCurve::new(
                        p.curve.or(self.config.get().curve).ok_or("Missing custom curve")?,
                    )?;
                    let table = self.firmware.read(Read::FanCurve).map_err(|e| e.to_string())?;
                    if !curve::is_known(&table) {
                        return Err("Unrecognized fan table".into());
                    }
                }
            }
            Part::Mouse => {
                mouse.ok_or("Mouse preset is unavailable")?.check()?;
                self.mouse
                    .get()
                    .and_then(|port| port.read())
                    .ok_or("Connect the mouse and try again")?;
            }
            Part::Lighting if p.light.breathing == Some(true) => {
                let caps = self.firmware.query(Query::Capabilities).map_err(|e| e.to_string())?;
                if !decode::capabilities(&caps).breathing {
                    return Err("Breathing is unavailable".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn profile_charge(
        &self,
        wanted: ChargeChoice,
        before: Option<ChargeChoice>,
        manual: bool,
    ) -> Result<(Status, &'static str), String> {
        let _turn = self.turn();
        if self.observed_charge() != before {
            return Err("Charging limit changed during application".into());
        }
        if let Some(once) = self.config.get().charge_once {
            if manual || !wanted.on {
                return Ok((Status::Skipped, "One-time full charge still has a limit to restore"));
            }
            self.config.update_saved(|c| {
                c.charge = Some(wanted);
                c.charge_once = Some(ChargeOnce { start: wanted.start, stop: wanted.stop, ..once });
            })?;
            return Ok((Status::Applied, "Limit saved for after the one-time full charge"));
        }
        if before != Some(wanted) {
            self.send_limit_locked(wanted.on.then_some((wanted.start, wanted.stop)))?;
        }
        self.config.update(|c| c.charge = Some(wanted))?;
        Ok((Status::Verified, "Charging limit read back"))
    }

    fn profile_fans(&self, p: &Profile, manual: bool) -> Result<(Status, &'static str), String> {
        let curve = p.curve.or(self.config.get().curve);
        let chosen = p.fan_mode.or(self.sent().1);
        let protected = self.full() == Some(Full::Hot) || (!manual && self.full().is_some());
        match p.fan_mode {
            Some(mode) if !protected => self.send_fans(mode, curve)?,
            _ => self.follow_fans(chosen, curve)?,
        }
        if let Some(mode) = chosen {
            self.config.update(|c| {
                c.curve = curve;
                c.fan_mode = Some(mode);
            })?;
        }
        Ok((
            Status::Applied,
            if protected {
                "Full speed remains active. Choice saved for later."
            } else if chosen == Some(FanMode::Custom) {
                "Curve verified. Fan mode sent."
            } else {
                "Fan mode sent"
            },
        ))
    }

    // Revert only when the setting can be read and still equals this attempt's value.
    fn restore_visible(
        &self,
        p: &Profile,
        report: &mut Report,
        before: &Config,
    ) -> Result<(), String> {
        for part in [Part::Charging, Part::Refresh, Part::Brightness] {
            if report.state(part) != Status::Verified {
                continue;
            }
            let _turn = self.turn();
            let same = match part {
                Part::Brightness => self.screen_pct() == p.screen_pct,
                Part::Refresh => self.profile_rate() == p.refresh_hz,
                Part::Charging => {
                    let config = self.config.get();
                    config.charge_once.is_none()
                        && config.charge == p.charge
                        && self.observed_charge() == p.charge
                }
                _ => unreachable!(),
            };
            if !same {
                report.set(
                    part,
                    Status::Unknown,
                    "Current value changed or unavailable. Left untouched.",
                );
                continue;
            }
            let unchanged = match part {
                Part::Brightness => p.screen_pct == report.before_brightness,
                Part::Refresh => p.refresh_hz == report.before_hz,
                Part::Charging => p.charge == report.before_charge && before.charge == p.charge,
                _ => false,
            };
            if unchanged {
                continue;
            }
            report.set(part, Status::Unknown, "Restoration in progress");
            self.application.save(report)?;
            let restored = match part {
                Part::Brightness => self.set_screen(report.before_brightness.unwrap()),
                Part::Refresh => self.set_rate(report.before_hz.unwrap()),
                Part::Charging => {
                    let old = report.before_charge.unwrap();
                    let restore = if p.charge == Some(old) {
                        Ok(())
                    } else {
                        self.send_limit_locked(old.on.then_some((old.start, old.stop))).map(drop)
                    };
                    restore.and_then(|_| self.config.update(|c| c.charge = before.charge))
                }
                _ => unreachable!(),
            };
            match restored {
                Ok(()) => report.set(part, Status::Restored, "Previous value restored"),
                Err(e) => report.set(part, Status::Unknown, &format!("Restore failed: {e}")),
            }
        }
        Ok(())
    }

    pub fn apply(&self, profile: &Profile, may_ask: bool, by_hand: bool) -> Result<(), String> {
        self.apply_with(profile, self.mouse_of(profile).as_ref(), may_ask, by_hand)
    }

    pub fn apply_with(
        &self,
        p: &Profile,
        mouse: Option<&Settings>,
        may_ask: bool,
        by_hand: bool,
    ) -> Result<(), String> {
        self.apply_intent(p, mouse, may_ask, if by_hand { Intent::Manual } else { Intent::Rule })
    }

    pub fn apply_intent(
        &self,
        p: &Profile,
        mouse: Option<&Settings>,
        may_ask: bool,
        intent: Intent,
    ) -> Result<(), String> {
        self.run_profile(p, mouse, may_ask, intent)?.outcome()
    }

    pub(super) fn run_profile(
        &self,
        p: &Profile,
        mouse: Option<&Settings>,
        may_ask: bool,
        intent: Intent,
    ) -> Result<Report, String> {
        let _lock =
            self.application.lock.try_lock().map_err(|_| "Another profile is being applied")?;
        self.execute_profile(p, mouse, may_ask, intent)
    }

    fn execute_profile(
        &self,
        p: &Profile,
        mouse: Option<&Settings>,
        may_ask: bool,
        intent: Intent,
    ) -> Result<Report, String> {
        let manual = matches!(intent, Intent::Manual);
        if manual {
            self.gpu_gate.clear();
        }
        self.application.retry.lock().unwrap().take();
        let before = self.config.get();
        let mut parts =
            requested(p, mouse.is_some(), self.sent().1.is_some() || self.full().is_some());
        let mut report = Report::new(&p.name, manual, parts.clone());
        if !manual && mouse.is_none() && p.mouse.is_some() {
            report.set(
                Part::Mouse,
                Status::Skipped,
                "No mouse snapshot. Mouse settings left untouched.",
            );
            parts.retain(|part| *part != Part::Mouse);
        }
        for &part in &parts {
            if let Err(e) = self.preflight(part, p, mouse, &mut report, may_ask) {
                report.set(part, Status::Failed, &e);
            }
        }
        let preflight_ok = report.outcome().is_ok();
        let mut gpu_lock = None;
        let mut mode_lock = None;
        let mut stop = !preflight_ok;
        let mut mode_sent = false;
        let needs_fans = parts.contains(&Part::Fans);
        for part in parts {
            if stop && !(part == Part::Fans && mode_sent) {
                break;
            }
            report.set(part, Status::Unknown, "In progress");
            // A mode change can reset the fan controller. A failed journal
            // update must never prevent reasserting cooling or thermal rescue.
            if let Err(error) = self.application.save(&report) {
                if part == Part::Fans && mode_sent {
                    self.follow_fans(self.sent().1, self.config.get().curve)
                        .map_err(|e| format!("{error}. Restoring cooling failed: {e}"))?;
                }
                return Err(error);
            }
            let generation = self.firmware.health().generation;
            if part == Part::Power || (part == Part::Fans && mode_lock.is_none()) {
                mode_lock = Some(self.turn());
            }
            let mut uncertain = false;
            let mut step = || -> Result<(Status, &'static str), String> {
                #[cfg(test)]
                if *self.application.fail_at.lock().unwrap() == Some(part) {
                    return Err("Injected rejection".into());
                }
                match part {
                    Part::Gpu => {
                        let on = p.power_mode != Some(PowerMode::PowerSaving);
                        let change = !self.sample && nvidia_power::is_off() == on;
                        gpu_lock = Some(self.switch_gpu(on, may_ask, intent)?);
                        if !change {
                            return Ok((Status::Skipped, "No GPU switch needed"));
                        }
                        Ok((Status::Applied, "Windows completed the switch"))
                    }
                    Part::Brightness => {
                        if self.screen_pct() != report.before_brightness {
                            return Err("Brightness changed during application".into());
                        }
                        uncertain = true;
                        self.set_screen(p.screen_pct.unwrap())?;
                        Ok((Status::Verified, "Brightness read back"))
                    }
                    Part::Refresh => {
                        if self.profile_rate() != report.before_hz {
                            return Err("Display changed during application".into());
                        }
                        uncertain = true;
                        self.set_rate(p.refresh_hz.unwrap())?;
                        Ok((Status::Verified, "Refresh rate read back"))
                    }
                    Part::Boost => {
                        uncertain = true;
                        self.set_boost(p.boost.unwrap())?;
                        Ok((Status::Applied, "Boost preference saved"))
                    }
                    Part::Charging => {
                        self.profile_charge(p.charge.unwrap(), report.before_charge, manual)
                    }
                    Part::Lighting => {
                        // Lighting can take multiple writes, without readback.
                        uncertain = true;
                        self.apply_light(p)?;
                        Ok((Status::Applied, "Lighting sent"))
                    }
                    Part::Power => {
                        let warning = self.send_mode(p.power_mode.unwrap())?;
                        mode_sent = true;
                        // Rescue or a manual fan choice may have started while
                        // the GPU confirmation dialog was open.
                        if !needs_fans && (self.full().is_some() || self.sent().1.is_some()) {
                            self.follow_fans(self.sent().1, self.config.get().curve)?;
                        }
                        warning.map_or(Ok((Status::Applied, "Power mode sent")), Err)
                    }
                    Part::Fans => self.profile_fans(p, manual),
                    Part::Mouse => {
                        let port = self.mouse.get().ok_or("Mouse unavailable")?;
                        let settings = mouse.ok_or("Missing mouse settings")?;
                        uncertain = true;
                        port.put(settings)?;
                        if port.read().as_ref() != Some(settings) {
                            return Err("Mouse settings could not be verified".into());
                        }
                        Ok((Status::Verified, "Mouse settings read back"))
                    }
                }
            };
            match step() {
                Ok((status, detail)) => report.set(part, status, detail),
                Err(e) => {
                    let uncertain = uncertain
                        || self.firmware.health().generation != generation
                        || (part == Part::Power && mode_sent)
                        || e.contains("may still finish")
                        || e.contains("settings not saved")
                        || e.contains("no folder for settings")
                        || (part == Part::Charging
                            && self.observed_charge() != report.before_charge);
                    report.set(part, if uncertain { Status::Unknown } else { Status::Failed }, &e);
                    stop = true;
                }
            }
            if part == Part::Fans
                || (part == Part::Power && !report.rows.iter().any(|r| r.part == Part::Fans))
            {
                mode_lock.take();
            }
        }
        drop(mode_lock);
        drop(gpu_lock);
        if stop && preflight_ok {
            self.restore_visible(p, &mut report, &before)?;
        }
        report.running = false;
        if manual && stop && !report.rows.iter().any(|row| row.status == Status::Unknown) {
            self.offer_retry(&mut report, p, preflight_ok);
        }
        self.mark_changed();
        self.application.save(&report)?;
        Ok(report)
    }
    fn offer_retry(&self, report: &mut Report, p: &Profile, started: bool) {
        let config = self.config.get();
        if profiles::find(&config, &p.name) != Some(p) {
            return;
        }
        let mut target = p.clone();
        if started {
            let failed = |part| report.state(part) == Status::Failed;
            if failed(Part::Gpu) || (failed(Part::Fans) && p.fan_mode.is_none()) {
                return;
            }
            if !failed(Part::Brightness) {
                target.screen_pct = None;
            }
            if !failed(Part::Refresh) {
                target.refresh_hz = None;
            }
            if !failed(Part::Power) {
                target.power_mode = None;
            }
            if !failed(Part::Fans) {
                target.fan_mode = None;
                target.curve = None;
            }
            if !failed(Part::Lighting) {
                target.light = Default::default();
            }
            if !failed(Part::Boost) {
                target.boost = None;
            }
            if !failed(Part::Charging) {
                target.charge = None;
            }
            if !failed(Part::Mouse) {
                target.mouse = None;
            }
        }
        if requested(&target, false, false).is_empty() {
            return;
        }
        let charge = target.charge.and_then(|_| self.observed_charge());
        let mouse = target.mouse.as_ref().and_then(|_| self.mouse.get()?.read());
        report.retry = true;
        *self.application.retry.lock().unwrap() = Some(Retry {
            id: report.id,
            target,
            config,
            modes: self.sent(),
            screen: self.screen_pct(),
            rate: self.profile_rate(),
            mouse,
            charge,
        });
    }

    pub(super) fn retry_profile(&self, id: u64) -> Result<Report, String> {
        let _lock =
            self.application.lock.try_lock().map_err(|_| "Another profile is being applied")?;
        let retry = self
            .application
            .retry
            .lock()
            .unwrap()
            .take_if(|r| r.id == id)
            .ok_or("This retry is no longer available")?;
        let target = &retry.target;
        if self.config.get() != retry.config
            || self.sent() != retry.modes
            || self.screen_pct() != retry.screen
            || self.profile_rate() != retry.rate
            || retry.mouse.is_some() && self.mouse.get().and_then(|p| p.read()) != retry.mouse
            || retry.charge.is_some() && self.observed_charge() != retry.charge
        {
            if let Some(mut report) = self.application.latest() {
                report.retry = false;
                self.application.save(&report)?;
            }
            return Err(
                "Settings changed since the attempt. Review the profile before applying again."
                    .into(),
            );
        }
        let previous = self.application.latest();
        let mut next =
            self.execute_profile(target, self.mouse_of(target).as_ref(), true, Intent::Manual)?;
        if let Some(mut prior) = previous {
            for row in next.rows.drain(..) {
                if let Some(old) = prior.rows.iter_mut().find(|r| r.part == row.part) {
                    *old = row;
                } else {
                    prior.rows.push(row);
                }
            }
            next.rows = prior.rows;
            next.before_brightness = next.before_brightness.or(prior.before_brightness);
            next.before_hz = next.before_hz.or(prior.before_hz);
            next.before_charge = next.before_charge.or(prior.before_charge);
            self.application.save(&next)?;
        }
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firmware::{commands::Write, mock::Mock, queue::Queue};
    use std::sync::Arc;

    fn setup(path: &std::path::Path) -> (Control, Arc<Mutex<Vec<Write>>>) {
        let mock = Mock::default();
        let writes = mock.written.clone();
        let control = Control::new(
            Queue::start(|| Ok(mock)),
            config::Store::at(Some(path.into())),
            true,
            true,
        );
        (control, writes)
    }

    #[test]
    fn invalid_curve_and_missing_mouse_stop_before_any_changes() {
        let dir = crate::test_folder("profile-preflight");
        let (control, writes) = setup(&dir.join("config.json"));
        let mut curve = curve::DEFAULT;
        curve.cpu[1].duty_pct = 1;
        let mut p = Profile {
            screen_pct: Some(25),
            power_mode: Some(PowerMode::Quiet),
            fan_mode: Some(FanMode::Custom),
            curve: Some(curve),
            ..Default::default()
        };
        assert!(control.apply(&p, true, true).is_err());
        assert_eq!(control.application.latest().unwrap().state(Part::Fans), Status::Failed);
        p.curve = Some(curve::DEFAULT);
        p.mouse = Some("Missing".into());
        assert!(control.apply(&p, true, true).is_err());
        assert_eq!(control.application.latest().unwrap().state(Part::Mouse), Status::Failed);
        assert_eq!(control.screen_pct(), Some(80));
        assert!(writes.lock().unwrap().is_empty());
    }

    #[test]
    fn a_late_failure_restores_the_screen_and_retry_does_not_repeat_power() {
        let dir = crate::test_folder("profile-retry");
        let mock = Mock::default();
        mock.reject_auto_once.store(true, Ordering::Relaxed);
        let writes = mock.written.clone();
        let control = Control::new(
            Queue::start(|| Ok(mock)),
            config::Store::at(Some(dir.join("config.json"))),
            true,
            true,
        );
        let p = Profile {
            name: "Desk".into(),
            screen_pct: Some(30),
            power_mode: Some(PowerMode::Quiet),
            fan_mode: Some(FanMode::Automatic),
            ..Default::default()
        };
        control.config.update(|c| c.profiles.push(p.clone())).unwrap();
        control.apply(&p, true, true).unwrap_err();
        let report = control.application.latest().unwrap();
        assert_eq!(report.state(Part::Brightness), Status::Restored);
        assert_eq!(report.state(Part::Power), Status::Applied);
        assert_eq!(report.state(Part::Fans), Status::Failed);
        assert_eq!(control.screen_pct(), Some(80));
        assert!(report.retry);
        let retry = control.retry_profile(report.id).unwrap();
        assert_eq!(retry.state(Part::Brightness), Status::Restored);
        assert_eq!(retry.state(Part::Fans), Status::Applied);
        assert!(control.retry_profile(report.id).is_err());
        assert_eq!(
            *writes.lock().unwrap(),
            [Write::Power(PowerMode::Quiet), Write::Fan(FanMode::Automatic)]
        );
    }

    #[test]
    fn every_component_can_fail_without_hiding_the_partial_result() {
        let p = Profile {
            name: "Complete".into(),
            power_mode: Some(PowerMode::Quiet),
            screen_pct: Some(40),
            refresh_hz: Some(144),
            charge: Some(ChargeChoice { on: true, start: 60, stop: 80 }),
            boost: Some(Boost::default()),
            light: profiles::ProfileLight {
                brightness: Some(Brightness::Two),
                ..Default::default()
            },
            fan_mode: Some(FanMode::Automatic),
            ..Default::default()
        };
        let parts = requested(&p, true, false);
        assert_eq!(parts.len(), 9);
        for (index, &failed) in parts.iter().enumerate() {
            let dir = crate::test_folder("profile-matrix");
            let (c, _) = setup(&dir.join("config.json"));
            let desk = devices::Desk::new(true);
            assert!(c.mouse.set(desk.port(|| ())).is_ok());
            let mouse = c.mouse.get().unwrap().read().unwrap();
            *c.application.fail_at.lock().unwrap() = Some(failed);
            let report = c.run_profile(&p, Some(&mouse), true, Intent::Manual).unwrap();
            assert_eq!(report.state(failed), Status::Failed, "{failed:?}");
            assert!(report.outcome().is_err());
            for part in &parts[index + 1..] {
                assert_eq!(report.state(*part), Status::Skipped);
            }
            assert_eq!(c.screen_pct(), Some(80));
            assert_eq!(c.profile_rate(), Some(60));
            assert_eq!(c.observed_charge().unwrap().start, 70);
            assert!(!report.running);
        }
    }

    #[test]
    fn a_newer_manual_choice_blocks_rollback_and_retry() {
        let dir = crate::test_folder("profile-conflict");
        let (c, writes) = setup(&dir.join("config.json"));
        let p = Profile {
            name: "Desk".into(),
            screen_pct: Some(30),
            fan_mode: Some(FanMode::Automatic),
            ..Default::default()
        };
        c.config.update(|cfg| cfg.profiles.push(p.clone())).unwrap();
        *c.application.fail_at.lock().unwrap() = Some(Part::Fans);
        let mut report = c.run_profile(&p, None, true, Intent::Manual).unwrap();
        assert!(report.retry);
        c.set_screen(55).unwrap();
        assert!(c.retry_profile(report.id).is_err());
        report.set(Part::Brightness, Status::Verified, "Read back");
        c.restore_visible(&p, &mut report, &c.config.get()).unwrap();
        assert_eq!(c.screen_pct(), Some(55));
        assert_eq!(report.state(Part::Brightness), Status::Unknown);
        assert!(writes.lock().unwrap().is_empty());
    }

    #[test]
    fn an_automatic_profile_reports_a_skipped_mouse_and_preserves_rescue() {
        let dir = crate::test_folder("profile-rescue");
        let (c, writes) = setup(&dir.join("config.json"));
        c.start_full(true).unwrap();
        let p = Profile {
            mouse: Some("Unavailable".into()),
            fan_mode: Some(FanMode::Automatic),
            ..Default::default()
        };
        c.apply_with(&p, None, false, false).unwrap();
        let report = c.application.latest().unwrap();
        assert_eq!(report.state(Part::Mouse), Status::Skipped);
        assert_eq!(c.full(), Some(Full::Hot));
        assert!(writes.lock().unwrap().iter().all(|w| *w == Write::Fan(FanMode::Maximum)));
    }

    #[test]
    fn no_write_when_the_journal_cannot_be_saved() {
        let dir = crate::test_folder("profile-save");
        let path = dir.join("config.json");
        let (c, writes) = setup(&path);
        std::fs::create_dir(path.with_extension("profile.json")).unwrap();
        let p = Profile { fan_mode: Some(FanMode::Maximum), ..Default::default() };
        assert!(c.apply(&p, true, true).is_err());
        assert!(c.application.latest().unwrap().interrupted);
        assert!(writes.lock().unwrap().is_empty());
    }

    #[test]
    fn interruption_is_read_only_on_restart() {
        let dir = crate::test_folder("profile-interruption");
        let path = dir.join("config.json");
        let (control, _) = setup(&path);
        control.config.update(|c| c.power_mode = Some(PowerMode::Quiet)).unwrap();
        let mut report = Report::new("Desk", true, vec![Part::Power, Part::Mouse]);
        report.set(Part::Power, Status::Unknown, "In progress");
        control.application.save(&report).unwrap();
        let (again, writes) = setup(&path);
        let report = again.application.latest().unwrap();
        assert!(report.interrupted && !report.retry);
        assert_eq!(report.state(Part::Power), Status::Unknown);
        assert_eq!(report.state(Part::Mouse), Status::Skipped);
        assert!(again.retry_profile(report.id).is_err());
        again.reapply(Why::Start).unwrap();
        assert!(writes.lock().unwrap().is_empty());
        again.application.dismiss(report.id).unwrap();
        let (third, _) = setup(&path);
        assert!(third.application.latest().is_none());
    }
}
