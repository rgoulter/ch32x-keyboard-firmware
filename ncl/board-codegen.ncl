# Generate the Rust matrix and GPIO initialization from Smart Keymap's Board contract.
let C = import "keyboard/contracts.ncl" in
{
  board | C.Board,

  board_rs =
    let { matrix, keymap_index_for_key, disable_swd, led, split, .. } = board in
    let drive_rows =
      matrix.implementation
      |> match {
        "col_to_row" => true,
        "row_to_col" => false,
        other => std.fail_with "Unsupported matrix implementation: %{other}",
      }
    in
    let drive_pins = if drive_rows then matrix.rows else matrix.cols in
    let sense_pins = if drive_rows then matrix.cols else matrix.rows in
    let pin_name = fun { port, pin, .. } => "P%{port}%{std.to_string pin}" in
    let pin_names = std.array.map pin_name (drive_pins @ sense_pins @ (if led.enabled then [led.pin] else [])) in
    let key_indices =
      drive_pins
      |> std.array.map_with_index (fun drive_index _ =>
        sense_pins
        |> std.array.map_with_index (fun sense_index _ =>
          keymap_index_for_key {
            row_index = if drive_rows then drive_index else sense_index,
            column_index = if drive_rows then sense_index else drive_index,
          }
          |> match {
            'NoKey => -1,
            'Key index => index,
          }
        )
      )
    in
    let populated = key_indices |> std.array.flat_map (std.array.filter (fun i => i != -1)) in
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
      if led.enabled then
        "Some(Output::new($p.%{pin_name led.pin}, Level::Low, Speed::Low))"
      else
        "None::<Output<'_>>"
    in
    if split.enabled then
      std.fail_with "Split matrix transport is not supported by this firmware"
    else if matrix.key_count <= 0 || matrix.key_count > 32768 || std.array.length drive_pins == 0 || std.array.length sense_pins == 0 then
      std.fail_with "Board must have a nonempty matrix and key count representable by i16 indices"
    else if std.array.any (fun pin => pin == "PC16" || pin == "PC17") pin_names then
      std.fail_with "PC16 and PC17 are reserved for USB"
    else if !(std.array.all (fun name => std.array.length (std.array.filter (fun p => p == name) pin_names) == 1) pin_names) then
      std.fail_with "Board assigns a GPIO pin more than once"
    else if (std.array.length populated != matrix.key_count) || !(std.array.all (fun index => std.array.length (std.array.filter (fun i => i == index) populated) == 1) (std.array.range 0 matrix.key_count)) then
      std.fail_with "Board must map every logical key index exactly once"
    else
      m%"
      // Generated from the Smart Keymap board definition.
      pub const KEY_COUNT: usize = %{std.to_string matrix.key_count};
      pub const DRIVE_COUNT: usize = %{std.to_string (std.array.length drive_pins)};
      pub const SENSE_COUNT: usize = %{std.to_string (std.array.length sense_pins)};
      pub const DISABLE_SWD: bool = %{std.to_string disable_swd};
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
      "%,
}
