//! Driver handoff and permission for one GPU transition.
use serde::Serialize;
use std::sync::{
    Mutex,
    mpsc::{self, Sender},
};
use std::time::Duration;

#[derive(Clone, Copy)]
pub enum Intent {
    Manual,
    Rule,
    Retry(u64),
}

#[derive(Debug, Eq, PartialEq)]
pub enum Workload {
    Idle,
    Busy(Vec<String>),
    Unknown,
}

impl Workload {
    fn description(&self) -> String {
        match self {
            Self::Idle => "No active GPU programs were found.".into(),
            Self::Unknown => "Windows could not identify every program using the GPU.".into(),
            Self::Busy(names) => format!("Using the GPU: {}", names.join(", ")),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Pending {
    pub id: u64,
    pub reason: String,
}

#[derive(Default)]
struct State {
    next: u64,
    pending: Option<Pending>,
}

#[derive(Default)]
pub struct Gate {
    state: Mutex<State>,
    ack: Mutex<Option<Sender<()>>>,
}

impl Gate {
    pub fn wait(&self, timeout: Duration, pause: impl FnOnce()) -> Result<(), String> {
        let (tx, rx) = mpsc::channel();
        *self.ack.lock().unwrap() = Some(tx);
        pause();
        if rx.recv_timeout(timeout).is_err() {
            self.ack.lock().unwrap().take();
            return Err(
                "GPU monitoring did not release the driver in time. No switch was sent.".into()
            );
        }
        Ok(())
    }

    pub fn released(&self) {
        if let Some(tx) = self.ack.lock().unwrap().take() {
            let _ = tx.send(());
        }
    }

    pub fn pending(&self) -> Option<Pending> {
        self.state.lock().unwrap().pending.clone()
    }

    pub fn cancel(&self, id: u64) -> bool {
        self.state.lock().unwrap().pending.take_if(|p| p.id == id).is_some()
    }

    pub fn clear(&self) {
        self.state.lock().unwrap().pending = None;
    }

    pub fn authorize(
        &self,
        intent: Intent,
        mut inspect: impl FnMut() -> Workload,
        confirm: impl FnOnce(&str) -> bool,
    ) -> Result<(), String> {
        let load = inspect();
        if matches!(intent, Intent::Manual) {
            if !confirm(&load.description()) {
                return Err("GPU switch cancelled".into());
            }
            let current = inspect();
            if current != Workload::Idle && current != load {
                return Err("GPU programs changed. Review them and try again.".into());
            }
            return Ok(());
        }
        // Cancellation and claiming the one allowed execution are mutually exclusive.
        let mut state = self.state.lock().unwrap();
        if let Intent::Retry(id) = intent
            && state.pending.as_ref().is_none_or(|p| p.id != id)
        {
            return Err("GPU request expired or cancelled".into());
        }
        if load == Workload::Idle {
            state.pending = None;
            return Ok(());
        }
        let reason = format!("Power Saving deferred. {}", load.description());
        let id = match intent {
            Intent::Retry(id) => id,
            _ => {
                state.next += 1;
                state.next
            }
        };
        state.pending = Some(Pending { id, reason });
        // Program names belong in the local pending view, never the log.
        Err("Power Saving deferred. Review or cancel it in Control Center.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deferral_can_be_cancelled_and_cannot_be_reused() {
        let gate = Gate::default();
        assert!(
            gate.authorize(Intent::Rule, || Workload::Busy(vec!["game.exe".into()]), |_| panic!())
                .is_err()
        );
        let pending = gate.pending().unwrap();
        assert!(pending.reason.contains("game.exe"));
        assert!(
            gate.authorize(Intent::Retry(pending.id), || Workload::Unknown, |_| panic!()).is_err()
        );
        assert!(gate.cancel(pending.id));
        assert!(
            gate.authorize(Intent::Retry(pending.id), || Workload::Idle, |_| panic!()).is_err()
        );
        assert!(gate.pending().is_none());
    }

    #[test]
    fn fresh_idle_is_required_and_only_one_retry_can_win() {
        let gate = Gate::default();
        gate.authorize(Intent::Rule, || Workload::Unknown, |_| panic!()).unwrap_err();
        let retry = Intent::Retry(gate.pending().unwrap().id);
        assert!(gate.authorize(retry, || Workload::Idle, |_| panic!()).is_ok());
        assert!(gate.authorize(retry, || Workload::Idle, |_| panic!()).is_err());
    }

    #[test]
    fn cancellation_during_the_last_inspection_wins() {
        let gate = Gate::default();
        gate.authorize(Intent::Rule, || Workload::Unknown, |_| panic!()).unwrap_err();
        let id = gate.pending().unwrap().id;
        let result = gate.authorize(
            Intent::Retry(id),
            || {
                assert!(gate.cancel(id));
                Workload::Idle
            },
            |_| panic!(),
        );
        assert!(result.is_err());
        assert!(gate.pending().is_none());
    }

    #[test]
    fn a_changed_workload_needs_new_consent() {
        let gate = Gate::default();
        let mut readings = [Workload::Idle, Workload::Busy(vec!["render.exe".into()])].into_iter();
        assert!(gate.authorize(Intent::Manual, || readings.next().unwrap(), |_| true).is_err());
        assert!(gate.authorize(Intent::Manual, || Workload::Unknown, |_| false).is_err());
        assert!(
            gate.authorize(
                Intent::Manual,
                || Workload::Busy(vec!["render.exe".into()]),
                |text| text.contains("render.exe")
            )
            .is_ok()
        );
    }

    #[test]
    fn release_is_bounded_and_old_acknowledgement_cannot_cross_requests() {
        let gate = Gate::default();
        assert!(gate.wait(Duration::from_millis(1), || {}).is_err());
        gate.released();
        gate.wait(Duration::from_secs(1), || gate.released()).unwrap();
    }
}
