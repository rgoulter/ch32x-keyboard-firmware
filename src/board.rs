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

        // assert: all logical keys occur exactly once.
        assert_eq!(counts, [1; KEY_COUNT]);
        assert_eq!(unpopulated, DRIVE_COUNT * SENSE_COUNT - KEY_COUNT);
    }

    #[test]
    fn maps_drive_and_sense_pins_in_board_scan_order() {
        // The first switch is used to enter the bootloader on the included boards.
        assert_eq!(key_index(0, 0), 0);

        #[cfg(feature = "board-rev1")]
        {
            assert_eq!(key_index(1, 0), 37);
            assert_eq!(key_index(0, 1), 12);
            assert_eq!(key_index(6, 6), -1);
        }

        #[cfg(feature = "board-ansi-66")]
        {
            assert_eq!(
                KEYMAP_INDICES,
                [
                    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
                    [14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27],
                    [28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, -1],
                    [41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, -1, -1],
                    [53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, -1],
                ]
            );
        }

        #[cfg(feature = "board-ortho-75")]
        {
            assert_eq!((DRIVE_COUNT, SENSE_COUNT), (5, 15));
            for row in 0..5 {
                for col in 0..15 {
                    assert_eq!(key_index(row, col), (row * 15 + col) as i16);
                }
            }
        }

        #[cfg(feature = "board-rev2025-2")]
        {
            assert_eq!(key_index(0, 11), 11);
            assert_eq!(key_index(1, 0), 12);
            assert_eq!(key_index(3, 11), 47);
        }
    }
}
