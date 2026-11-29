# Changelog

All notable changes are listed here. The project follows
[Semantic Versioning](https://semver.org).

## Unreleased

### Added

- `omalogi info` and `omalogi dpi` work with a mouse that has no onboard profiles, tested
  on an MX Master 4 over Bluetooth (046d:b042). Such a mouse keeps its settings on the
  computer. With no mouse with onboard profiles connected, Omalogi asks each other
  Logitech HID++ device, with reads only, whether it is a mouse (`DeviceTypeAndName`,
  0x0005) with an adjustable DPI (0x2201) and no onboard profiles (0x8100). `info` then
  shows its model, firmware, DPI, sensor range and battery (`UnifiedBattery`, 0x1004), and
  `--json info` marks it with `"onboard_profiles": false`; `dpi` reads and sets the
  sensor's DPI. Every other command says the mouse has no onboard profiles. The overlay
  and the daemon do not open it and behave as before.
- Logitech devices over Bluetooth are found. They declare the long HID++ report alone, on
  usage page 0xFF43, and short requests are sent in long reports. The udev rule gives the
  user access to the MX Master 4 over Bluetooth.

### Fixed

- `omalogi verify` left the mouse on the default DPI stage of the profile in use, not on
  the stage picked with the DPI buttons. The test loads profiles, and a mouse loading a
  profile goes to that profile's default stage. Profile memory was always put back byte
  for byte; the stage in use is live state next to it. The self-test now reads it first
  (`getCurrentDpiIndex`, function 0x0B of onboard profiles) and puts it back last
  (`setCurrentDpiIndex`, 0x0C), checking what the mouse then reports. A mouse without
  those two functions is left on the default stage, with a note in the report.

## [0.3.9] - 2026-11-27

### Security

- rustls 0.23.46 (from 0.23.44), for GHSA-2mjx-qc3c-rqvc: TLS 1.3 handshake messages
  were accepted at the wrong encryption level. The transcript stayed authenticated, so a
  network attacker could not alter a handshake. Omalogi only uses TLS to download mouse
  pictures (`omalogi picture`).
- Release archives come with build provenance. `gh attestation verify
  omalogi-x86_64-unknown-linux-gnu.tar.gz -R elberacasa/omalogi` checks that the release
  workflow built the archive from the tagged commit, which a `.sha256` published next to
  it cannot show. Releases are also immutable: once published, their tag and archives
  cannot be replaced.

### Added

- Mice Omalogi does not list are opened when they say they can be. With no listed mouse
  connected, each other Logitech HID++ device is asked, with reads only, whether it is a
  mouse (`DeviceTypeAndName`, 0x0005) with onboard profiles (0x8100) in a layout Omalogi
  reads; receivers are never asked, and keyboards, headsets and anything else are left
  alone. A mouse that passes takes the name it reports, is shown as **Unlisted** in the
  overlay, and is edited only after the user accepts, like any untested mouse; `state`
  and `omalogi check` report `listed`. Through a receiver this needs nothing more. A
  wired one is usually not readable, since the udev rule grants access to listed models
  only; Omalogi then names it, gives the command to try it for one session, and asks for
  a report. Listed mice are found exactly as before.
- **Report a problem** on the overlay's error card, and **Report** in its footer while
  a save, undo or repair has failed. Each opens the bug report form prefilled with the
  error, the plugin's and the helper's versions, and the mouse's model, product id,
  firmware, mode and support. Never the unit ID, the device path or profile memory.
  Cards with their own fix (install the helper, allow access, plug in the mouse,
  repair the profile list) keep that one action.
- The Logitech G502 Lightspeed is verified on real hardware (firmware MPM 17.00.B0008),
  both through its LIGHTSPEED receiver (WPID 407f) and over USB (046d:c08d). Profile
  layout (1, 3) was already verified with the G502 X Lightspeed, so it needs no
  acceptance before a write (@tempest-chaoscreator, #88).
- The Logitech G502 Proteus Spectrum (046d:c332) is verified on real hardware (firmware
  U1 03.02.B0012). Profile layout (1, 2) was already verified with the G502 X, so it
  needs no acceptance before a write (@Gundrak, #99, #100).

### Changed

- Accepting an untested mouse runs `omalogi check` first, with reads only, and refuses a
  mouse that fails it: Omalogi then reads its profile memory differently from the mouse,
  and an edit could land in the wrong place. The error lists the failed checks. A damaged
  or missing profile directory does not count, since repairing it needs the acceptance.
  This holds for `omalogi accept-untested`, the overlay and `omalogi verify`.
- The overlay's accept dialog shows what the check found while you decide. When the check
  fails, **Edit it** gives way to **Report a problem**, prefilled with the failed checks.
  `omalogi serve` speaks protocol 6, with a `check` request and the `check_failed` error
  kind; older helpers keep the old dialog.

### Fixed

- `omalogi accept-untested` linked to an issue form that no longer exists. It now links
  to the Mouse report form and points to `omalogi verify`.
- On an untested mouse not accepted yet, the overlay's **Repair** and **Set up** buttons
  failed with an error the card gave no way past. The overlay now asks to accept the
  mouse, with the read check, and then repairs. The refusal names the mouse, kind
  `not_accepted`, since no `state` answered yet. `omalogi serve` also no longer saves a
  backup before refusing a write that was not accepted.
- The G502 Lightspeed picture (depot `g502_wireless`, wireless product id 407f) draws a
  line from each button to its dot. OpenLogi names those dots `g502wireless_g<N>_m1`,
  and on this mouse g<N> is the name Logitech prints, so slot 4 is G5 and slot 5 is G6,
  the opposite of the G502 X. The marker positions were checked against the factory
  bindings and Logitech's quick-start guide.
- Buttons with no dot on the picture wrap onto more rows instead of one, so they no
  longer cover the default/G-Shift switch or the untested notice.

## [0.3.8] - 2026-10-23

### Added

- `omalogi check` reads every onboard profile and says whether Omalogi reads it as the
  mouse does, writing nothing. It checks each profile's checksum and that it reads the
  same twice, that every decoded field written back through the editor reproduces the
  sector byte for byte, that each binding encodes back to its bytes and its action text
  reads back as itself, that DPI stages and the report rate are ones the mouse lists, and
  that the profile in use matches the DPI and rate the mouse runs at. It exits with
  status 1 when a check fails, and its report (`--json` too) holds no unit ID or profile
  memory, so it can be posted in an issue. Verifying a mouse starts with it.
- `omalogi verify` runs the hardware self-test from the helper: no checkout, no Python,
  no agent. It drives the overlay's own `serve` requests in process against the mouse:
  every action on every button of both layers, the refusals, DPI stages and report
  rates, names, undo, and live reloads while the profile is in use. It runs `omalogi
  check` first and writes nothing if that fails, asks before it starts, picks the first
  profile that is turned off (or `--profile N`), holds the device lock for the whole run
  so the daemon cannot switch profiles, and checks that no other sector changed before
  putting every byte back from its backup. It ends with a link to the Mouse report form,
  prefilled with the model, its id, firmware and result. The whole test also runs
  against the emulated G502 X in CI.
- The overlay's **Help verify it** runs `omalogi verify` in Omarchy's floating terminal
  when the helper has it (`omalogi serve` protocol 5), and opens the report form with
  older helpers.

### Removed

- `scripts/hardware-selftest.py`, replaced by `omalogi verify`.

## [0.3.7] - 2026-10-23

### Changed

- OpenLogi 0.8.17 (from 0.8.9), with `openlogi-core`, `openlogi-hid` and
  `openlogi-hidpp` moved together. The HID++ channel now drops the Logitech DJ reports a
  Unifying receiver sends on the same node instead of counting them as broken HID++
  replies, decodes a firmware version sent in binary instead of packed BCD, and checks
  that a DPI reply names the sensor that was asked. `omalogi info`, `dpi` and `profiles`
  read a wired G502 X exactly as 0.3.6 does.
- Building from source needs Rust 1.99 or newer (from 1.98), which OpenLogi 0.8.16
  requires. Arch ships 1.99, so the AUR package is unaffected.

### Fixed

- A mouse whose profile directory was never written can be set up. A G502 X Lightspeed
  that G HUB never configured reads its directory as erased flash (every byte `0xff`)
  and runs its factory profiles; Omalogi refused it as a damaged directory, and
  `omalogi profiles repair` could not rebuild a list with no entries, so the mouse could
  not be used at all. Omalogi now says the mouse has no directory yet, and `repair` (or
  the overlay, which offers it as Set up) sets one up from the factory profiles as
  libratbag does: each user profile a copy of its factory profile with a checksum, on
  where the factory profile is, the directory written last. Built from a wired G502 X's
  factory profiles, this reproduces that mouse's own user memory byte for byte. The
  backup taken first also saves the user sectors the setup writes, and a mouse whose
  profiles would not fit its user sectors is refused before anything is written
  (@dhofca, #69, #76).
- The G502 Lightspeed (USB 046d:c08d and wireless product id 407f) was named
  "G502 Hero Wireless", which is libratbag's name for those ids and not the
  product. The mouse reports "G502 LIGHTSPEED Wireless Gaming Mouse". The wired
  Hero stays 046d:c08b. Both Lightspeed ids remain untested. The udev rule
  already matches c08d and the LIGHTSPEED receiver c539, so it is unchanged
  (@tempest-chaoscreator, #73).
- `omalogi info` no longer stops when one firmware entity's version is not packed
  BCD. A G502 Lightspeed Softdevice reports build `0x00a9`, which openlogi-hidpp
  0.8.13 rejected, hiding the DPI and report rate and keeping the overlay from
  opening the mouse. The entity now reads as `00.00.B0169` (AprilNEA/OpenLogi#1790).
  An entity OpenLogi still cannot decode is reported as unreadable, and the rest of
  the info is read (@tempest-chaoscreator, #73, #74).
- `omalogi dpi <value>` says why a mouse running its onboard profiles refuses a live DPI
  change, and points at `omalogi profiles edit` for its DPI stages, instead of "a
  HID++2.0 feature returned an error". A G502 X answers such a change with an invalid
  argument error in onboard mode.
- The overlay keeps its theme colors under Qt 6.12, which adds a `Color` type to
  `QtQuick` that hides the shell's palette singleton of the same name. Every palette
  reference now goes through `Commons.Color`, as Omarchy asks of shell plugins.

## [0.3.6] - 2026-10-02

### Security

- The helper installer no longer installs whatever release is newest. `install.sh` pins
  one helper release and the SHA-256 of its archive in the plugin's own source, so the
  helper a user gets is the one reviewed with that plugin; the release's own `.sha256`
  file, which could change with the archive, is no longer used. Installing another
  release needs both `OMALOGI_VERSION` and `OMALOGI_SHA256`. Raised in the plugin
  marketplace's review.

### Added

- The G502 X Lightspeed's button positions are verified, so the overlay draws its picture
  with a marker on each button (@mateuspim, #57).
- A Black/White switch for the mouse picture on models with both renders, with `c` as
  its key. The choice is kept in `~/.config/omalogi/appearance.ini`, and the white files
  are downloaded and checked only once picked (@mateuspim, #58).
- The overlay follows the mouse while it is open: the profile in use and the live DPI
  track the mouse's own buttons, and Sensitivity shows the DPI on the mouse next to the
  profile's saved default. It polls a new `live` request of two short device reads,
  about 4 ms on a wired G502 X, and only while it is idle; `omalogi serve` speaks
  protocol 4 (@mateuspim, #59).

### Fixed

- Buttons are labelled with the names printed on the mouse. The overlay named them
  `G<slot + 1>`, which is wrong for six buttons of the G502 X family: the sniper button
  read G5 instead of G6, and the wheel tilts and left-edge buttons were swapped too
  (@mateuspim, #57).
- Picking a profile in the overlay's dropdown no longer stops the list following the
  editor when the profile in use changes on the mouse (@mateuspim, #59).
- A firmware-action binding now has a text form whatever bytes it is stored with, and
  writing that text back writes nothing. #50 made the binding after a firmware action's
  code opaque so it would survive a round trip, which also left every mouse that stores
  those actions with a nonzero byte -- the G502 Hero's factory slots (`90 xx ff ff`) and
  the G502 X Lightspeed's receiver profiles (`90 xx ff 00`) -- without a name, so a
  profile read from them could not be written back and the overlay could not show what
  those slots were bound to. The bytes are the mouse's and stay untouched: a slot is
  written only when its action changes (@Oreshec, #38, #60).

## [0.3.5] - 2026-09-30

### Added

- The Logitech G502 X Lightspeed through its LIGHTSPEED receiver (WPID 409f) is verified
  on real hardware, and with it profile layout (1, 3), so it needs no acceptance before a
  write. The first wireless model verified, by @mateuspim (#49, #51). The wired G502 X
  Lightspeed (c098) stays untested.

### Changed

- OpenLogi 0.8.9 (from 0.8.6). `openlogi-hidpp` and `openlogi-hid` are unchanged between
  the two, and `openlogi-core` changed only in config modules Omalogi does not use, so
  nothing in the path to the mouse moved. Reads on a G502 X are identical to 0.8.6.

### Fixed

- Turning a profile on or off no longer changes the profile in use. Changing a profile
  placed before it made the mouse report another profile while running the old one, or
  switch to a third: found on a G502 X Lightspeed by @mateuspim (#51) and reproduced on a
  wired G502 X. Omalogi now selects the profile in use again when the mouse moved it.
- A firmware-action binding keeps the byte between its code and profile. The G502 X
  Lightspeed stores its factory special actions as `90 xx ff 00`; that byte was read as
  nothing and written back as `0x00`, so writing such a slot back from text changed the
  profile memory. Those slots now have no text form and stay verbatim (@mateuspim, #50).

## [0.3.4] - 2026-09-26

### Added

- The Logitech G502 Hero (046d:c08b) is verified on real hardware, and with it profile
  layout (1, 2), so it needs no acceptance before a write. Verified and contributed by
  @Oreshec (#17, #37), the first model verified by someone other than the maintainer.

### Fixed

- The hardware self-test keeps a factory binding the text catalog cannot spell, instead
  of trying to write it back as text. Some mice store a special action with a `0xff`
  profile byte (`90 xx ff ff`), which has no text form, so the restore step could never
  match byte for byte on them. Each layer is tracked apart, and the live DPI switch and
  the profile on/off checks are skipped when a mouse's snapshot has no room for them
  (@Oreshec, #37).

### Changed

- OpenLogi 0.8.6 (from 0.8.3). Its HID++ layer no longer takes a reply that arrives
  after its request timed out as the answer to the next request; the reply is held back
  briefly and discarded. Checked on a G502 X: reads identical, full self-test passing.
  clap 4.6.7.
- Dependabot keeps OpenLogi's crates in their own group, so they are always upgraded
  together.

## [0.3.3] - 2026-09-17

### Fixed

- Omalogi says when Omarchy's shell is running an older copy of the overlay than the
  installed files, and offers to restart the shell. The shell keeps a plugin's overlay
  loaded, so until now an update silently kept the previous version running.

## [0.3.2] - 2026-09-17

### Fixed

- Install helper, Update helper and Allow access close the overlay before opening the
  installer's terminal. The overlay covers the whole screen, so the terminal opened out
  of sight and could not be reached. The installer ends by saying to open Omalogi again.
- `install.sh` no longer hangs when GitHub's download host stalls: each download gives
  up on a connection after 15 seconds and on a transfer after 5 minutes, retries, and
  says what failed.

## [0.3.1] - 2026-09-17

### Added

- **Uninstall** in the overlay's header, also on the setup screen. It asks with Omarchy's
  confirm dialog, then runs the plugin's `uninstall.sh` in the floating terminal, where
  its plan and the sudo prompt stay visible. `uninstall.sh --yes` skips its own question
  for callers that already asked.

## [0.3.0] - 2026-09-17

### Added

- `omalogi profiles repair` rebuilds a profile directory that fails its checksum from its
  own entries, with `--dry-run`. It writes only the directory, and only when the entries
  are consistent and every profile they list passes its checksum; the write is backed up
  first and verified. The overlay offers the same repair, and `omalogi serve` gains
  `repair_directory` and a `kind` on errors it can act on (protocol 3). Reported with a
  byte-level analysis by @davidichung (#16).
- Mouse reports: one issue per model, listed in #15. A "Verify it" report is assigned to
  its author as the claim on the model, `/claim` and `/unclaim` take and return a claim
  on an existing issue, and a second report for the same model is pointed at the first.
  The overlay's **Help verify it** opens the form filled in.
- `uninstall.sh` reverses the installer: it stops the daemon and removes its unit, the
  helper, the udev rule and the plugin, after showing the plan and asking. `--dry-run`
  shows the plan only. Backups, rules and the mouse's profiles are kept.
- `docs/agents/verify-my-mouse.md`: a prompt that walks an owner and their coding agent
  through claiming a model, the self-test and the pull request that marks it verified.

### Fixed

- A profile directory that fails its checksum no longer blocks everything: `backup` saves
  such sectors as read and flags them, and `restore` works past them. The error says the
  profiles may be intact and names the repair, instead of blaming a mouse that never had
  profiles written (#16).
- `install.sh` updates an older udev rule instead of keeping it: a rule in `/usr/lib` is
  only trusted while it matches the release, since older rules miss newer mice.
- The setup screen no longer shows the editor's keyboard hints.
- The hardware self-test picks its DPI cases from each sensor's supported values and
  retries a live DPI read that times out right after a profile reload.

## [0.2.0] - 2026-09-14

### Added

- Install Omalogi as a native Omarchy plugin with
  `omarchy plugin add https://github.com/elberacasa/omalogi --enable`. When its helper is
  missing, too old, or cannot open the mouse, Omalogi says what is wrong and runs the
  plugin's own `install.sh` in Omarchy's terminal; nothing is ever downloaded and piped
  to a shell. `omarchy plugin update` keeps the plugin current: `omalogi setup` no
  longer writes into a plugin added this way, and `omalogi serve` reports the helper's
  version and protocol.
- Untested mice: every wired G-series mouse libratbag lists with onboard profiles (27
  models) is found and read. Omalogi reads and edits all five onboard profile formats
  libratbag shares one layout for. Editing an untested mouse needs a one-time
  acceptance per model and layout (`omalogi accept-untested`, or the overlay), and
  every write is still backed up and verified; `omalogi serve` reports the mouse's
  `support`. The udev rule covers the new models.
- Wireless mice: 16 untested wireless G-series models are found and edited through
  LIGHTSPEED, Bolt and Unifying receivers, using OpenLogi's device layer
  (`openlogi-hid`, `openlogi-core`) for receivers, inventory and routing. A mouse on a
  cable is used first; the udev rule covers the receivers. `omalogi picture` works for
  wireless mice too.
- `docs/agents/agent-guide.md` and task prompts in `docs/agents/` so contributors can work with the coding
  agent of their choice under the same rules.

### Changed

- The README uninstall steps start with `omarchy plugin remove` and remove the udev rule
  from `/etc/udev/rules.d`, where the installer puts it.

## [0.1.0] - 2026-09-14

### Added

- `omalogi info`, `omalogi profiles` and `omalogi backup`: device, firmware, DPI and
  report rate; onboard profiles with DPI stages and button bindings; a full backup of
  profile memory. Every command supports `--json`.
- `omalogi profiles activate <N>` switches the active onboard profile and reads it back.
- `omalogi profiles edit <N>` changes DPI stages, the default and DPI-shift stages, the
  report rate and button and G-Shift bindings, with `--dry-run`. Each write is preceded
  by an automatic backup, verified by reading it back, and rolled back on a mismatch.
  `--name` names the profile.
- `omalogi profiles enable <N>` / `disable <N>` turn profiles on and off, with
  `--dry-run`. The profile in use and the last profile turned on are refused.
- `scripts/hardware-selftest.py`: a manual self-test that drives every overlay edit on a
  dedicated test profile against a real mouse and checks the memory is byte for byte
  as before.
- Omalogi's pixel mark, a wired mouse on a 16 × 16 grid, in the overlay header (its
  wheel rolls while a change is written), the bar indicator (it rolls when the profile
  changes, and its wheel is lit while a rule chose the profile) and the README.
- The G-Shift layer names the button that reaches it ("hold G5"), and says so when no
  button holds G-Shift on the profile. Disabled buttons read quieter than the rest.
- `omalogi restore <FILE>` writes profile memory back from a backup, with `--dry-run`.
- `omalogi daemon` switches profiles per app and per monitor from rules in
  `~/.config/omalogi/config.toml`, and publishes its state for the shell plugin.
- Omarchy shell plugin: a G HUB-style editor. The mouse is shown one view at a time, chosen
  with Front and Side picture tiles, with a label and line per button and a Default / G-Shift switch; actions are
  dragged from a grouped, searchable library onto buttons, or picked for the selected
  one, which also offers Use default (the mouse's factory binding), Disable and a
  shortcut recorder. Sensitivity puts the DPI levels on one draggable bar. Changes save
  themselves (about 0.3 s to take effect on the profile in use) with Undo; the session's
  first write is preceded by a backup of all profile memory. Opens on a given profile,
  view or button. Plus a bar indicator for the active profile.
- `omalogi serve`, the overlay's long-lived connection to the mouse: JSON requests on
  stdin, answers on stdout, with an undo stack.
- `omalogi dpi [VALUE]` shows the sensor's live DPI (setting it is refused by the G502 X
  while it runs onboard profiles).
- Every Omalogi process holds a device lock while talking to the mouse, and profile data
  that fails its checksum is read again and otherwise refused.
- Keyboard shortcuts can use any standard key, including punctuation, navigation keys
  and F13–F24.
- Edits and restores that change the profile in use take effect immediately: the mouse
  only loads a profile when switching to it, so Omalogi switches away and back after the
  verified write. Writes and restores report whether the change is in use now, applies
  once the profile is activated, or could not be loaded.
- `omalogi setup` installs the shell plugin built into the binary, puts the indicator on
  the bar, enables the daemon and checks device access, for the current user and without
  root. `--dry-run`, `--no-bar` and `--no-daemon`.
- udev rule granting the active session access to the G502 X's HID++ interface only.
- systemd user unit for the daemon.
- Arch Linux PKGBUILD (`packaging/aur/omalogi`).
- `omalogi picture` downloads the mouse's render and button positions once from
  assets.openlogi.org, verified by checksum and cached; the overlay shows the render
  with a badge on each button, linked to the binding table.

### Supported devices

- Logitech G502 X, wired (046d:c099), tested on real hardware.
