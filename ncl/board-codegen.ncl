# Generate the Rust matrix and GPIO initialization from Smart Keymap's Board contract.
let C = import "keyboard/contracts.ncl" in
let pin_name = fun { port, pin, .. } => "P%{port}%{std.to_string pin}" in

{
  board | C.Board,

  # Put the electrical matrix in scanning order (drive pin first).
  drive_rows =
    board.matrix.implementation
    |> match {
      "col_to_row" => true,
      "row_to_col" => false,
      other => std.fail_with "Unsupported matrix implementation: %{other}",
    },

  drive_pins = if drive_rows then board.matrix.rows else board.matrix.cols,
  sense_pins = if drive_rows then board.matrix.cols else board.matrix.rows,

  pin_names = std.array.map pin_name (drive_pins @ sense_pins @ (if board.led.enabled then [board.led.pin] else [])),

  key_indices =
    drive_pins
    |> std.array.map_with_index (fun drive_index _ =>
      sense_pins
      |> std.array.map_with_index (fun sense_index _ =>
        board.keymap_index_for_key {
          row_index = if drive_rows then drive_index else sense_index,
          column_index = if drive_rows then sense_index else drive_index,
        }
        |> match {
          'NoKey => -1,
          'Key index => index,
        }
      )
    ),

  populated_key_indices = key_indices |> std.array.flat_map (std.array.filter (fun i => i != -1)),

  # Keep validation independently inspectable and reject invalid boards before rendering.
  checks = {
    supported_transport = !board.split.enabled,
    nonempty_matrix =
      board.matrix.key_count > 0
      && board.matrix.key_count <= 32768
      && std.array.length drive_pins != 0
      && std.array.length sense_pins != 0,
    no_reserved_pins = !(std.array.any (fun pin => pin == "PC16" || pin == "PC17") pin_names),
    unique_pins = std.array.all (fun name => std.array.length (std.array.filter (fun p => p == name) pin_names) == 1) pin_names,
    exact_key_coverage =
      std.array.length populated_key_indices == board.matrix.key_count
      && std.array.all (fun index => std.array.length (std.array.filter (fun i => i == index) populated_key_indices) == 1) (std.array.range 0 board.matrix.key_count),
  },

  validation =
    if !checks.supported_transport then
      std.fail_with "Split matrix transport is not supported by this firmware"
    else if !checks.nonempty_matrix then
      std.fail_with "Board must have a nonempty matrix and key count representable by i16 indices"
    else if !checks.no_reserved_pins then
      std.fail_with "PC16 and PC17 are reserved for USB"
    else if !checks.unique_pins then
      std.fail_with "Board assigns a GPIO pin more than once"
    else if !checks.exact_key_coverage then
      std.fail_with "Board must map every logical key index exactly once"
    else
      null,

  board_rs =
    let matrix_rs =
      key_indices
      |> std.array.map (fun row =>
        "[%{row |> std.array.map std.to_string |> std.string.join ", "}]"
      )
      |> std.string.join ",\n"
    in
    let outputs =
      drive_pins
      |> std.array.map (fun pin => "Output::new($p.%{pin_name pin}, Level::High, Speed::Low)")
      |> std.string.join ",\n"
    in
    let inputs =
      sense_pins
      |> std.array.map (fun pin => "Input::new($p.%{pin_name pin}, Pull::Up)")
      |> std.string.join ",\n"
    in
    let led_rs =
      if board.led.enabled then
        "Some(Output::new($p.%{pin_name board.led.pin}, Level::Low, Speed::Low))"
      else
        "None::<Output<'_>>"
    in
    std.seq
      validation
      (m%"
      // Generated from the Smart Keymap board definition.
      pub const KEY_COUNT: usize = %{std.to_string board.matrix.key_count};
      pub const DRIVE_COUNT: usize = %{std.to_string (std.array.length drive_pins)};
      pub const SENSE_COUNT: usize = %{std.to_string (std.array.length sense_pins)};
      pub const DISABLE_SWD: bool = %{std.to_string board.disable_swd};
      pub const KEYMAP_INDICES: [[i16; SENSE_COUNT]; DRIVE_COUNT] = [
        %{matrix_rs}
      ];

      #[cfg(not(test))]
      macro_rules! board_pins {
          ($p:ident) => {
              ([
                  %{outputs}
              ], [
                  %{inputs}
              ], %{led_rs})
          };
      }

      #[cfg(not(test))]
      pub(crate) use board_pins;
      "%
      ),
}
