# Board configuration consumed by the Rust firmware.
{
  GpioPin = {
    port | String,
    pin | Number,
    ..
  },

  GpioPins = { _ | GpioPin },

  Board = {
    mcu | String,
    disable_swd | Bool | default = false,

    matrix | {
      cols | Array GpioPin,
      rows | Array GpioPin,
      key_count | Number,
      implementation | String,
      ..
    },

    keymap_index_for_key,

    led = {
      enabled | Bool | default = false,
      pin | GpioPin,
      ..
    },

    split = {
      enabled | Bool | default = false,
      ..
    },
    ..
  },
}
