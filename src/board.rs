//! Electrical-to-logical key mapping for the CH32X-48 boards.

#[cfg(all(feature = "board-rev1", feature = "board-rev2025-2"))]
compile_error!("select exactly one board");

#[cfg(not(any(feature = "board-rev1", feature = "board-rev2025-2")))]
compile_error!("select a board");

#[cfg(feature = "board-rev1")]
pub const ROW_COUNT: usize = 7;
#[cfg(feature = "board-rev1")]
pub const COL_COUNT: usize = 7;
#[cfg(feature = "board-rev2025-2")]
pub const ROW_COUNT: usize = 4;
#[cfg(feature = "board-rev2025-2")]
pub const COL_COUNT: usize = 12;
pub const KEY_COUNT: usize = 48;

/// Logical key index at each electrical row and column; -1 is unpopulated.
#[cfg(feature = "board-rev1")]
pub const KEYMAP_INDICES: [[i16; COL_COUNT]; ROW_COUNT] = [
    [0, 37, 27, 17, 7, 44, 34],
    [12, 2, 39, 29, 19, 9, 46],
    [24, 14, 4, 41, 31, 21, 11],
    [36, 26, 16, 6, 43, 33, 23],
    [1, 38, 28, 18, 8, 45, 35],
    [13, 3, 40, 30, 20, 10, 47],
    [25, 15, 5, 42, 32, 22, -1],
];

#[cfg(feature = "board-rev2025-2")]
pub const KEYMAP_INDICES: [[i16; COL_COUNT]; ROW_COUNT] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    [12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23],
    [24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35],
    [36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47],
];

/// Logical index for an active-low output and a pulled-up input.
pub fn key_index(drive_index: usize, sense_index: usize) -> i16 {
    #[cfg(feature = "board-rev1")]
    return KEYMAP_INDICES[sense_index][drive_index];
    #[cfg(feature = "board-rev2025-2")]
    return KEYMAP_INDICES[drive_index][sense_index];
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
        assert_eq!(unpopulated, ROW_COUNT * COL_COUNT - KEY_COUNT);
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
