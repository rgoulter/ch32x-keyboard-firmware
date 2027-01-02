//! A bounded text protocol: i = identity, ? = counters, + / - = periodic counters.

use crate::diagnostics::Diagnostics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Identity,
    Status,
    SetTrace(bool),
}

impl Command {
    pub fn parse(packet: &[u8]) -> Option<Self> {
        match packet.trim_ascii() {
            b"i" => Some(Self::Identity),
            b"?" => Some(Self::Status),
            b"+" => Some(Self::SetTrace(true)),
            b"-" => Some(Self::SetTrace(false)),
            _ => None,
        }
    }
}

pub struct CdcDiagnostics {
    pub trace: bool,
}

impl CdcDiagnostics {
    pub const fn new() -> Self {
        Self { trace: false }
    }

    pub fn response(&mut self, command: Command, diagnostics: &mut Diagnostics, send: impl FnOnce(&[u8]) -> bool) {
        if let Command::SetTrace(trace) = command {
            self.trace = trace;
        }

        let sent = match command {
            Command::Identity => send(b"ch32x smart-keymap sync-cdc/v1\r\n"),
            Command::Status | Command::SetTrace(_) => {
                let mut line = *b"ticks=00000000 stalled=00000000 dropped=00000000\r\n";
                hex(&mut line[6..14], diagnostics.ticks);
                hex(&mut line[23..31], diagnostics.stalled);
                hex(&mut line[40..48], diagnostics.dropped);
                send(&line)
            }
        };

        if !sent {
            diagnostics.record_drop();
        }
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
    fn parses_commands_without_mutating_protocol_or_counters() {
        for (packet, command) in [
            (b"i".as_slice(), Some(Command::Identity)),
            (b"?", Some(Command::Status)),
            (b"+\r\n", Some(Command::SetTrace(true))),
            (b"-", Some(Command::SetTrace(false))),
            (b"arbitrary", None),
        ] {
            assert_eq!(Command::parse(packet), command);
        }
    }

    #[test]
    fn identity_describes_the_protocol_not_a_specific_board() {
        // assemble: a protocol instance and fresh counters.
        let mut protocol = CdcDiagnostics::new();
        let mut diagnostics = Diagnostics::new();

        // act and assert: send the identity response.
        protocol.response(Command::Identity, &mut diagnostics, |line| {
            assert_eq!(line, b"ch32x smart-keymap sync-cdc/v1\r\n");
            true
        });
    }

    #[test]
    fn opt_in_and_count_drops_without_retry() {
        // assemble: counters after two ticks and an unsubscribed protocol.
        let mut protocol = CdcDiagnostics::new();
        let mut diagnostics = Diagnostics::new();
        diagnostics.tick(true);
        diagnostics.tick(false);
        assert!(!protocol.trace);

        // act: opt in, but the first response fails to send.
        protocol.response(Command::SetTrace(true), &mut diagnostics, |line| {
            assert_eq!(line, b"ticks=00000002 stalled=00000001 dropped=00000000\r\n");
            false
        });

        // assert: the subscription is active and the next response reports the drop.
        assert!(protocol.trace);
        protocol.response(Command::Status, &mut diagnostics, |line| {
            assert_eq!(line, b"ticks=00000002 stalled=00000001 dropped=00000001\r\n");
            true
        });
        assert_eq!(diagnostics.dropped, 1);

        // An unsubscribe command also sends the counters.
        protocol.response(Command::SetTrace(false), &mut diagnostics, |line| {
            assert_eq!(line, b"ticks=00000002 stalled=00000001 dropped=00000001\r\n");
            true
        });
        assert!(!protocol.trace);
    }
}
