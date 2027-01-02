//! Current/acknowledged USB output and the queue between keymap and USB.
//! Keymap processing normally advances even while a USB write is pending.
//! Each changed snapshot stays queued until it can become the in-flight output.

pub const KEYBOARD_LEN: usize = 8;
pub const CONSUMER_LEN: usize = 4;
pub const MOUSE_LEN: usize = 5;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct UsbPackets {
    pub keyboard: [u8; KEYBOARD_LEN],
    pub consumer: [u8; CONSUMER_LEN],
    pub mouse: [u8; MOUSE_LEN],
}

impl UsbPackets {
    pub fn has_mouse_motion(&self) -> bool {
        self.mouse[1..].iter().any(|&byte| byte != 0)
    }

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
    mouse_pending: bool,
}

impl ReportState {
    pub const fn new() -> Self {
        Self {
            current: UsbPackets::RELEASED,
            acked: UsbPackets::RELEASED,
            mouse_pending: false,
        }
    }

    /// True when every interface has accepted the current snapshot.
    pub fn settled(&self) -> bool {
        self.current == self.acked && !self.mouse_pending
    }

    /// Start the next snapshot only after all interfaces have accepted the previous one.
    pub fn start(&mut self, report: UsbPackets) {
        assert!(self.settled());

        self.mouse_pending = report.mouse != self.acked.mouse || report.has_mouse_motion();
        self.current = report;
    }

    pub fn mouse_pending(&self) -> bool {
        self.mouse_pending
    }

    /// Record the exact bytes handed to an endpoint. Each interface is
    /// acknowledged independently after its write succeeds.
    pub fn acknowledge_keyboard(&mut self, sent: [u8; KEYBOARD_LEN]) {
        self.acked.keyboard = sent;
    }

    pub fn acknowledge_consumer(&mut self, sent: [u8; CONSUMER_LEN]) {
        self.acked.consumer = sent;
    }

    pub fn acknowledge_mouse(&mut self, sent: [u8; MOUSE_LEN]) {
        self.acked.mouse = sent;
        self.mouse_pending = false;
    }
}

/// Retain report changes and each relative mouse movement while USB catches up.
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
        if report == self.last && !report.has_mouse_motion() {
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
        // assemble: one snapshot changing all three HID interfaces.
        let mut state = ReportState::new();
        assert!(state.settled());
        let packets = UsbPackets {
            keyboard: PRESS_A,
            consumer: [0xe9, 0, 0, 0],
            mouse: [1, 2, 3, 4, 5],
        };
        state.start(packets);

        // act and assert: each independent acknowledgement leaves the others pending.
        assert!(!state.settled());
        state.acknowledge_keyboard(packets.keyboard);
        assert!(!state.settled());
        state.acknowledge_consumer(packets.consumer);
        assert!(!state.settled());
        state.acknowledge_mouse(packets.mouse);
        assert!(state.settled());
    }

    #[test]
    fn ack_copies_what_was_sent_not_what_is_current() {
        // assemble: a different snapshot is pending from the bytes just sent.
        let mut state = ReportState::new();
        state.current.keyboard = [0, 0, 5, 0, 0, 0, 0, 0];

        // act: acknowledge only the earlier press of A.
        state.acknowledge_keyboard(PRESS_A);

        // assert: B remains pending.
        assert_eq!(state.acked.keyboard, PRESS_A);
        assert!(!state.settled());
    }

    #[test]
    fn relative_mouse_motion_is_sent_once_per_tick_even_when_identical() {
        // assemble: two identical movements while keyboard USB is busy.
        let mut queue = ReportQueue::<2>::new();
        let mut state = ReportState::new();
        let packets = UsbPackets {
            keyboard: PRESS_A,
            mouse: [0, 1, 0, 0, 0],
            ..UsbPackets::RELEASED
        };
        queue.push(packets);
        queue.push(packets);

        // act: finish the mouse transfer before the keyboard transfer.
        state.start(queue.pop().unwrap());
        assert!(state.mouse_pending());
        state.acknowledge_mouse(packets.mouse);

        // assert: the same snapshot does not resend motion while keyboard waits.
        assert!(!state.mouse_pending());
        assert!(!state.settled());
        state.acknowledge_keyboard(PRESS_A);
        assert!(state.settled());

        // The next identical snapshot must still transmit its relative motion.
        state.start(queue.pop().unwrap());
        assert!(state.mouse_pending());
        state.acknowledge_mouse(packets.mouse);
        assert!(state.settled());
        assert_eq!(queue.pop(), None);
    }

    #[test]
    fn repeated_horizontal_scroll_is_not_coalesced() {
        // assemble: a horizontal-only movement and a queue with room for two snapshots.
        let mut queue = ReportQueue::<2>::new();
        let mut state = ReportState::new();
        let packets = UsbPackets {
            mouse: [0, 0, 0, 0, 1],
            ..UsbPackets::RELEASED
        };

        // act: queue two identical horizontal movements.
        queue.push(packets);
        queue.push(packets);

        // assert: both snapshots are transmitted independently.
        for _ in 0..2 {
            state.start(queue.pop().unwrap());
            assert!(state.mouse_pending());
            assert_eq!(state.current.mouse, packets.mouse);
            state.acknowledge_mouse(packets.mouse);
            assert!(state.settled());
        }
        assert_eq!(queue.pop(), None);
    }

    #[test]
    fn packets_preserve_rollover_and_signed_mouse_bytes() {
        // assemble: a rollover and signed relative mouse position.
        let packets = UsbPackets {
            keyboard: [2, 0, 1, 1, 1, 1, 1, 1],
            consumer: [0, 128, 255, 1],
            mouse: [5, 128, 127, 255, 129],
        };
        let mut queue = ReportQueue::<1>::new();

        // act: carry the packet through the queue.
        queue.push(packets);
        let sent = queue.pop().unwrap();

        // assert: wire bytes stay unchanged, including -128, 127, and -1.
        assert_eq!(sent, packets);
    }
}
