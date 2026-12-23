# PerfTray release notes

Each released version, newest first. Each version has a tag (`v1.1.0`) and a
[GitHub release](https://github.com/biliktamas79/PerfTray/releases) with the built exe. Before you
push the tag of a new version, add its section here.

## 1.1.1 — 2026-12-23

[Release](https://github.com/biliktamas79/PerfTray/releases/tag/v1.1.1) ·
[Changes](https://github.com/biliktamas79/PerfTray/compare/v1.1.0...v1.1.1)

### Changed

- The meter on the other screens fits a taskbar at the top, left or right of the screen. On a left
  or right taskbar, it is in the middle across the bar, and `OverlayOffset` counts from the top end,
  or for a negative value from the bottom end. The history popup opens next to the bar.

## 1.1.0 — 2026-12-23

[Release](https://github.com/biliktamas79/PerfTray/releases/tag/v1.1.0) ·
[Changes](https://github.com/biliktamas79/PerfTray/compare/v1.0.0...v1.1.0)

### Added

- **Show on all screens**, a new menu item, off by default. Windows 11 shows notification area
  icons on the main taskbar only. With this item on, PerfTray puts the same meter on each other
  taskbar too. The main screen keeps its notification area icon.
- The meter on the other screens works like the tray icon: the same tooltip, the history popup on
  a click, Task Manager on a double click, and the menu on a right click.
- The meter follows its taskbar when auto-hide slides the taskbar away. It hides while a
  full-screen window covers the taskbar.
- The `OverlayOffset` registry value moves the meter on the other screens. Zero or more counts from
  the left end of the taskbar, and a negative value from the right end. For example, -90 puts the
  meter just left of the clock. See "Move the meter" in the README.
- A Release workflow. For each pushed `v*` tag, it tests and builds the exe on GitHub, attests its
  build provenance, and attaches it to the release. `gh attestation verify` checks a download.

### Changed

- The exe has a manifest that asks for Common Controls 6. The tooltip of the meters and the About
  box use the Windows 11 style. PerfTray loads Common Controls only while "Show on all screens" is on.
- The README explains why Task Manager's Performance page can show a lower CPU value than PerfTray.

### Limits

- With left-aligned taskbar icons, the meters on the other screens show only with a negative
  `OverlayOffset`, so that they do not cover the Start button.
- The meters on the other screens are not checked with a taskbar at the top, left or right of the screen.

## 1.0.0 — 2026-12-18

[Release](https://github.com/biliktamas79/PerfTray/releases/tag/v1.0.0)

The first release: a Windows 11 tray meter for **time-based** CPU usage, the value of Task
Manager's Details tab (100 − "System Idle Process").

- A tray icon in the style of Task Manager's, with system (kernel-mode) time in orange and user
  time in blue.
- A tooltip with the CPU value, its system and user parts, and the memory use.
- A history popup on a left click: the last 60 seconds, one value a second.
- A menu: Open Task Manager, Smoothing (2, 3 or 5 seconds), Start with Windows, About PerfTray, Exit.
- No admin rights and no runtime. About 3 MB of private memory.
- No power requests. The timer stops while the display is off, and the process asks for EcoQoS.
