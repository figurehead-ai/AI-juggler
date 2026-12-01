//! The app's side of the broker ([`super::Host`]): the router at
//! dispatch (ADR-0041 §3), the AI log, today's counts (§7) and the Mac's
//! facts for the pause (§6, read through `machine_health`'s seams: a fact
//! the OS can't say reads as fine).

use std::sync::Arc;

use juggler_core::storage::memory::{Actor, NewEvent, Stream};
use juggler_supervisor::machine::{PressureLevel, ThermalState};

use super::pause::{Facts, Memory, Thermal};
use super::status::LogStream;
use super::{Host, ModelChoice};
use crate::features::ai::dto::AiJob;
use crate::features::ai::engine::{EngineError, Reason};
use crate::features::ai::run::{AiCount, note_usage};
use crate::features::ai::service::{Core, Routed, route_in};
use crate::state::AppState;

/// Other work's CPU is averaged over this long.
const CPU_WINDOW_MS: i64 = 60_000;

/// Requests from the app: routed on the AI service's engines with the
/// app's settings and configuration.
pub struct AppHost {
    core: Core,
    state: Arc<AppState>,
}

impl AppHost {
    /// The host for `state` over the service's `core`.
    #[must_use]
    pub(crate) const fn new(core: Core, state: Arc<AppState>) -> Self {
        Self { core, state }
    }
}

impl Host for AppHost {
    fn route(&self, job: AiJob, model: &ModelChoice) -> Result<Routed, EngineError> {
        let routed = route_in(&self.core, &self.state, job.job())?;
        match model {
            ModelChoice::Routed => Ok(routed),
            ModelChoice::Pinned(id) if *id == routed.card.model => Ok(routed),
            // The router no longer picks the pinned model: the route's
            // failure, never a silent switch.
            ModelChoice::Pinned(_) => Err(EngineError::NotHere(Reason::Unknown)),
        }
    }

    fn now_ms(&self) -> i64 {
        self.state.notifier.clock().now
    }

    fn log(&self, stream: LogStream, what: &'static str, payload: serde_json::Value) {
        let stream = match stream {
            LogStream::Chat => Stream::Chat,
            LogStream::Broker => Stream::Broker,
        };
        if let Ok(storage) = self.state.storage.lock() {
            let mut event = NewEvent::new(self.now_ms(), stream, what, Actor::App);
            event.payload = payload;
            let _ = storage.ai_log().append(&event, None);
        }
    }

    fn count(&self, tokens_in: AiCount, tokens_out: AiCount) {
        note_usage(&self.state, tokens_in, tokens_out);
    }

    fn facts(&self, quiet_since_ms: i64) -> Facts {
        let Ok(watch) = self.state.machine.lock() else {
            return Facts::default();
        };
        let snapshot = watch.sampler.snapshot();
        let power = snapshot.power;
        let latest = snapshot.latest.as_ref();
        let from = latest
            .map_or(0, |s| s.at_ms - CPU_WINDOW_MS)
            .max(quiet_since_ms);
        let cpu: Vec<f64> = snapshot
            .ring
            .iter()
            .filter(|s| s.at_ms >= from)
            .filter_map(|s| s.cpu_pct)
            .collect();
        #[allow(clippy::cast_precision_loss, reason = "at most 150 samples")]
        let other_cpu_percent =
            (!cpu.is_empty()).then(|| cpu.iter().sum::<f64>() / cpu.len() as f64);
        Facts {
            low_power: power.is_some_and(|p| p.low_power_mode),
            battery_low: power.is_some_and(|p| p.battery_low),
            on_battery: power.is_some_and(|p| p.on_battery),
            // The OS seam reports no charge percentage: unknown reads as
            // fine (ADR-0041 §10); the low-battery warning still pauses.
            battery_percent: None,
            thermal: match snapshot.thermal {
                Some(ThermalState::Serious) => Thermal::Serious,
                Some(ThermalState::Critical) => Thermal::Critical,
                Some(ThermalState::Nominal | ThermalState::Fair) | None => Thermal::Fine,
            },
            memory: match latest.and_then(|s| s.pressure) {
                Some(PressureLevel::Warning) => Memory::Warning,
                Some(PressureLevel::Critical) => Memory::Critical,
                Some(PressureLevel::Normal) | None => Memory::Fine,
            },
            other_cpu_percent,
        }
    }

    fn changed(&self) {
        crate::features::ai::commands::broker_changed();
    }
}
