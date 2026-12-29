let C = import "contracts.ncl" in

{
  gpio_pins | C.GpioPins =
    let ports = ["A", "B", "C"] in
    let pins = std.array.range 0 24 in
    ports
    |> std.array.flat_map (fun port_name => std.array.map (fun pin_num =>
      { "%{port_name}%{std.to_string pin_num}" = { port = port_name, pin = pin_num } }) pins)
    |> std.array.fold_left (&) {},
}
