#![no_std]
#![no_main]

mod board;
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

// Keyboard report descriptor with an LED output report, from the rev 1
// firmware (`KeyRepDesc`): 8 input bytes + 1 LED output byte.
const KEYBOARD_DESCRIPTOR: &[u8] = &[
    0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x05, 0x07, 0x19, 0xe0, 0x29, 0xe7, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95,
    0x08, 0x81, 0x02, 0x95, 0x01, 0x75, 0x08, 0x81, 0x01, 0x95, 0x03, 0x75, 0x01, 0x05, 0x08, 0x19, 0x01, 0x29, 0x03,
    0x91, 0x02, 0x95, 0x05, 0x75, 0x01, 0x91, 0x01, 0x95, 0x06, 0x75, 0x08, 0x26, 0xff, 0x00, 0x05, 0x07, 0x19, 0x00,
    0x29, 0x91, 0x81, 0x00, 0xc0,
];

// Four input bytes: buttons, X, Y, wheel (same shape as the composite demo).
const MOUSE_DESCRIPTOR: &[u8] = &[
    0x05, 1, 0x09, 2, 0xa1, 1, 0x09, 1, 0xa1, 0, 0x05, 9, 0x19, 1, 0x29, 3, 0x15, 0, 0x25, 1, 0x95, 3, 0x75, 1, 0x81,
    2, 0x95, 1, 0x75, 5, 0x81, 3, 0x05, 1, 0x09, 0x30, 0x09, 0x31, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7f, 0x75, 8, 0x95,
    3, 0x81, 6, 0xc0, 0xc0,
];

// Four input bytes (one 32-bit consumer usage), from the rev 1 firmware
// (`ConsumerRepDesc`), matching the keymap's 4-byte consumer report.
const CONSUMER_DESCRIPTOR: &[u8] = &[
    0x05, 0x0c, 0x09, 0x01, 0xa1, 0x01, 0x15, 0x00, 0x26, 0xff, 0x00, 0x19, 0x00, 0x2a, 0xff, 0x00, 0x75, 0x08, 0x95,
    0x04, 0x81, 0x00, 0xc0,
];

#[cfg(feature = "board-rev1")]
fn reclaim_swd_for_matrix() {
    // KEYBOARD_DISABLE_SWD from the rev 1 firmware: PA6/PA7 are matrix pins,
    // so release them from the debug function (PCFR1 SW_CFG = 0b100).
    hal::pac::RCC.apb2pcenr().modify(|w| w.set_afioen(true));
    hal::pac::AFIO.pcfr1().modify(|w| w.set_sw_cfg(0b100));
}

fn enter_rom_isp() -> ! {
    use hal::pac::flash::regs;
    use hal::pac::{pfic, FLASH, PFIC};
    // Same boot selection and system reset sequence as the working rev 1 firmware.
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

// Keymap bootloader callback: same reset path as the rev 1 firmware.
unsafe extern "C" fn reset_to_bootloader() {
    enter_rom_isp();
}

fn phy_config() -> hal::usbfs::Config {
    // Same PVD selection as the CH32X-48 Embassy proof. X035 PWR
    // is not yet exposed by the PAC.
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

    #[cfg(feature = "board-rev1")]
    let mut drive_pins = [
        Output::new(p.PB1, Level::High, Speed::Low),
        Output::new(p.PA6, Level::High, Speed::Low),
        Output::new(p.PA9, Level::High, Speed::Low),
        Output::new(p.PA0, Level::High, Speed::Low),
        Output::new(p.PC3, Level::High, Speed::Low),
        Output::new(p.PA10, Level::High, Speed::Low),
        Output::new(p.PA11, Level::High, Speed::Low),
    ];
    #[cfg(feature = "board-rev1")]
    let sense_pins = [
        Input::new(p.PA4, Pull::Up),
        Input::new(p.PC19, Pull::Up),
        Input::new(p.PA3, Pull::Up),
        Input::new(p.PA2, Pull::Up),
        Input::new(p.PA1, Pull::Up),
        Input::new(p.PC18, Pull::Up),
        Input::new(p.PA7, Pull::Up),
    ];
    #[cfg(feature = "board-rev1")]
    let mut board_led = Output::new(p.PA5, Level::Low, Speed::Low);

    // Rev 2025.2 has diodes facing the rows; drive rows and read columns.
    #[cfg(feature = "board-rev2025-2")]
    let mut drive_pins = [
        Output::new(p.PA8, Level::High, Speed::Low),
        Output::new(p.PA2, Level::High, Speed::Low),
        Output::new(p.PA4, Level::High, Speed::Low),
        Output::new(p.PA6, Level::High, Speed::Low),
    ];
    #[cfg(feature = "board-rev2025-2")]
    let sense_pins = [
        Input::new(p.PB11, Pull::Up),
        Input::new(p.PB10, Pull::Up),
        Input::new(p.PB9, Pull::Up),
        Input::new(p.PB8, Pull::Up),
        Input::new(p.PB7, Pull::Up),
        Input::new(p.PB6, Pull::Up),
        Input::new(p.PA23, Pull::Up),
        Input::new(p.PA22, Pull::Up),
        Input::new(p.PA20, Pull::Up),
        Input::new(p.PA19, Pull::Up),
        Input::new(p.PA18, Pull::Up),
        Input::new(p.PA17, Pull::Up),
    ];
    #[cfg(feature = "board-rev2025-2")]
    let mut board_led = Output::new(p.PB12, Level::Low, Speed::Low);

    // Holding SW1_1 at startup enters ROM ISP before USB starts.
    drive_pins[0].set_low();
    hal::delay::Delay.delay_us(10_000);
    if sense_pins[0].is_low() {
        enter_rom_isp();
    }
    drive_pins[0].set_high();

    #[cfg(feature = "board-rev1")]
    reclaim_swd_for_matrix();

    unsafe {
        // Callback first, then init: the rev 1 `keyboard_init` order.
        keymap_register_callback(KEYMAP_CALLBACK_BOOTLOADER, Some(reset_to_bootloader));
        keymap_init();
    }

    #[cfg(feature = "sync-usb-cdc")]
    const ENDPOINTS: usize = 8;
    #[cfg(not(feature = "sync-usb-cdc"))]
    const ENDPOINTS: usize = 4;
    let mut buffers = core::array::from_fn(|_| EndpointDataBuffer::<64>::default());
    let allocator = usb_device::bus::UsbBusAllocator::new(Bus::<ENDPOINTS>::new(
        p.USBFS,
        p.PC17,
        p.PC16,
        &mut buffers,
        phy_config(),
    ));
    let mut keyboard = HIDClass::new_ep_in(&allocator, KEYBOARD_DESCRIPTOR, 1);
    let mut mouse = HIDClass::new_ep_in(&allocator, MOUSE_DESCRIPTOR, 1);
    let mut consumer = HIDClass::new_ep_in(&allocator, CONSUMER_DESCRIPTOR, 1);
    #[cfg(feature = "sync-usb-cdc")]
    let mut cdc = usbd_serial::CdcAcmClass::new(&allocator, 64);
    #[cfg(feature = "sync-usb-cdc")]
    let (pid, name) = (0xcaf6, "CH32X-48 Smart Keymap + diagnostics");
    #[cfg(not(feature = "sync-usb-cdc"))]
    let (pid, name) = (0xcaf5, "CH32X-48 polled Smart Keymap");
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
                        if let Some(command) = diagnostics.command(&input[..count]) {
                            diagnostics.response(command, |bytes| cdc.write_packet(bytes).is_ok());
                        }
                    }
                }
            } else {
                diagnostics.trace = false;
            }
        }
        // Consume the keyboard SET_REPORT LED output so the host can
        // keep sending updates. The board LED remains a heartbeat.
        let _ = keyboard.pull_raw_report(&mut [0]);
        if configured {
            if state.settled() {
                if let Some(next) = pending.pop() {
                    state.current = next;
                }
            }
            if state.current.keyboard != state.acked.keyboard
                && keyboard.push_raw_input(&state.current.keyboard).is_ok()
            {
                state.acknowledge_keyboard(state.current.keyboard);
            }
            if (state.current.mouse != state.acked.mouse || state.current.mouse[1..] != [0; 3])
                && mouse.push_raw_input(&state.current.mouse).is_ok()
            {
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
            keymap_register_input_event(KeymapInputEvent::from_key_state(index as u32, pressed));
        });
        // Match the tested branch: preserve short edges while writes are
        // busy, and stop pulling keymap reports if the bounded queue fills.
        #[cfg(feature = "sync-usb-cdc")]
        diagnostics.tick(pending.full());
        if !pending.full() {
            unsafe { keymap_tick(&mut report) };
            if configured {
                let m = report.mouse;
                pending.push(UsbPackets {
                    keyboard: report.keyboard,
                    consumer: report.consumer,
                    mouse: [m.pressed_buttons, m.x as u8, m.y as u8, m.vertical_scroll as u8],
                });
            }
        }
        heartbeat += 1;
        if heartbeat == 1000 {
            board_led.toggle();
            #[cfg(feature = "sync-usb-cdc")]
            if diagnostics.trace {
                diagnostics.response(diagnostics::Command::Status, |bytes| cdc.write_packet(bytes).is_ok());
            }
            heartbeat = 0;
        }
    }
}
