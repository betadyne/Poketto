use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use nsh_core::element::CallbackArgs;
use nsh_core::prelude::{CallCx, Callback, Stop, spawn};
use parking_lot::Mutex;
use poketto_core::events::{CoreEvent, EventSink};
use tokio::sync::mpsc;

use crate::dto::{GameExitedDto, PlaytimeUpdatedDto};

struct Subscriber {
    id: u64,
    tx: mpsc::UnboundedSender<CoreEvent>,
}

#[derive(Default)]
pub struct NshEventSink {
    next_id: AtomicU64,
    subscribers: Mutex<Vec<Subscriber>>,
}

impl NshEventSink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self) -> (u64, mpsc::UnboundedReceiver<CoreEvent>) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let (tx, rx) = mpsc::unbounded_channel();
        self.subscribers.lock().push(Subscriber { id, tx });
        (id, rx)
    }

    pub fn unsubscribe(&self, id: u64) -> bool {
        let mut subscribers = self.subscribers.lock();
        let before = subscribers.len();
        subscribers.retain(|sub| sub.id != id);
        subscribers.len() != before
    }

    pub fn subscriber_count(&self) -> usize {
        self.subscribers.lock().len()
    }
}

impl EventSink for NshEventSink {
    fn emit(&self, event: CoreEvent) {
        self.subscribers
            .lock()
            .retain(|sub| sub.tx.send(event.clone()).is_ok());
    }
}

pub fn extract_game_exited(event: CoreEvent) -> Option<GameExitedDto> {
    match event {
        CoreEvent::GameExited(payload) => Some(payload.into()),
        CoreEvent::PlaytimeUpdated(_) => None,
    }
}

pub fn extract_playtime_updated(event: CoreEvent) -> Option<PlaytimeUpdatedDto> {
    match event {
        CoreEvent::PlaytimeUpdated(payload) => Some(payload.into()),
        CoreEvent::GameExited(_) => None,
    }
}

fn make_stop(sink: &Arc<NshEventSink>, id: u64, cancelled: Arc<AtomicBool>) -> Stop {
    let weak = Arc::downgrade(sink);
    Stop::new(move || {
        cancelled.store(true, Ordering::Release);
        if let Some(sink) = weak.upgrade() {
            sink.unsubscribe(id);
        }
    })
}

async fn run_pump<T, F, D>(
    mut rx: mpsc::UnboundedReceiver<CoreEvent>,
    cancelled: Arc<AtomicBool>,
    mut extract: F,
    mut deliver: D,
) where
    F: FnMut(CoreEvent) -> Option<T>,
    D: FnMut(T),
{
    while let Some(event) = rx.recv().await {
        if cancelled.load(Ordering::Acquire) {
            break;
        }
        if let Some(payload) = extract(event) {
            deliver(payload);
        }
    }
}

pub fn subscribe_event<T, F>(
    sink: &Arc<NshEventSink>,
    listener: Callback<T>,
    cx: CallCx<'_>,
    extract: F,
) -> Stop
where
    T: CallbackArgs + 'static,
    F: FnMut(CoreEvent) -> Option<T> + 'static,
{
    let (id, rx) = sink.subscribe();
    let cancelled = Arc::new(AtomicBool::new(false));
    let pump_cancelled = Arc::clone(&cancelled);
    cx.start(async move {
        let _pump = spawn(run_pump(rx, pump_cancelled, extract, move |payload| {
            listener.post(payload);
        }));
    });
    make_stop(sink, id, cancelled)
}

pub fn subscribe_game_exited(
    sink: &Arc<NshEventSink>,
    listener: Callback<GameExitedDto>,
    cx: CallCx<'_>,
) -> Stop {
    subscribe_event(sink, listener, cx, extract_game_exited)
}

pub fn subscribe_playtime_updated(
    sink: &Arc<NshEventSink>,
    listener: Callback<PlaytimeUpdatedDto>,
    cx: CallCx<'_>,
) -> Stop {
    subscribe_event(sink, listener, cx, extract_playtime_updated)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::thread;

    use poketto_core::models::{GameExitedPayload, PlaytimeUpdatedPayload};

    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    fn sample_playtime(game_id: &str, duration_seconds: u64) -> CoreEvent {
        CoreEvent::PlaytimeUpdated(PlaytimeUpdatedPayload {
            game_id: game_id.to_string(),
            duration_seconds,
        })
    }

    fn sample_exited(game_id: &str, play_minutes: u64) -> CoreEvent {
        CoreEvent::GameExited(GameExitedPayload {
            game_id: game_id.to_string(),
            play_minutes,
        })
    }

    #[test]
    fn test_nsh_event_sink_is_send_and_sync() {
        assert_send_sync::<NshEventSink>();
        let sink = NshEventSink::new();
        assert_eq!(sink.subscriber_count(), 0);
    }

    #[test]
    fn test_emit_fans_out_events_in_order_to_multiple_subscribers() {
        let sink = NshEventSink::new();
        let (_id1, mut rx1) = sink.subscribe();
        let (_id2, mut rx2) = sink.subscribe();
        assert_eq!(sink.subscriber_count(), 2);

        let first = sample_playtime("g1", 120);
        let second = sample_exited("g1", 2);
        sink.emit(first.clone());
        sink.emit(second.clone());

        assert_eq!(rx1.try_recv(), Ok(first.clone()));
        assert_eq!(rx1.try_recv(), Ok(second.clone()));
        assert_eq!(rx2.try_recv(), Ok(first));
        assert_eq!(rx2.try_recv(), Ok(second));
    }

    #[test]
    fn test_unsubscribe_removes_only_target_subscriber() {
        let sink = NshEventSink::new();
        let (id1, mut rx1) = sink.subscribe();
        let (_id2, mut rx2) = sink.subscribe();

        assert!(sink.unsubscribe(id1));
        assert!(!sink.unsubscribe(id1));
        assert_eq!(sink.subscriber_count(), 1);
        assert_eq!(rx1.try_recv(), Err(mpsc::error::TryRecvError::Disconnected));

        let event = sample_exited("g2", 5);
        sink.emit(event.clone());
        assert_eq!(rx2.try_recv(), Ok(event));
    }

    #[test]
    fn test_emit_prunes_dropped_receivers_automatically() {
        let sink = NshEventSink::new();
        let (_id1, rx1) = sink.subscribe();
        let (_id2, mut rx2) = sink.subscribe();
        assert_eq!(sink.subscriber_count(), 2);

        drop(rx1);
        let event = sample_playtime("g3", 45);
        sink.emit(event.clone());

        assert_eq!(rx2.try_recv(), Ok(event));
        assert_eq!(sink.subscriber_count(), 1);
    }

    #[test]
    fn test_extractors_filter_and_convert_core_events() {
        assert_eq!(
            extract_game_exited(sample_exited("g1", 9)),
            Some(GameExitedDto {
                game_id: "g1".to_string(),
                play_minutes: 9,
            })
        );
        assert_eq!(extract_game_exited(sample_playtime("g1", 540)), None);

        assert_eq!(
            extract_playtime_updated(sample_playtime("g2", 180)),
            Some(PlaytimeUpdatedDto {
                game_id: "g2".to_string(),
                duration_seconds: 180,
            })
        );
        assert_eq!(extract_playtime_updated(sample_exited("g2", 3)), None);
    }

    #[test]
    fn test_make_stop_unsubscribes_and_sets_cancelled_on_drop() {
        let sink = Arc::new(NshEventSink::new());
        let (id, mut rx) = sink.subscribe();
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = make_stop(&sink, id, Arc::clone(&cancelled));

        assert_eq!(sink.subscriber_count(), 1);
        assert!(!cancelled.load(Ordering::Acquire));

        drop(stop);
        assert!(cancelled.load(Ordering::Acquire));
        assert_eq!(sink.subscriber_count(), 0);
        assert_eq!(rx.try_recv(), Err(mpsc::error::TryRecvError::Disconnected));

        let weak_sink = Arc::new(NshEventSink::new());
        let (weak_id, _weak_rx) = weak_sink.subscribe();
        let weak_cancelled = Arc::new(AtomicBool::new(false));
        let weak_stop = make_stop(&weak_sink, weak_id, Arc::clone(&weak_cancelled));
        drop(weak_sink);
        drop(weak_stop);
        assert!(weak_cancelled.load(Ordering::Acquire));
    }

    #[test]
    fn test_run_pump_filters_delivers_in_order_and_exits_when_stopped() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let sink = Arc::new(NshEventSink::new());
        let (id, rx) = sink.subscribe();
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = make_stop(&sink, id, Arc::clone(&cancelled));

        sink.emit(sample_exited("g1", 1));
        sink.emit(sample_playtime("g1", 60));
        sink.emit(sample_playtime("g2", 120));
        sink.unsubscribe(id);

        let delivered = Rc::new(RefCell::new(Vec::new()));
        let captured = Rc::clone(&delivered);
        rt.block_on(async move {
            run_pump(rx, cancelled, extract_playtime_updated, |dto| {
                captured.borrow_mut().push(dto);
            })
            .await;
        });

        drop(stop);
        assert_eq!(
            *delivered.borrow(),
            vec![
                PlaytimeUpdatedDto {
                    game_id: "g1".to_string(),
                    duration_seconds: 60,
                },
                PlaytimeUpdatedDto {
                    game_id: "g2".to_string(),
                    duration_seconds: 120,
                },
            ]
        );
    }

    #[test]
    fn test_run_pump_skips_buffered_events_after_stop_cancelled() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let sink = Arc::new(NshEventSink::new());
        let (id, rx) = sink.subscribe();
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = make_stop(&sink, id, Arc::clone(&cancelled));

        sink.emit(sample_playtime("g1", 90));
        drop(stop);

        let delivered = Rc::new(RefCell::new(Vec::new()));
        let captured = Rc::clone(&delivered);
        rt.block_on(async move {
            run_pump(rx, cancelled, extract_playtime_updated, |dto| {
                captured.borrow_mut().push(dto);
            })
            .await;
        });

        assert!(delivered.borrow().is_empty());
    }

    #[test]
    fn test_emit_is_safe_across_background_threads() {
        let sink = Arc::new(NshEventSink::new());
        let (_id, mut rx) = sink.subscribe();
        let workers = 4u64;
        let per_worker = 25u64;

        let mut handles = Vec::new();
        for w in 0..workers {
            let sink = Arc::clone(&sink);
            handles.push(thread::spawn(move || {
                for i in 0..per_worker {
                    sink.emit(sample_playtime(&format!("w{w}"), i));
                }
            }));
        }

        for handle in handles {
            handle.join().unwrap();
        }

        let mut count = 0u64;
        while rx.try_recv().is_ok() {
            count += 1;
        }
        assert_eq!(count, workers * per_worker);
    }
}
