#![no_std]
#![no_main]

mod board;
#[cfg(feature = "sync-usb-cdc")]
mod cdc_diagnostics;
mod debounce;
#[cfg(feature = "sync-usb-cdc")]
mod diagnostics;
mod reports;
mod smart_keymap;

use board::{key_index, KEY_COUNT};
use ch32_hal as hal;
use embassy_time::{Duration, Instant};
use hal::gpio::{Input, Level, Output, Pull, Speed};
use hal::usb::EndpointDataBuffer;
use hal::usbfs::polling::Bus;
use panic_halt as _;
use reports::{ReportQueue, ReportState, UsbPackets};
use smart_keymap::{
    keymap_init, keymap_register_callback, keymap_register_input_event, keymap_tick, KeymapHidMouseReport,
    KeymapHidReport, KeymapInputEvent, KEYMAP_CALLBACK_BOOTLOADER,
};
use usb_device::prelude::*;
use usbd_hid::hid_class::HIDClass;

// Eight input bytes: modifiers, reserved byte and six key usages.
// One output byte: host lock LEDs.
#[rustfmt::skip]
const KEYBOARD_DESCRIPTOR: &[u8] = &[
    0x05, 0x01,                      // Usage Page (Generic Desktop)
    0x09, 0x06,                      // Usage (Keyboard)
    0xa1, 0x01,                      // Collection (Application)

        0x05, 0x07,                  // Usage Page (Keyboard/Keypad)
        0x19, 0xe0,                  // Usage Minimum (Left Control)
        0x29, 0xe7,                  // Usage Maximum (Right GUI)
        0x15, 0x00,                  // Logical Minimum (0)
        0x25, 0x01,                  // Logical Maximum (1)
        0x75, 0x01,                  // Report Size (1)
        0x95, 0x08,                  // Report Count (8)
        0x81, 0x02,                  // Input (Data, Variable, Absolute)

        0x95, 0x01,                  // Report Count (1)
        0x75, 0x08,                  // Report Size (8)
        0x81, 0x01,                  // Input (Constant)

        0x95, 0x03,                  // Report Count (3)
        0x75, 0x01,                  // Report Size (1)
        0x05, 0x08,                  // Usage Page (LEDs)
        0x19, 0x01,                  // Usage Minimum (Num Lock)
        0x29, 0x03,                  // Usage Maximum (Scroll Lock)
        0x91, 0x02,                  // Output (Data, Variable, Absolute)

        0x95, 0x05,                  // Report Count (5)
        0x75, 0x01,                  // Report Size (1)
        0x91, 0x01,                  // Output (Constant)

        0x95, 0x06,                  // Report Count (6)
        0x75, 0x08,                  // Report Size (8)
        0x26, 0xff, 0x00,            // Logical Maximum (255)
        0x05, 0x07,                  // Usage Page (Keyboard/Keypad)
        0x19, 0x00,                  // Usage Minimum (0)
        0x29, 0x91,                  // Usage Maximum (0x91)
        0x81, 0x00,                  // Input (Data, Array, Absolute)

    0xc0,                            // End Collection
];

// Five input bytes: buttons, relative X, relative Y, vertical wheel and horizontal pan.
#[rustfmt::skip]
const MOUSE_DESCRIPTOR: &[u8] = &[
    0x05, 0x01,                      // Usage Page (Generic Desktop)
    0x09, 0x02,                      // Usage (Mouse)
    0xa1, 0x01,                      // Collection (Application)

        0x09, 0x01,                  // Usage (Pointer)
        0xa1, 0x00,                  // Collection (Physical)

            0x05, 0x09,              // Usage Page (Button)
            0x19, 0x01,              // Usage Minimum (1)
            0x29, 0x03,              // Usage Maximum (3)
            0x15, 0x00,              // Logical Minimum (0)
            0x25, 0x01,              // Logical Maximum (1)
            0x95, 0x03,              // Report Count (3)
            0x75, 0x01,              // Report Size (1)
            0x81, 0x02,              // Input (Data, Variable, Absolute)

            0x95, 0x01,              // Report Count (1)
            0x75, 0x05,              // Report Size (5)
            0x81, 0x03,              // Input (Constant, Variable, Absolute)

            0x05, 0x01,              // Usage Page (Generic Desktop)
            0x09, 0x30,              // Usage (X)
            0x09, 0x31,              // Usage (Y)
            0x09, 0x38,              // Usage (Wheel)
            0x15, 0x81,              // Logical Minimum (-127)
            0x25, 0x7f,              // Logical Maximum (127)
            0x75, 0x08,              // Report Size (8)
            0x95, 0x03,              // Report Count (3)
            0x81, 0x06,              // Input (Data, Variable, Relative)

            0x05, 0x0c,              // Usage Page (Consumer)
            0x0a, 0x38, 0x02,        // Usage (AC Pan)
            0x95, 0x01,              // Report Count (1)
            0x81, 0x06,              // Input (Data, Variable, Relative)

        0xc0,                        // End Collection

    0xc0,                            // End Collection
];

// Four 8-bit consumer usages, matching Smart Keymap's pressed consumer codes.
#[rustfmt::skip]
const CONSUMER_DESCRIPTOR: &[u8] = &[
    0x05, 0x0c,                      // Usage Page (Consumer)
    0x09, 0x01,                      // Usage (Consumer Control)
    0xa1, 0x01,                      // Collection (Application)

        0x15, 0x00,                  // Logical Minimum (0)
        0x26, 0xff, 0x00,            // Logical Maximum (255)
        0x19, 0x00,                  // Usage Minimum (0)
        0x2a, 0xff, 0x00,            // Usage Maximum (255)
        0x75, 0x08,                  // Report Size (8)
        0x95, 0x04,                  // Report Count (4)
        0x81, 0x00,                  // Input (Data, Array, Absolute)

    0xc0,                            // End Collection
];

fn reclaim_swd_for_matrix() {
    // Release the debug-interface pins for use as matrix GPIO.
    // AFIO.PCFR1.SW_CFG = 0b100 disables the debug interface.
    hal::pac::RCC.apb2pcenr().modify(|w| w.set_afioen(true));
    hal::pac::AFIO.pcfr1().modify(|w| w.set_sw_cfg(0b100));
}

fn enter_rom_isp() -> ! {
    use hal::pac::flash::regs;
    use hal::pac::{pfic, FLASH, PFIC};

    // Unlock boot mode, select the ROM ISP region, and reset the core.
    for key in [0x45670123, 0xcdef89ab] {
        FLASH.keyr().write_value(regs::Keyr(key));
    }
    for key in [0x45670123, 0xcdef89ab] {
        FLASH.boot_modekeyp().write_value(regs::BootModekeyp(key));
    }

    FLASH.statr().modify(|r| r.0 &= !(1 << 14));
    FLASH.statr().modify(|r| r.0 |= 1 << 14);
    FLASH.ctlr().modify(|r| r.0 |= 0x80);
    PFIC.cfgr().write_value(pfic::regs::Cfgr(0xbeef0080));

    loop {
        core::hint::spin_loop();
    }
}

// The C ABI callback enters the same ROM ISP path as the startup switch.
unsafe extern "C" fn reset_to_bootloader() {
    enter_rom_isp();
}

fn phy_config() -> hal::usbfs::Config {
    // Select the USB PHY and pull-up settings from the MCU supply voltage.
    // The CH32X035 PWR registers are not exposed by this PAC.
    use core::ptr::{read_volatile, write_volatile};

    hal::pac::RCC.apb1pcenr().modify(|w| w.set_pwren(true));
    let ctl = 0x4000_7000 as *mut u32;
    let status = 0x4000_7004 as *const u32;

    unsafe { write_volatile(ctl, (read_volatile(ctl) & !0x60) | 0x60) };
    hal::delay::Delay.delay_us(10);
    let usb_phy_v33 = unsafe { read_volatile(status) & 4 != 0 };
    unsafe { write_volatile(ctl, read_volatile(ctl) & !0x60) };

    hal::usbfs::Config {
        usb_phy_v33,
        udp_pue: if usb_phy_v33 { 0b11 } else { 0b10 },
    }
}

#[qingke_rt::entry]
fn main() -> ! {
    let p = hal::init(hal::Config {
        rcc: hal::rcc::Config::SYSCLK_FREQ_48MHZ_HSI,
        ..Default::default()
    });

    let (mut drive_pins, sense_pins, mut board_led) = board::board_pins!(p);

    // Holding SW1_1 at startup enters ROM ISP before USB starts.
    drive_pins[0].set_low();
    hal::delay::Delay.delay_us(10_000);
    if sense_pins[0].is_low() {
        enter_rom_isp();
    }
    drive_pins[0].set_high();

    if board::DISABLE_SWD {
        reclaim_swd_for_matrix();
    }

    unsafe {
        // Make the bootloader callback available before initializing the keymap.
        keymap_register_callback(KEYMAP_CALLBACK_BOOTLOADER, Some(reset_to_bootloader));
        keymap_init();
    }

    #[cfg(feature = "sync-usb-cdc")]
    const ENDPOINTS: usize = 8;
    #[cfg(not(feature = "sync-usb-cdc"))]
    const ENDPOINTS: usize = 4;

    static BUFFERS: static_cell::StaticCell<[EndpointDataBuffer<64>; ENDPOINTS]> = static_cell::StaticCell::new();
    let buffers = BUFFERS.init_with(|| core::array::from_fn(|_| EndpointDataBuffer::<64>::default()));
    let allocator = usb_device::bus::UsbBusAllocator::new(Bus::<ENDPOINTS>::new_with_config(
        p.USBFS,
        p.PC17,
        p.PC16,
        buffers,
        phy_config(),
    ));

    let mut keyboard = HIDClass::new_ep_in(&allocator, KEYBOARD_DESCRIPTOR, 1);
    let mut mouse = HIDClass::new_ep_in(&allocator, MOUSE_DESCRIPTOR, 1);
    let mut consumer = HIDClass::new_ep_in(&allocator, CONSUMER_DESCRIPTOR, 1);
    #[cfg(feature = "sync-usb-cdc")]
    let mut cdc = usbd_serial::CdcAcmClass::new(&allocator, 64);

    #[cfg(feature = "sync-usb-cdc")]
    let (pid, name) = (0xcaf6, "CH32X Smart Keymap + diagnostics");
    #[cfg(not(feature = "sync-usb-cdc"))]
    let (pid, name) = (0xcaf5, "CH32X polled Smart Keymap");

    let usb_builder = UsbDeviceBuilder::new(&allocator, UsbVidPid(0xc0de, pid))
        .strings(&[StringDescriptors::default().product(name)])
        .unwrap();
    #[cfg(feature = "sync-usb-cdc")]
    let usb_builder = usb_builder.composite_with_iads();
    let mut usb = usb_builder.max_packet_size_0(64).unwrap().build();

    let mut debouncer = debounce::MatrixDebouncer::new();
    let mut raw = [false; KEY_COUNT];

    let mut report = KeymapHidReport {
        keyboard: [0; 8],
        consumer: [0; 4],
        custom: [0; 6],
        mouse: KeymapHidMouseReport {
            pressed_buttons: 0,
            x: 0,
            y: 0,
            vertical_scroll: 0,
            horizontal_scroll: 0,
        },
    };
    let mut pending = ReportQueue::<16>::new();
    let mut state = ReportState::new();

    let mut deadline = Instant::now();
    let mut heartbeat = 0;
    let mut was_configured = false;

    #[cfg(feature = "sync-usb-cdc")]
    let mut diagnostics = diagnostics::Diagnostics::new();
    #[cfg(feature = "sync-usb-cdc")]
    let mut cdc_protocol = cdc_diagnostics::CdcDiagnostics::new();

    loop {
        #[cfg(feature = "sync-usb-cdc")]
        let usb_work = usb.poll(&mut [&mut keyboard, &mut mouse, &mut consumer, &mut cdc]);
        #[cfg(not(feature = "sync-usb-cdc"))]
        usb.poll(&mut [&mut keyboard, &mut mouse, &mut consumer]);

        let configured = usb.state() == UsbDeviceState::Configured;
        if was_configured && !configured {
            pending = ReportQueue::new();
            state = ReportState::new();
        }
        was_configured = configured;

        #[cfg(feature = "sync-usb-cdc")]
        {
            if configured && cdc.dtr() {
                if usb_work {
                    let mut input = [0; 64];
                    if let Ok(count) = cdc.read_packet(&mut input) {
                        if let Some(command) = cdc_diagnostics::Command::parse(&input[..count]) {
                            cdc_protocol.response(command, &mut diagnostics, |bytes| cdc.write_packet(bytes).is_ok());
                        }
                    }
                }
            } else {
                cdc_protocol.trace = false;
            }
        }

        // Consume the keyboard SET_REPORT LED output so the host can
        // keep sending updates. The board LED remains a heartbeat.
        let _ = keyboard.pull_raw_report(&mut [0]);

        if configured {
            if state.settled() {
                if let Some(next) = pending.pop() {
                    state.start(next);
                }
            }

            if state.current.keyboard != state.acked.keyboard
                && keyboard.push_raw_input(&state.current.keyboard).is_ok()
            {
                state.acknowledge_keyboard(state.current.keyboard);
            }

            if state.mouse_pending() && mouse.push_raw_input(&state.current.mouse).is_ok() {
                state.acknowledge_mouse(state.current.mouse);
            }

            if state.current.consumer != state.acked.consumer
                && consumer.push_raw_input(&state.current.consumer).is_ok()
            {
                state.acknowledge_consumer(state.current.consumer);
            }
        }

        let now = Instant::now();
        if now < deadline {
            continue;
        }
        deadline += Duration::from_millis(1);
        if deadline <= now {
            deadline = now + Duration::from_millis(1);
        }

        for (drive_index, drive) in drive_pins.iter_mut().enumerate() {
            drive.set_low();
            hal::delay::Delay.delay_us(5);
            for (sense_index, sense) in sense_pins.iter().enumerate() {
                let index = key_index(drive_index, sense_index);
                if index >= 0 {
                    raw[index as usize] = sense.is_low();
                }
            }
            drive.set_high();
        }

        debouncer.update(&raw, |index, pressed| unsafe {
            keymap_register_input_event(KeymapInputEvent::from_key_state(index as u16, pressed));
        });

        // Queue report changes while USB writes are pending; pause keymap ticks
        // when the queue is full rather than discard a report.
        #[cfg(feature = "sync-usb-cdc")]
        diagnostics.tick(pending.full());
        if !pending.full() {
            unsafe { keymap_tick(&mut report) };
            if configured {
                pending.push(UsbPackets {
                    keyboard: report.keyboard,
                    consumer: report.consumer,
                    mouse: report.mouse.usb_packet(),
                });
            }
        }

        heartbeat += 1;
        if heartbeat == 1000 {
            if let Some(led) = board_led.as_mut() {
                led.toggle();
            }

            #[cfg(feature = "sync-usb-cdc")]
            if cdc_protocol.trace {
                cdc_protocol.response(cdc_diagnostics::Command::Status, &mut diagnostics, |bytes| {
                    cdc.write_packet(bytes).is_ok()
                });
            }
            heartbeat = 0;
        }
    }
}
