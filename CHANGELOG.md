# Changelog

All notable changes to flupmix are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/). The release workflow publishes the
section matching the pushed tag as the GitHub release notes.

## [Unreleased]

## [0.6.0] - 2026-12-07

### Changed
- The mixer adopts the current Flup Design System: round gain and send controls, aligned gain and stereo level readouts, and consistent widths across input, bus, and hardware strips. The Bar and LED meter styles remain available.
- Settings, presets, device pickers, and patchbay cards use the updated surface treatment. Dialogs keep Close visible beneath scrolling content.
- Includes the [0.5.9] changes; that version was tagged but not published.

## [0.5.9] - 2026-12-03

### Changed
- Brand alignment pass: anchor glyph logos, shared spacing scale, single radius and mode-aware hover and soft fills across controls, navigation, dialogs, presets and settings.
- Mixer and patchbay layout uses 8px card gaps; grouped counters and steppers are 32px controls, toggles render as switches and keyboard hints are 11px.
- Faders use a 32x14 crossbar, filled rail and left-hand dB ticks with a silence readout; meter cells are aligned 6x6 with independent peak markers and show the actual normalized peak (accent below 75%, warning to 90%, negative above).
- Muted and inactive sends are distinguished without opacity.

### Fixed
- X11 Shift-wheel horizontal deltas are corrected for fader fine adjustment.

## [0.5.8] - 2026-12-01

### Fixed
- The release workflow's AUR job pins its deploy action to an existing tag (v4.2.0).

## [0.5.7] - 2026-12-01

### Added
- Release workflow bumps the AUR PKGBUILDs and `.SRCINFO` after each stable release and, with an `AUR_SSH_KEY` secret, publishes them to the AUR.

## [0.5.6] - 2026-12-01

### Changed
- README hero, section headers and signal-flow diagram use the flup brand palette (teal on `#080808`, square dot wordmark, flat surfaces).
- Popups no longer cast a shadow and the connection status dot is square, per the flup brand rules.
- Virtual node names use the lowercase brand spelling (`flupmix Game`).

## [0.5.5] - 2026-11-30

### Changed
- Mixer and Patchbay are a segmented tab control beside the wordmark (Ctrl+1 and Ctrl+2 hints), with the PipeWire status as a small pill. Input and bus counters are grouped controls, and LED meter segments have rounded corners.

## [0.5.4] - 2026-11-30

### Changed
- Interface, icon and README art follow the flup brand: near-black surfaces, teal accent, Geist and Geist Mono (replacing IBM Plex Sans and Lilex), square-dot wordmark.
- The colour palette setting is now Dark or Light; settings saved with the old Cyberdream or Mint palettes load as Dark.

## [0.5.3] - 2026-11-26

### Changed
- GitHub releases are titled with the version only (`v0.5.3`).

## [0.5.2] - 2026-11-26

### Fixed
- `install.sh` also installs PNG icons and force-refreshes the per-user icon cache, so launchers such as Vicinae show the flupmix icon.

## [0.5.1] - 2026-11-26

### Changed
- GitHub Actions split into dependent jobs with a shared setup action; release packages the CI-built binary instead of rebuilding.
- AUR PKGBUILDs for `flupmix` and `flupmix-bin` in `packaging/aur`.

## [0.5.0] - 2026-11-26

### Added
- Meter style setting: continuous bar or segmented LED ladder.

## [0.4.1] - 2026-11-26

### Changed
- Redesigned README: animated hero, real screenshots, signal-flow diagram and section headers.

## [0.4.0] - 2026-11-26

### Added
- Settings dialog (live apply, stored in `~/.config/flupmix/settings.toml`): close to tray, start minimised, launch at login, app routing on/off, meter refresh/hold/fall-off/clip level, fader wheel step/reset level/snap to 0 dB, colour palette (Cyberdream high contrast, Cyberdream, Mint), remember window size, keyboard shortcuts (Alt+1..9 mute strip, Ctrl+Shift+1..9 load preset).

## [0.3.1] - 2026-11-26

### Fixed
- Release builds now reuse the CI Rust cache (shared cache key, saved only from `main`).

## [0.3.0] - 2026-11-26

### Added
- Presets: save, load and delete named snapshots of the whole mixer (strips, levels, routing, devices, app rules) from the new Presets dialog. Stored in `~/.config/flupmix/presets/`.

### Fixed
- AppImage now ships a valid PNG `.DirIcon`.

## [0.2.0] - 2026-11-26

### Added
- Per-input send level sliders for the hardware bus and every virtual bus.
- AppImage release asset (bundles the binary; PipeWire, Wayland and GPU libraries come from the host).

### Changed
- High-contrast cyberdream colour theme.
- Input strips keep a fixed width.
- Buses section keeps its natural width and scrolls on its own instead of being clipped.

## [0.1.0] - 2026-11-26

First release.

### Added
- Mixer built on PipeWire (no JACK): a single `pw_filter` node mixes up to 16 stereo input strips into a hardware bus and up to 8 virtual buses.
- Input strips as virtual sinks or hardware capture sources, with fader (-60 to +12 dB), mute, global solo, post-fader peak meters with hold and clip indicator, and per-bus sends.
- Hardware bus that follows the system default sink or any chosen sink; virtual buses exposed to other apps as virtual microphones.
- Application routing: a catch-all strip plus per-strip assigned and blocked lists, matched by process binary or application name, with a running-apps popover.
- Patchbay tab: qpwgraph-style graph view with drag-to-link, unlink, search and scoped view.
- GPUI interface in the flup·trade palette with bundled IBM Plex Sans and Lilex fonts.
- TOML persistence in `~/.config/flupmix/config.toml`, system tray (StatusNotifierItem) with keep-running on window close.
- Desktop entry, icon and `install.sh` for per-user installation.

[Unreleased]: https://github.com/Niller2005/flupmix/compare/v0.6.0...HEAD
[0.6.0]: https://github.com/Niller2005/flupmix/compare/v0.5.8...v0.6.0
[0.5.9]: https://github.com/Niller2005/flupmix/compare/v0.5.8...v0.5.9
[0.5.8]: https://github.com/Niller2005/flupmix/compare/v0.5.7...v0.5.8
[0.5.7]: https://github.com/Niller2005/flupmix/compare/v0.5.6...v0.5.7
[0.5.6]: https://github.com/Niller2005/flupmix/compare/v0.5.5...v0.5.6
[0.5.5]: https://github.com/Niller2005/flupmix/compare/v0.5.4...v0.5.5
[0.5.4]: https://github.com/Niller2005/flupmix/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/Niller2005/flupmix/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/Niller2005/flupmix/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/Niller2005/flupmix/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/Niller2005/flupmix/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/Niller2005/flupmix/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/Niller2005/flupmix/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/Niller2005/flupmix/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/Niller2005/flupmix/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Niller2005/flupmix/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Niller2005/flupmix/releases/tag/v0.1.0
