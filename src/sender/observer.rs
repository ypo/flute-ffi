use std::time::UNIX_EPOCH;

use flute::sender::Subscriber;

/// Callback when an object is transferred.
///
/// # Arguments
///
/// * `evt`: A reference to a `CEvent` representing the event.
/// * `now`: The current time as a `u64` value.
///
pub type SenderEventFn = extern "C" fn(evt: &CEvent, now: u64);

/// Represents an event related to object transfer.
#[repr(C)]
pub struct CEvent {
    /// The TOI (Transfer Object Identifier) of the object
    toi: u64,
    /// An event type indicator. `0` when the transfer starts, `1` when the transfer is done.
    evt_type: u8,
}

pub struct CObserver {
    pub on_sender_event_cb: SenderEventFn,
}

impl Subscriber for CObserver {
    fn on_sender_event(&self, evt: &flute::sender::Event, now: std::time::SystemTime) {
        let file_info = match evt {
            flute::sender::Event::StartTransfer(info) => info,
            flute::sender::Event::StopTransfer(info) => info,
        };

        let evt_type = match evt {
            flute::sender::Event::StartTransfer(_) => 0,
            flute::sender::Event::StopTransfer(_) => 1,
        };

        let c_event = CEvent {
            toi: file_info.toi as u64,
            evt_type,
        };

        let now = now.duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
        (self.on_sender_event_cb)(&c_event, now)
    }
}
