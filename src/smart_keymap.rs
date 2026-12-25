//! Smart Keymap C ABI for a statically linked keymap.
//! The archive must provide the declared functions with the report layouts below.
#![allow(non_snake_case, non_camel_case_types)]

pub const KEYMAP_CALLBACK_BOOTLOADER: u8 = 1;
pub const KEYMAP_HID_REPORT_KEYBOARD_LEN: usize = 8;
pub const KEYMAP_HID_REPORT_CUSTOM_LEN: usize = 6;
pub const KEYMAP_HID_REPORT_CONSUMER_LEN: usize = 4;

// C: smart_keymap.h: KeymapInputEventType (C enum: 32-bit).
#[repr(u32)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum KeymapInputEventType {
    KeymapEventPress = 0,
    KeymapEventRelease = 1,
}

// C: smart_keymap.h: KeymapInputEvent.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeymapInputEvent {
    pub event_type: KeymapInputEventType,
    pub value: u16,
}

impl KeymapInputEvent {
    pub fn from_key_state(index: u32, pressed: bool) -> Self {
        Self {
            event_type: if pressed {
                KeymapInputEventType::KeymapEventPress
            } else {
                KeymapInputEventType::KeymapEventRelease
            },
            value: index as u16,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_key_state_to_the_ffi_event() {
        for (index, pressed, event_type, value) in [
            (0, true, 0, 0),
            (47, false, 1, 47),
            (65535, false, 1, 65535),
            (65536, true, 0, 0),
        ] {
            let event = KeymapInputEvent::from_key_state(index, pressed);
            assert_eq!((event.event_type as u32, event.value), (event_type, value));
        }
    }
}

// C: smart_keymap.h: KeymapHidMouseReport.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeymapHidMouseReport {
    pub pressed_buttons: u8,
    pub x: i8,
    pub y: i8,
    pub vertical_scroll: i8,
    pub horizontal_scroll: i8,
}

// C: smart_keymap.h: KeymapHidReport.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeymapHidReport {
    pub keyboard: [u8; KEYMAP_HID_REPORT_KEYBOARD_LEN],
    pub custom: [u8; KEYMAP_HID_REPORT_CUSTOM_LEN],
    pub consumer: [u8; KEYMAP_HID_REPORT_CONSUMER_LEN],
    pub mouse: KeymapHidMouseReport,
}

// C: smart_keymap.h: `void (*callback_fn)(void)`.
pub type KeymapCallbackFn = Option<unsafe extern "C" fn()>;

// The `link` attribute is test-gated so the pure-logic tests above can run on
// the host (`rustc --edition 2021 --test smart_keymap.rs`) without the
// riscv32 prebuilt library.
#[allow(dead_code)]
#[cfg_attr(not(test), link(name = "smart_keymap", kind = "static"))]
unsafe extern "C" {
    pub fn keymap_init();
    pub fn keymap_register_input_event(event: KeymapInputEvent);
    pub fn keymap_tick(report: *mut KeymapHidReport);
    pub fn keymap_register_callback(callback_id: u8, callback_fn: KeymapCallbackFn);
}
