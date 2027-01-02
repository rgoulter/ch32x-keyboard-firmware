//! Smart Keymap C ABI for a statically linked keymap.
//! The archive must provide the declared functions with the report layouts below.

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
    pub fn from_key_state(index: u16, pressed: bool) -> Self {
        Self {
            event_type: if pressed {
                KeymapInputEventType::KeymapEventPress
            } else {
                KeymapInputEventType::KeymapEventRelease
            },
            value: index,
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

// ABI verified against smart_keymap/src/lib.rs at the pinned Smart Keymap revision.
// Keep these assertions alongside any future dependency update.
const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    assert!(size_of::<KeymapInputEvent>() == 8);
    assert!(align_of::<KeymapInputEvent>() == 4);
    assert!(offset_of!(KeymapInputEvent, value) == 4);

    assert!(size_of::<KeymapHidMouseReport>() == 5);
    assert!(size_of::<KeymapHidReport>() == 23);
    assert!(offset_of!(KeymapHidReport, consumer) == 14);
    assert!(offset_of!(KeymapHidReport, mouse) == 18);
};

impl KeymapHidMouseReport {
    /// Convert to the five-byte HID mouse report, whose signed fields range from -127 to 127.
    pub fn usb_packet(self) -> [u8; crate::reports::MOUSE_LEN] {
        [
            self.pressed_buttons,
            self.x.max(-127) as u8,
            self.y.max(-127) as u8,
            self.vertical_scroll.max(-127) as u8,
            self.horizontal_scroll.max(-127) as u8,
        ]
    }
}

// C: smart_keymap.h: `void (*callback_fn)(void)`.
pub type KeymapCallbackFn = Option<unsafe extern "C" fn()>;

// Host tests do not link the RISC-V archive.
#[allow(dead_code)]
#[cfg_attr(not(test), link(name = "smart_keymap", kind = "static"))]
unsafe extern "C" {
    pub fn keymap_init();
    pub fn keymap_register_input_event(event: KeymapInputEvent);
    pub fn keymap_tick(report: *mut KeymapHidReport);
    pub fn keymap_register_callback(callback_id: u8, callback_fn: KeymapCallbackFn);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_packet_respects_descriptor_range() {
        let report = KeymapHidMouseReport {
            pressed_buttons: 1,
            x: -128,
            y: 127,
            vertical_scroll: -1,
            horizontal_scroll: -128,
        };

        assert_eq!(report.usb_packet(), [1, 129, 127, 255, 129]);
        assert_eq!(
            KeymapHidMouseReport {
                horizontal_scroll: 127,
                ..report
            }
            .usb_packet(),
            [1, 129, 127, 255, 127]
        );
    }

    #[test]
    fn maps_key_state_to_the_ffi_event() {
        for (index, pressed, event_type, value) in [(0, true, 0, 0), (47, false, 1, 47), (65535, false, 1, 65535)] {
            let event = KeymapInputEvent::from_key_state(index, pressed);
            assert_eq!((event.event_type as u32, event.value), (event_type, value));
        }
    }
}
