# PerfTray

A small Windows 11 tray meter for **time-based** CPU usage: the share of time in which the logical
processors were not idle. It is written in Rust, with no crates and no admin rights, and it uses
about 3 MB of private memory.

Version 1.1.1 · Author: Tamás Bilik · License: [Apache 2.0](LICENSE) · [Release notes](CHANGELOG.md)

![The PerfTray history popup](docs/history-popup.png)

## Why

Task Manager's tray icon shows the frequency-scaled "CPU Utility" value. On a laptop that boosts
its clock, that icon can show 100% while the Details tab shows 25%. PerfTray shows the time-based
value of the Details tab: 100 − "System Idle Process".

## What it shows

- **Tray icon:** a sunken well, like Task Manager's tray icon, filled from the bottom. Orange is system (kernel-mode) time. Blue is user-mode time above it.
- **Tooltip:** `CPU 25% (system 6%, user 19%)` on line 1 and `Memory 87%` on line 2.
- **History (left click):** a popup above the icon with a stacked chart of the last 60 seconds, one value a second. A click elsewhere, Escape, or a second click on the icon closes it.
- **Menu (right click):** Open Task Manager, Smoothing (2, 3 or 5 seconds), Show on all screens, Start with Windows, About PerfTray, Exit.
- **Double click:** opens Task Manager.
- **Other screens (optional):** see [Show the meter on all screens](#show-the-meter-on-all-screens).

## Install and run

1. Build the exe. See [Build and test](#build-and-test).
2. Put `perftray.exe` in a folder that stays, for example `%LOCALAPPDATA%\Programs\PerfTray`.
3. Start it. Only one copy runs at a time.
4. To start it with Windows, right-click the icon and click **Start with Windows**.

PerfTray stores its settings under `HKCU`:

| Setting | Location |
|---|---|
| Smoothing window | `HKCU\Software\PerfTray`, value `SmoothingSeconds` (2, 3 or 5) |
| Show on all screens | `HKCU\Software\PerfTray`, value `ShowOnAllScreens` (1 = on, off by default) |
| Meter place on the other screens | `HKCU\Software\PerfTray`, value `OverlayOffset` (see [Move the meter](#move-the-meter)) |
| Start with Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value `PerfTray` |

### Keep the icon on the taskbar

Windows 11 puts a new tray icon in the overflow area.

1. Open **Settings → Personalization → Taskbar**.
2. Expand **Other system tray icons**.
3. Set the PerfTray entry to **On**. Windows can show the entry with the path of the exe or with an old tooltip.

You can also drag the icon from the overflow flyout to the taskbar.

### Show the meter on all screens

Windows 11 shows notification area icons on the main taskbar only. The taskbars of the other
screens have no notification area. To see the meter on those screens too, right-click the icon and
click **Show on all screens**.

- The main screen keeps the notification area icon.
- On each other taskbar, PerfTray puts a small window with the same meter, by default at the left end. On a taskbar at the left or right of the screen, the default is the top end.
- It works like the tray icon. The mouse over it shows the same tooltip. A click opens the history popup next to it, a double click opens Task Manager, and a right click opens the menu.
- When a taskbar slides away with auto-hide, the meter moves with it. The meter hides when it gets to the edge of the screen, and it comes back with the taskbar.
- The meter hides while a full-screen window covers its taskbar.
- PerfTray looks for new and removed taskbars once a second, for example after you connect a screen or Explorer restarts.

#### Move the meter

The `OverlayOffset` value sets where the meter is on the other taskbars, in pixels at 100% scaling.
PerfTray scales it for each screen. Zero or more counts from the left end of the taskbar, and a
negative value counts from the right end. On a taskbar at the left or right of the screen, zero or
more counts from the top end, and a negative value counts from the bottom end. The default is 12.
PerfTray reads the value once a second, so a change shows at once.

To put the meter just left of the date and time:

```powershell
Set-ItemProperty HKCU:\Software\PerfTray OverlayOffset -90 -Type DWord
```

The best value depends on the size of your clock. On a taskbar at the left or right, the same -90
puts the meter a little above the clock. Try a value, look at the taskbar, and change it. Regedit shows a negative value as a large number, for example 4294967206 for -90. To put the
meter back at the left end:

```powershell
Remove-ItemProperty HKCU:\Software\PerfTray -Name OverlayOffset
```

When **Taskbar icon alignment** is **Left**, the Start button is at the left end. Then a meter at the
left end would cover it, so the meters do not show. A negative offset puts them at the right end,
and then they show. PerfTray reads the alignment once a second, because Windows sends no
notification when it changes.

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
- With "Show on all screens", PerfTray hooks the moves of the other taskbars and the foreground changes of Explorer. The hooks send no events while the taskbars stand still. The meters and their tooltip cost about 80 KB of memory. PerfTray loads Common Controls only while the setting is on. The GDI and USER object counts stay the same when the setting goes on and off.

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

The result is one file, `target\release\perftray.exe`, of about 360 KB. It needs no runtime, only
Windows DLLs. `build.rs` embeds the app icon, the version, author and description, and a manifest
in the exe. The manifest asks for Common Controls 6, which draws the tooltip of the meters on the
other screens, and the About box, in the Windows 11 style.
The GNU toolchain has no resource compiler, so `build.rs` writes the resource object itself.

## Releases

To release:

1. Set the new version in `Cargo.toml` and in the version line at the top of this README.
2. Add a section for the version at the top of [CHANGELOG.md](CHANGELOG.md), with the heading
   `## 1.2.0 — <date>`.
3. Push a tag such as `v1.2.0`.

The **Release** workflow in `.github/workflows/release.yml` tests and builds the exe on GitHub,
attests its build provenance, and attaches it to the release. It writes the release notes from the
CHANGELOG.md section of the version, with `.github/release-notes.ps1`. When the section is missing,
the workflow stops before the build. To see the notes before you push the tag:

```powershell
.\.github\release-notes.ps1 -Version 1.2.0
```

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
| `src/overlay.rs` | The meters on the other taskbars, and the hooks that make them follow their taskbars |
| `src/overlay_layout.rs` | Where a meter goes on a taskbar. No Windows calls. |
| `src/power.rs` | EcoQoS and the display on and off notifications |
| `src/system.rs`, `src/registry.rs`, `src/settings.rs`, `src/autostart.rs` | Windows readers and the stored settings |
| `src/win32.rs` | The hand-written Win32 declarations |
| `build.rs` | The exe icon and version resource |
| `tests/cpu_usage.rs` | The tests of the CPU math |
| `tests/overlay_layout.rs` | The tests of the place of a meter on a taskbar |
| `CHANGELOG.md` | The release notes of each version |

## Limits

- Tested on Windows 11 build 26300 only.
- The dark-taskbar look is not checked on a real dark taskbar.
- GPU load and per-core bars are not included.
- With left-aligned taskbar icons, the meters on the other screens show only with a negative `OverlayOffset`.
- Left-aligned taskbar icons are not checked with a taskbar at the left or right of the screen.
