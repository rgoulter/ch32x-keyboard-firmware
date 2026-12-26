//! Electrical-to-logical mapping and GPIO setup generated from the board definition.

include!(env!("BOARD_RS"));

/// Logical index for an active-low output and a pulled-up input.
pub fn key_index(drive_index: usize, sense_index: usize) -> i16 {
    KEYMAP_INDICES[drive_index][sense_index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_every_key_index_once() {
        // assemble: count each populated switch in the board matrix.
        let mut counts = [0; KEY_COUNT];
        let mut unpopulated = 0;

        // act: visit every electrical position in the matrix.
        for row in KEYMAP_INDICES {
            for index in row {
                if index == -1 {
                    unpopulated += 1;
                } else {
                    counts[index as usize] += 1;
                }
            }
        }

        // assert: all 48 logical keys occur exactly once.
        assert_eq!(counts, [1; KEY_COUNT]);
        assert_eq!(unpopulated, DRIVE_COUNT * SENSE_COUNT - KEY_COUNT);
    }

    #[test]
    fn maps_drive_and_sense_pins_in_board_scan_order() {
        // The first switch is used to enter the bootloader on both boards.
        assert_eq!(key_index(0, 0), 0);

        #[cfg(feature = "board-rev1")]
        {
            assert_eq!(key_index(1, 0), 37);
            assert_eq!(key_index(0, 1), 12);
            assert_eq!(key_index(6, 6), -1);
        }

        #[cfg(feature = "board-rev2025-2")]
        {
            assert_eq!(key_index(0, 11), 11);
            assert_eq!(key_index(1, 0), 12);
            assert_eq!(key_index(3, 11), 47);
        }
    }
}
