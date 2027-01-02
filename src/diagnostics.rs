//! A bounded text protocol: i = identity, ? = counters, + / - = periodic counters.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Identity,
    Status,
}

pub struct Diagnostics {
    pub trace: bool,
    ticks: u32,
    stalled: u32,
    dropped: u32,
}

impl Diagnostics {
    pub const fn new() -> Self {
        Self {
            trace: false,
            ticks: 0,
            stalled: 0,
            dropped: 0,
        }
    }

    pub fn tick(&mut self, full: bool) {
        self.ticks = self.ticks.wrapping_add(1);
        self.stalled = self.stalled.wrapping_add(u32::from(full));
    }

    pub fn command(&mut self, packet: &[u8]) -> Option<Command> {
        match packet.trim_ascii() {
            b"i" => Some(Command::Identity),
            b"?" => Some(Command::Status),
            b"+" => {
                self.trace = true;
                Some(Command::Status)
            }
            b"-" => {
                self.trace = false;
                Some(Command::Status)
            }
            _ => None,
        }
    }

    pub fn response(&mut self, command: Command, send: impl FnOnce(&[u8]) -> bool) {
        let sent = match command {
            Command::Identity => send(b"ch32x smart-keymap sync-cdc/v1\r\n"),
            Command::Status => {
                let mut line = *b"ticks=00000000 stalled=00000000 dropped=00000000\r\n";
                hex(&mut line[6..14], self.ticks);
                hex(&mut line[23..31], self.stalled);
                hex(&mut line[40..48], self.dropped);
                send(&line)
            }
        };

        self.dropped = self.dropped.wrapping_add(u32::from(!sent));
    }
}

fn hex(out: &mut [u8], value: u32) {
    for (i, digit) in out.iter_mut().rev().enumerate() {
        *digit = b"0123456789abcdef"[((value >> (i * 4)) & 15) as usize];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_describes_the_protocol_not_a_specific_board() {
        let mut diagnostics = Diagnostics::new();

        assert_eq!(diagnostics.command(b"i"), Some(Command::Identity));
        diagnostics.response(Command::Identity, |line| {
            assert_eq!(line, b"ch32x smart-keymap sync-cdc/v1\r\n");
            true
        });
    }

    #[test]
    fn opt_in_and_count_drops_without_retry() {
        let mut diagnostics = Diagnostics::new();
        assert!(!diagnostics.trace);
        assert_eq!(diagnostics.command(b"+\r\n"), Some(Command::Status));
        assert!(diagnostics.trace);
        assert_eq!(diagnostics.command(b"arbitrary"), None);

        diagnostics.tick(true);
        diagnostics.tick(false);
        diagnostics.response(Command::Status, |_| false);

        diagnostics.response(Command::Status, |line| {
            assert_eq!(line, b"ticks=00000002 stalled=00000001 dropped=00000001\r\n");
            true
        });

        diagnostics.command(b"-");
        assert!(!diagnostics.trace);
    }
}
