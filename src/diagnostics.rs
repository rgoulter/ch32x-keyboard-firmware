//! Counters for scan progress and diagnostic response drops.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Diagnostics {
    pub ticks: u32,
    pub stalled: u32,
    pub dropped: u32,
}

impl Diagnostics {
    pub const fn new() -> Self {
        Self {
            ticks: 0,
            stalled: 0,
            dropped: 0,
        }
    }

    pub fn tick(&mut self, full: bool) {
        self.ticks = self.ticks.wrapping_add(1);
        self.stalled = self.stalled.wrapping_add(u32::from(full));
    }

    pub fn record_drop(&mut self) {
        self.dropped = self.dropped.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_track_scan_ticks_stalls_and_drops_independently() {
        // assemble: a fresh set of counters.
        let mut diagnostics = Diagnostics::new();

        // act: two scans, one stalled, and one dropped response.
        diagnostics.tick(true);
        diagnostics.tick(false);
        diagnostics.record_drop();

        // assert: the counts do not depend on the CDC protocol.
        assert_eq!(
            diagnostics,
            Diagnostics {
                ticks: 2,
                stalled: 1,
                dropped: 1
            }
        );
    }
}
