use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::models::{GameExitedPayload, PlaytimeUpdatedPayload};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoreEvent {
    GameExited(GameExitedPayload),
    PlaytimeUpdated(PlaytimeUpdatedPayload),
}

pub trait EventSink: Send + Sync + 'static {
    fn emit(&self, event: CoreEvent);
}

#[derive(Debug, Default)]
pub struct NoopEventSink;

impl EventSink for NoopEventSink {
    fn emit(&self, _event: CoreEvent) {}
}

#[derive(Debug, Default)]
pub struct RecordingEventSink {
    events: Mutex<Vec<CoreEvent>>,
}

impl RecordingEventSink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn events(&self) -> Vec<CoreEvent> {
        self.events.lock().clone()
    }
}

impl EventSink for RecordingEventSink {
    fn emit(&self, event: CoreEvent) {
        self.events.lock().push(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recording_event_sink_captures_events_in_order() {
        let sink = RecordingEventSink::new();
        let updated = CoreEvent::PlaytimeUpdated(PlaytimeUpdatedPayload {
            game_id: "g1".to_string(),
            duration_seconds: 120,
        });
        let exited = CoreEvent::GameExited(GameExitedPayload {
            game_id: "g1".to_string(),
            play_minutes: 2,
        });

        sink.emit(updated.clone());
        sink.emit(exited.clone());

        assert_eq!(sink.events(), vec![updated, exited]);
    }

    #[test]
    fn test_noop_event_sink_accepts_events() {
        let sink = NoopEventSink;
        sink.emit(CoreEvent::GameExited(GameExitedPayload {
            game_id: "g2".to_string(),
            play_minutes: 0,
        }));
    }
}
