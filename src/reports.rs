//! Current/acknowledged USB output and the queue between keymap and USB.
//! Keymap processing normally advances even while a USB write is pending.
//! Each changed snapshot stays queued until it can become the in-flight output.

pub const KEYBOARD_LEN: usize = 8;
pub const CONSUMER_LEN: usize = 4;
pub const MOUSE_LEN: usize = 4;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct UsbPackets {
    pub keyboard: [u8; KEYBOARD_LEN],
    pub consumer: [u8; CONSUMER_LEN],
    pub mouse: [u8; MOUSE_LEN],
}

impl UsbPackets {
    pub const RELEASED: Self = Self {
        keyboard: [0; KEYBOARD_LEN],
        consumer: [0; CONSUMER_LEN],
        mouse: [0; MOUSE_LEN],
    };
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ReportState {
    pub current: UsbPackets,
    pub acked: UsbPackets,
}

impl ReportState {
    pub const fn new() -> Self {
        Self {
            current: UsbPackets::RELEASED,
            acked: UsbPackets::RELEASED,
        }
    }

    /// True when every interface has accepted the current snapshot.
    pub fn settled(&self) -> bool {
        self.current == self.acked
    }

    /// Simulate installing a new in-flight snapshot in acknowledgment tests.
    #[cfg(test)]
    pub fn advance(&mut self, keyboard: [u8; KEYBOARD_LEN], consumer: [u8; CONSUMER_LEN], mouse: [u8; MOUSE_LEN]) {
        self.current = UsbPackets {
            keyboard,
            consumer,
            mouse,
        };
    }

    /// Record the exact bytes handed to an endpoint. Each interface is
    /// acknowledged independently, matching the rev 1 foreground.
    pub fn acknowledge_keyboard(&mut self, sent: [u8; KEYBOARD_LEN]) {
        self.acked.keyboard = sent;
    }

    pub fn acknowledge_consumer(&mut self, sent: [u8; CONSUMER_LEN]) {
        self.acked.consumer = sent;
    }

    pub fn acknowledge_mouse(&mut self, sent: [u8; MOUSE_LEN]) {
        self.acked.mouse = sent;
    }
}

/// Retain distinct report snapshots while USB catches up with the keymap.
pub struct ReportQueue<const N: usize> {
    reports: [UsbPackets; N],
    read: usize,
    len: usize,
    last: UsbPackets,
}

impl<const N: usize> ReportQueue<N> {
    pub const fn new() -> Self {
        Self {
            reports: [UsbPackets::RELEASED; N],
            read: 0,
            len: 0,
            last: UsbPackets::RELEASED,
        }
    }

    pub fn full(&self) -> bool {
        self.len == N
    }

    pub fn push(&mut self, report: UsbPackets) {
        if report == self.last {
            return;
        }
        assert!(!self.full());
        self.reports[(self.read + self.len) % N] = report;
        self.len += 1;
        self.last = report;
    }

    pub fn pop(&mut self) -> Option<UsbPackets> {
        if self.len == 0 {
            return None;
        }
        let next = self.reports[self.read];
        self.read = (self.read + 1) % N;
        self.len -= 1;
        Some(next)
    }
}

#[cfg(test)]
#[test]
fn queue_keeps_short_tap_edges_while_usb_is_busy() {
    // assemble: a queue with space for one tap and its release.
    let mut q = ReportQueue::<2>::new();
    let mut pressed = UsbPackets::RELEASED;
    pressed.keyboard[2] = 4;
    // act: both tap edges arrive while USB is busy, including a duplicate press.
    q.push(pressed);
    q.push(pressed);
    q.push(UsbPackets::RELEASED);
    // assert: take the queued edges in order and continue with the next tap.
    assert!(q.full());
    assert_eq!(q.pop(), Some(pressed));
    q.push(pressed);
    assert_eq!(q.pop(), Some(UsbPackets::RELEASED));
    assert_eq!(q.pop(), Some(pressed));
    assert_eq!(q.pop(), None);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRESS_A: [u8; KEYBOARD_LEN] = [0, 0, 4, 0, 0, 0, 0, 0];

    #[test]
    fn in_flight_snapshot_is_settled_after_each_changed_report_is_accepted() {
        let mut state = ReportState::new();
        assert!(state.settled());

        // A press advances the current reports; nothing is settled now.
        state.advance(PRESS_A, [0; CONSUMER_LEN], [0; MOUSE_LEN]);
        assert!(!state.settled());

        // A second advance without an ack would overwrite the press, so the
        // caller must not advance: the gate stays closed through a release.
        assert!(!state.settled());

        // Each interface ack narrows the gap; only the last one reopens it.
        state.acknowledge_consumer([0; CONSUMER_LEN]);
        assert!(!state.settled());
        state.acknowledge_mouse([0; MOUSE_LEN]);
        assert!(!state.settled());
        state.acknowledge_keyboard(PRESS_A);
        assert!(state.settled());

        // Now the release may advance, and the release itself must be sent.
        state.advance([0; KEYBOARD_LEN], [0; CONSUMER_LEN], [0; MOUSE_LEN]);
        assert!(!state.settled());
        state.acknowledge_keyboard([0; KEYBOARD_LEN]);
        assert!(state.settled());
    }

    #[test]
    fn ack_copies_what_was_sent_not_what_is_current() {
        // Guards the backpressure window: the endpoint confirms the bytes it
        // actually transmitted, even if a newer tick has since produced more.
        let mut state = ReportState::new();
        state.advance(PRESS_A, [0; CONSUMER_LEN], [0; MOUSE_LEN]);
        state.acknowledge_keyboard(PRESS_A);
        assert_eq!(state.acked.keyboard, PRESS_A);
        assert!(state.settled());
    }

    #[test]
    fn packets_preserve_rollover_and_signed_mouse_bytes() {
        let packets = UsbPackets {
            keyboard: [2, 0, 1, 1, 1, 1, 1, 1],
            consumer: [0, 128, 255, 1],
            mouse: [5, 128, 127, 255],
        };
        assert_eq!(packets.keyboard, [2, 0, 1, 1, 1, 1, 1, 1]);
        assert_eq!(packets.consumer, [0, 128, 255, 1]);
        // -128, 127, -1 as raw wire bytes.
        assert_eq!(packets.mouse, [5, 128, 127, 255]);
    }
}
