let board_codegen = import "../ncl/board-codegen.ncl" in
let gpio = (import "../ncl/keyboard/gpio.ncl").gpio_pins in
let codegen_for = fun definition => board_codegen & { board = definition } in

{
  fixture_board = {
    mcu = "ch32x035c8t6",
    matrix = {
      rows = [gpio.A0, gpio.A1],
      cols = [gpio.B0, gpio.B1, gpio.B2],
      key_count = 5,
      implementation = "col_to_row",
    },
    keymap_index_for_key = fun { row_index, column_index } =>
      let index = row_index * 3 + column_index in
      if index == 5 then 'NoKey else 'Key index,
    # A disabled LED does not reserve its pin.
    led = { enabled = false, pin = gpio.C16 },
  },

  fixtures = {
    rows_driven = codegen_for fixture_board,
    cols_driven = codegen_for (fixture_board & { matrix.implementation | force = "row_to_col" }),
    with_led = codegen_for (fixture_board & { led.enabled | force = true }),
    duplicate_pin =
      codegen_for (
        fixture_board
        & {
          led = { enabled | force = true, pin | force = gpio.A0 },
        }
      ),
    duplicate_key =
      codegen_for (
        fixture_board
        & {
          keymap_index_for_key | force = fun { row_index, column_index } =>
            if row_index == 1 && column_index == 2 then 'NoKey else 'Key 0,
        }
      ),
    out_of_range_key =
      codegen_for (
        fixture_board
        & {
          keymap_index_for_key | force = fun { row_index, column_index } =>
            let index = row_index * 3 + column_index in
            if index == 5 then 'NoKey else if index == 4 then 'Key 5 else 'Key index,
        }
      ),
    missing_key = codegen_for (fixture_board & { matrix.key_count | force = 6 }),
    empty_matrix = codegen_for (fixture_board & { matrix.rows | force = [] }),
    split_board = codegen_for (fixture_board & { split.enabled = true }),
  },

  checks = {
    row_drive_order =
      fixtures.rows_driven.drive_pins == fixture_board.matrix.rows
      && fixtures.rows_driven.sense_pins == fixture_board.matrix.cols,
    col_drive_order =
      fixtures.cols_driven.drive_pins == fixture_board.matrix.cols
      && fixtures.cols_driven.sense_pins == fixture_board.matrix.rows,
    row_key_order = fixtures.rows_driven.key_indices == [[0, 1, 2], [3, 4, -1]],
    col_key_order = fixtures.cols_driven.key_indices == [[0, 3], [1, 4], [2, -1]],
    populated_indices = fixtures.cols_driven.populated_key_indices == [0, 3, 1, 4, 2],
    disabled_led = fixtures.rows_driven.pin_names == ["PA0", "PA1", "PB0", "PB1", "PB2"],
    valid =
      fixtures.rows_driven.checks == {
        supported_transport = true,
        nonempty_matrix = true,
        no_reserved_pins = true,
        unique_pins = true,
        exact_key_coverage = true,
      },
    reserved_led = !fixtures.with_led.checks.no_reserved_pins,
    rejects_duplicate_pin = !fixtures.duplicate_pin.checks.unique_pins,
    rejects_duplicate_key = !fixtures.duplicate_key.checks.exact_key_coverage,
    rejects_out_of_range_key = !fixtures.out_of_range_key.checks.exact_key_coverage,
    rejects_missing_key = !fixtures.missing_key.checks.exact_key_coverage,
    rejects_empty_matrix = !fixtures.empty_matrix.checks.nonempty_matrix,
    rejects_split_board = !fixtures.split_board.checks.supported_transport,
  },

  evaluated_checks =
    checks
    |> std.record.map (fun name passed => passed || std.fail_with "Failed board codegen assertion: %{name}"),
}
