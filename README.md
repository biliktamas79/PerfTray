# PerfTray

A small Windows 11 tray meter for **time-based** CPU usage: the share of time in which the logical
processors were not idle. It is written in Rust, with no crates and no admin rights, and it uses
about 3 MB of private memory.

Version 1.0.0 · Author: Tamás Bilik · License: [Apache 2.0](LICENSE)

![The PerfTray history popup](docs/history-popup.png)

## Why

Task Manager's tray icon shows the frequency-scaled "CPU Utility" value. On a laptop that boosts
its clock, that icon can show 100% while the Details tab shows 25%. PerfTray shows the time-based
value of the Details tab: 100 − "System Idle Process".

## What it shows

- **Tray icon:** a sunken well, like Task Manager's tray icon, filled from the bottom. Orange is system (kernel-mode) time. Blue is user-mode time above it.
- **Tooltip:** `CPU 25% (system 6%, user 19%)` on line 1 and `Memory 87%` on line 2.
- **History (left click):** a popup above the icon with a stacked chart of the last 60 seconds, one value a second. A click elsewhere, Escape, or a second click on the icon closes it.
- **Menu (right click):** Open Task Manager, Smoothing (2, 3 or 5 seconds), Start with Windows, About PerfTray, Exit.
- **Double click:** opens Task Manager.

## Install and run

1. Build the exe. See [Build and test](#build-and-test).
2. Put `perftray.exe` in a folder that stays, for example `%LOCALAPPDATA%\Programs\PerfTray`.
3. Start it. Only one copy runs at a time.
4. To start it with Windows, right-click the icon and click **Start with Windows**.

PerfTray stores its settings under `HKCU`:

| Setting | Location |
|---|---|
| Smoothing window | `HKCU\Software\PerfTray`, value `SmoothingSeconds` (2, 3 or 5) |
| Start with Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value `PerfTray` |

### Keep the icon on the taskbar

Windows 11 puts a new tray icon in the overflow area.

1. Open **Settings → Personalization → Taskbar**.
2. Expand **Other system tray icons**.
3. Set the PerfTray entry to **On**. Windows can show the entry with the path of the exe or with an old tooltip.

You can also drag the icon from the overflow flyout to the taskbar.

## How it measures

Once a second, the app calls `GetSystemTimes`. Kernel time includes idle time.

```
busy%   = 100 × (1 − Δidle / (Δkernel + Δuser))      clamped to 0–100
user%   = 100 × Δuser / (Δkernel + Δuser)             clamped to 0–busy%
system% = busy% − user%
memory% = 100 × (total − available) / total           from GlobalMemoryStatusEx
```

- **Smoothing window.** Each Δ covers the smoothing window: 2, 3 or 5 seconds, 5 by default. The display still changes every second. The app always keeps the samples of the last 5 seconds, so a new window shows its value at once.
- **No time or a step back.** When no time passed since the last sample, or the counters went back, the app keeps the last value.
- **All processes.** The counters are per processor, not per process. So the value includes the processes of all users and sessions, services, the kernel, drivers, interrupts and DPCs.
- **"System" means kernel-mode time.** It is not only the "System" process.

The math is in `src/cpu_usage.rs`, which has no Windows calls. The tests are in `tests/cpu_usage.rs`.

### Compare with Task Manager

On the **Details** tab, sort by CPU and find **System Idle Process**. 100 minus its value must agree
with PerfTray within a few points at a steady load.

The `% Processor Time` counter must also agree. It does not use Task Manager. With `-si 5`, each
value covers 5 seconds, like the default smoothing window:

```powershell
typeperf "\Processor(_Total)\% Processor Time" -si 5 -sc 3
```

On Windows 11 build 26300, Task Manager's **Performance → CPU** page shows the sum of the CPU time of
all processes instead. That value is lower when processes start and stop often. A process that ends
between two samples is in no process sum, but its CPU time is in the processor times that PerfTray
reads. Interrupt and DPC time is less than 1 point. On the author's laptop:

- At a steady load, the difference was 6–8 points (64% against 72% with 8 of 16 logical processors busy).
- With 6 loops of `cmd` processes of about 50 ms each, the sum of all processes was 35–39 points
  below `% Processor Time`. Without that load, the difference was 4–5 points.

Task Manager's CPU value can also freeze. On build 26300, its Performance page showed 46% with a flat
line for at least 3 minutes, while `% Processor Time` went from 12% to 76%. Its speed, memory and
disk values still changed. If the CPU graph is a flat line, compare with `typeperf` instead.

## Idle and sleep

- The app makes no power requests. It does not call `SetThreadExecutionState`, `PowerSetRequest` or `timeBeginPeriod`, so it cannot keep the system or the display awake.
- The timer stops while the display is off, and it starts again when the display comes on.
- If the samples stop for more than 3 seconds for any reason (display off, Modern Standby, sleep), the smoothing window and the chart start again. So no value averages the time without samples.
- The timer is coalescable (1000 ms ± 100 ms), so Windows can group the wake-up with other timers.
- The process asks for EcoQoS, so Windows runs it on efficient cores at a low clock.
- The app calls Explorer only when the icon or the tooltip changes.

## Build and test

You need Rust stable with the GNU toolchain. Visual Studio is not needed.

```powershell
rustup default stable-x86_64-pc-windows-gnu
```

```powershell
cargo test
```

```powershell
cargo build --release
```

The result is one file, `target\release\perftray.exe`, of about 350 KB. It needs no runtime, only
Windows DLLs. `build.rs` embeds the app icon and the version, author and description in the exe.
The GNU toolchain has no resource compiler, so `build.rs` writes the resource object itself.

## Releases

To release, push a tag such as `v1.1.0`. The **Release** workflow in `.github/workflows/release.yml`
tests and builds the exe on GitHub, attests its build provenance, and attaches it to the release.

The exe is not code-signed, so Windows SmartScreen can show a warning at the first start. To prove
that a downloaded exe was built by this repo's workflow, use the GitHub CLI:

```powershell
gh attestation verify .\perftray.exe --repo biliktamas79/PerfTray
```

## Project layout

| File | Content |
|---|---|
| `src/cpu_usage.rs` | The CPU math and the smoothing window. No Windows calls. |
| `src/main.rs` | Start-up: DPI awareness, EcoQoS, single instance, hidden window, message loop |
| `src/app.rs` | The app state, the timer, the menu and the window procedures |
| `src/meter_pixels.rs` | The pixels of the meter, for the tray icon and the exe icon |
| `src/meter_icon.rs` | Turns the meter pixels into a tray icon handle |
| `src/history_popup.rs` | The history popup and its chart |
| `src/tray.rs` | The notification area icon |
| `src/power.rs` | EcoQoS and the display on and off notifications |
| `src/system.rs`, `src/registry.rs`, `src/settings.rs`, `src/autostart.rs` | Windows readers and the stored settings |
| `src/win32.rs` | The hand-written Win32 declarations |
| `build.rs` | The exe icon and version resource |
| `tests/cpu_usage.rs` | The tests of the CPU math |

## Limits

- Tested on Windows 11 build 26300 only.
- The dark-taskbar look is not checked on a real dark taskbar.
- GPU load and per-core bars are not included.
