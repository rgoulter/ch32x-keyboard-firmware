//! Electrical-to-logical key mapping for the CH32X-48 revision 1.
pub const ROW_COUNT: usize = 7;
pub const COL_COUNT: usize = 7;
pub const KEY_COUNT: usize = 48;

/// Logical key index at each electrical row and column; -1 is unpopulated.
pub const KEYMAP_INDICES: [[i16; COL_COUNT]; ROW_COUNT] = [
    [0, 37, 27, 17, 7, 44, 34],
    [12, 2, 39, 29, 19, 9, 46],
    [24, 14, 4, 41, 31, 21, 11],
    [36, 26, 16, 6, 43, 33, 23],
    [1, 38, 28, 18, 8, 45, 35],
    [13, 3, 40, 30, 20, 10, 47],
    [25, 15, 5, 42, 32, 22, -1],
];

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

        // assert: there are 48 distinct logical keys and one empty position.
        assert_eq!(counts, [1; KEY_COUNT]);
        assert_eq!(unpopulated, 1);
    }
}
