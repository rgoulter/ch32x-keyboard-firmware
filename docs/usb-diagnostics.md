# USB diagnostics

The HID-only build exposes keyboard, mouse and consumer reports.
Build with the CDC interface to read diagnostic counters alongside HID:

```sh
just build-cdc BOARD KEYMAP
```

The experimental USB IDs are `c0de:caf5` for HID and `c0de:caf6` for HID with CDC.

Open the CDC serial port with DTR asserted, for example with `tio`.
Send one command per USB packet, optionally followed by a newline.

| Command | Description |
| --- | --- |
| `i` | Protocol identity |
| `?` | Scan ticks, ticks stalled by the report queue, and dropped diagnostic responses (hexadecimal) |
| `+` | Report counters every 1,000 scan ticks |
| `-` | Stop periodic reports |

Diagnostic writes do not block typing.
Periodic reports stop when DTR is cleared.

## Report queue

The report queue preserves short key edges during ordinary USB endpoint backpressure.
If a HID endpoint stops accepting reports, the shared queue can fill,
 pausing Smart Keymap ticks while matrix scans continue.
Sustained stalls may overflow the Smart Keymap input queue and lose events.
