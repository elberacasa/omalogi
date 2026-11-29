# Hardware test log

Manual tests run on real hardware, in order. Each entry lists the device, what was
done, how it was checked independently of Omalogi, and the result. The raw device
dumps referenced here stay local (they contain the device Unit ID); the redacted
fixture in `tests/fixtures/g502x-c099.json` comes from the same dump.

Device for the 2026-09-13 entries: Logitech G502 X, wired, USB 046d:c099, firmware
U1 60.00.B0009, bootloader BL1 59.00.B0002, HID++ 4.2. Host: Arch Linux
(Omarchy 4.0.3, Hyprland 0.56.2).

The independent checker is `research/tools/probe_readonly.py`, a separate Python
implementation that only sends HID++ getters and `memoryRead`. It is pinned to
046d:c099, so entries for other mice rest on Omalogi's own read-back instead.

## 2026-09-29 — full self-test on the G502 X Lightspeed through its receiver (WPID 409f)

Device: Logitech G502 X Lightspeed, through its LIGHTSPEED receiver, WPID 409f,
firmware MPM 30.00.B0014. Onboard profile memory reports memory model 1, profile
format 3, 5 profiles and 11 buttons, so this entry is the one that moves layout (1, 3)
into `VERIFIED_LAYOUTS` and WPID 409f into the verified table. The wired G502 X
Lightspeed (046d:c098) stays untested: nothing here was checked over its cable.

| Check | Result |
|---|---|
| First `scripts/hardware-selftest.py` on profile 5, before #50 | 1976 checks passed, 1 failed: sector `0005` differed at six bytes, each `0xff` → `0x00` |
| Cause | the factory special actions are stored as `90 xx ff 00`; decoding dropped the `0xff` reserved byte and encoding wrote `0x00`. Fixed in #50 |
| `scripts/hardware-selftest.py` on profile 5, with #50 | 1466 checks passed, 0 failed, 87 s; start and end backups identical in every sector |
| Same, on profile 4 with profile 5 turned off | 1469 checks passed, 0 failed, 68 s, profile on/off checks included; start and end backups identical in every sector |
| Profile memory after each run | the test slot restored from the pre-run backup; a fresh backup byte-identical to the owner's original, all 9 saved sectors |
| Independent cross-check | none: `probe_readonly.py` only speaks 046d:c099 |

What the runs skipped, so the check count is not read as a difference in the mouse:

- default-layer slots 4 and 6–10 (DPI shift, scroll left and right, cycle profile, DPI up
  and down), whose factory bindings carry a `0xff` reserved byte (`90 xx ff 00`). They
  have no text form and stay verbatim, as on the G502 Hero. The G-Shift layer spells all
  11 slots.

Found along the way: turning on a profile placed **before** the active one moves the
mouse's current profile back by one position without loading it. Omalogi now selects
the profile in use again after such a write; see 2026-09-30 below. With profile 4 off and profile 5 active at 1600 DPI, `omalogi profiles enable 4`
made the mouse report profile 4 as active while the live DPI stayed 1600. Two presses of
the cycle-profile button then landed on profile 1 at 1000 DPI (4 → 5 → 1), so the
firmware's own current profile had moved. Turning profile 4 off and on with profile 3
active changed nothing. The first run with profile 4 off hit this in the self-test's
on/off step: 1467 checks passed, 2 failed ("profile 4 is in use", and the directory
sector left changed until the script's restore). The passing run above puts the turned-off
profile after the test profile.


Device: Logitech G502 Hero, wired, USB 046d:c08b, firmware U1 27.03.B0010, bootloader
BOT 81.00.B0002. Onboard profile memory reports memory model 1, profile format 2,
5 profiles and 11 buttons, so this entry is the one that moves layout (1, 2) in
`VERIFIED_LAYOUTS` and 046d:c08b into the verified table.

| Check | Result |
|---|---|
| `omalogi info` | U1 27.03.B0010 (active), BOT 81.00.B0002; DPI 1000, sensor range 100–25600; 125/250/500/1000 Hz; onboard mode |
| `scripts/hardware-selftest.py` on spare profile 5 (named `Omalogi Test` for the run) | 1463 checks passed, 0 failed, 54 s |
| Profile memory after the run | fresh backup byte-identical to the pre-run backup, all 12 saved sectors, 0 diffs |
| Independent cross-check | none: `probe_readonly.py` only speaks 046d:c099 |

What the run skipped, so the check count (1463 here, 1979 on the G502 X) is not read as a
difference in the mouse — the two are different hardware with different snapshots, and the
Hero's factory slots hold bindings the text catalog cannot spell:

- default-layer slots 5–10, whose factory bindings carry a `0xff` profile byte
  (`90 xx ff ff`); the G502 X stores `90 xx 00 00` and skips nothing. The G-Shift layer of
  the same profiles spells all 11 slots, so nothing is skipped there.
- the live DPI-switch check: every profile that reached it has a single DPI stage, so
  there is no other stage to switch the default to.
- the profile on/off toggle checks: all five profiles are enabled on this mouse.

The overlay leaves a slot alone unless it is edited, and so does the self-test now.

## 2026-09-13 — read path

| Check | Result |
|---|---|
| `omalogi info` firmware, DPI range, report rates | U1 60.00.B0009; 100–25600 step 50; 125/250/500/1000 Hz; matches Solaar's c099 dump |
| `omalogi backup` vs probe dump | all 9 sectors byte-identical |
| Active profile index | 1-based; confirmed by holding DPI shift (1600 → 800 DPI only on the DPI-shift profile) |
| Coexistence with OpenLogi 0.8.3 agent | 30 Omalogi commands while the agent held the device: 0 failures, backups identical |

## 2026-09-13 — profile switching (RAM only)

| Step | Result |
|---|---|
| `omalogi profiles activate 1` | probe reports profile 1 |
| `omalogi profiles activate 2` (restore) | probe reports profile 2 |
| Activate disabled profile 3 / missing profile 9 | refused with a message, nothing sent |
| Daemon: config `default_profile` 2 → 1 → 2 | switched within one poll; probe confirmed each; broken config reported, last good rules kept; clean SIGTERM exit, state file removed |

## 2026-09-13 — first onboard memory write, on a disabled profile

Procedure (profile 3 is disabled on this mouse, so it is never active):

1. Baseline: `omalogi backup`; all sectors equal the original probe dump.
2. `omalogi profiles edit 3 --rate 500 --dry-run` shows `Report rate 1000 Hz → 500 Hz`.
3. `omalogi profiles edit 3 --rate 500`: exit 0, automatic backup saved first.
4. Probe reads sector `0003` directly: report-rate byte `2` (500 Hz), CRC valid.
5. Fresh backup: only sector `0003` differs from the original, only at bytes 0, 253, 254
   (the report rate and the CRC).
6. `omalogi restore <automatic backup>`: "Restored and verified sectors 0003", with a
   backup of the pre-restore state saved first.
7. Final backup: all 9 sectors byte-identical to the original probe dump; probe reads
   sector `0003` equal to the original; active profile still 2; daemon service active.

Result: **pass**. Writes, read-back verification, automatic backups and restore work on
real hardware, and an edit changes exactly the intended bytes.

## 2026-09-13 — memory write to an enabled profile, applied by switching

Procedure (profile 1 is enabled but not active; profile 2 is active):

1. Baseline backup equals the original probe dump; live DPI 1600.
2. `omalogi profiles edit 1 --dpi 400,800,1600,3200 --default-dpi 400 --dry-run` shows
   `800 1200 [1600] 2400 3200 shift 800 → [400] 800 1600 3200 shift 800` (shift keeps
   its 800 DPI value at its new position).
3. Real write: exit 0, automatic backup saved first.
4. Probe reads sector `0001`: stages 400/800/1600/3200/unused, default index 0, shift
   index 1, CRC valid. Only sector `0001` changed (bytes 1–6, 9–12, CRC).
5. `omalogi profiles activate 1`: live DPI (probe, `getSensorDpi`) reads **400** — the
   device applies a stored profile's settings when it is selected.
6. `omalogi profiles activate 2`: live DPI back to 1600.
7. `omalogi restore <automatic backup>`: sector `0001` restored and verified; all 9
   sectors byte-identical to the original dump; profile 2 active at 1600 DPI.

Result: **pass**.

## 2026-09-13 — device lock between the CLI and the daemon

With the daemon running as a user service, a separate process held
`$XDG_RUNTIME_DIR/omalogi/device.lock` (as `profiles edit` and `restore` do) and the
active profile was switched to 1 underneath it:

| Step | Daemon state |
|---|---|
| Lock held, 7 seconds (two poll intervals) | stayed at profile 2 every second: polls skipped |
| Lock released | profile 1 within one poll |
| `omalogi profiles activate 2` | profile 2 |

Result: **pass**. The daemon does not touch the device while a memory write holds the lock.

## 2026-09-13 — udev rule

`packaging/udev/70-omalogi.rules` installed to `/usr/lib/udev/rules.d/`, rules reloaded,
hidraw change event triggered, mouse not replugged:

| Node | USB interface | Tags |
|---|---|---|
| hidraw7 | 00 (mouse input) | `:seat:` |
| hidraw8 | 01 (HID++) | `:seat:uaccess:` |

`omalogi info` opened hidraw8. Result: **pass** for matching: only the HID++ interface is
tagged. The session ACL on hidraw8 was already present from an earlier manual `setfacl`,
so access coming from the rule alone is confirmed after the next replug.

## 2026-09-13 — mouse picture and button positions

`omalogi picture` downloaded `metadata.json`, `front.png` and `side.png` for depot `g502x`
(matched on product id c099) from assets.openlogi.org in 1.4 s; each file matched the
size and SHA-256 in the host's index. A second run with `--offline` used the cache only.

The metadata names buttons `g502x_g<N>_m1`. With markers drawn on the renders, each
position was compared with the firmware's default binding for slot N−1 on this mouse:

| Id | Position on the render | Slot N−1 default |
|---|---|---|
| g1, g2, g3 | left button, right button, wheel | left, right, middle click |
| g4 | rear thumb button | back |
| g5 | front thumb button | DPI shift |
| g6 | middle thumb button | forward |
| g7, g8 | wheel tilt left, right | scroll left, scroll right |
| g9 | button below the wheel | cycle profile |
| g10, g11 | upper and lower left-edge buttons | DPI up, DPI down |

All 11 agree, so the overlay maps g*N* to slot N−1 for the G502 X only. `scroll1` and
`scroll2` mark wheel up and down, which have no slot. Result: **consistent**; a physical
press per button has not been done.

## 2026-09-13 — when written profile memory reaches the mouse

Reported problem: DPI edits made in the overlay could not be felt. The two writes had
gone to profile 2 while profile 1 was active. Tested on profile 2, watching the live
sensor DPI (`omalogi info`):

| Step | Live DPI |
|---|---|
| Profile 2 active (default stage 1600) | 1600 |
| Write default stage 2400 to profile 2 | 1600 |
| One second later | 1600 |
| `setCurrentProfile` to profile 2 again (already active) | 1600 |
| Switch to profile 1, then back to profile 2 | **2400** |

Result: the firmware loads a profile's settings only when it switches to that profile.
A write, or selecting the profile that is already active, is not enough. Profile 2 was
restored from the write's backup afterwards.

Fix: after a verified write or restore that changes the active profile, Omalogi switches
to another enabled profile and straight back (under the device lock) and reports
`takes_effect`. Verified with the release build:

| Case | Reported | Live DPI |
|---|---|---|
| Edit profile 2 while profile 1 is active | `when_activated` | 1600, unchanged |
| Edit profile 2 while it is active | `now` | 2400 immediately, profile 2 still active |
| Restore profile 2 from that backup | `now` | 1600 |

Result: **pass**. Profile 1 was active again at the end, and profile 2 was byte-identical
to its state before the tests.

## 2026-09-13 — responsiveness, live DPI and concurrent access

**Live DPI.** `setSensorDpi` (0x2201 function 3) in onboard mode returned a HID++ feature
error and the live DPI stayed unchanged, so a DPI preview without writing a profile is
not possible while the mouse runs onboard profiles.

**Latency.** Measured on the release build, profile 2, everything undone afterwards:

| Step | Before | After |
|---|---|---|
| Overlay save of the profile in use | ~1.26 s (preview, edit, full reread) | 316–325 ms via `omalogi serve` |
| First save of a session (includes the full backup) | — | 693 ms |
| Undo on the profile in use | — | 414 ms |
| Activate a profile | ~0.3 s process start | 76 ms |

Gains came from one long-lived session, building the result from the verified bytes
instead of reading the profile again, and switching profiles during a reload without
reading the directory each time.

**Concurrent access.** Two Omalogi processes talking to the mouse at the same moment are
not safe:

| Test | Result |
|---|---|
| 10 `omalogi serve` starts, each racing a CLI read | 6 took 5.5 s (a request timed out) |
| 10 starts alone, daemon polling | all ~325 ms |
| A `state` read overlapping other processes' memory reads | the directory came back with an invalid checksum |

Fix: every process holds the device lock for all of its traffic (CLI per command, the
server per request, the daemon per poll, as before), and profile data that fails its
checksum is read once more and otherwise refused, never edited or written back.

Stress test after the fix: a loop reading all profiles continuously, 10 server starts
racing CLI reads, and the full save and undo sequence at the same time.

| Check | Result |
|---|---|
| Loop reads | 40 of 40 ok, every checksum valid |
| Server starts | 10 of 10 ok (~0.92 s, waiting for the lock; no timeouts) |
| Saves and undos under load | all ok; profile 2 byte-identical afterwards |

Result: **pass**.

## Full self-test through the overlay's server

2026-09-14, G502 X (wired), firmware U1 60.00.B0009. Profile 3 was turned on with
`omalogi profiles enable 3` and named with `profiles edit 3 --name "Omalogi Test"`
(both verified by reading back), then `scripts/hardware-selftest.py` drove
`omalogi serve` exactly as the overlay does:

| Area | What was checked |
|---|---|
| Bindings | 43 actions (the catalog, 16 key combinations, `button:6`, `button:16`) rotated through all 11 buttons on both layers: every action on every slot, each read back with a label; a fresh read every 10 writes |
| Refusals | 20 bad edits (unknown actions and keys, `button:0`/`17`, slot 16, DPI 50/30000/123, six stages, a default that is not a stage, 333 Hz, long or non-ASCII names, profile 9) wrote nothing |
| Sensitivity | 1 to 5 stages from 100 to 25600 DPI, each stage as default with another as shift, all four report rates |
| Names | set, 47 characters, cleared |
| Undo | three writes undone one by one, each matching the state before it |
| In use | activation; a new default DPI and report rate live at once (`takes_effect: now`); undo live at once; the profile in use and a profile already off refused; profile 4 turned on and off |
| Restore | all profile memory byte for byte as before the test |

A first run found 10 failures, all in the script (unused DPI stages read back as `null`).
The second run: **1979 checks passed, 0 failed, in 30 s**.

| Request | Count | Median | Max |
|---|---|---|---|
| `apply` | 87 | 269 ms | 686 ms (the first, with the backup) |
| `undo` | 6 | 390 ms | 422 ms |
| `state` | 13 | 375 ms | 386 ms |
| `activate` | 4 | 66 ms | 76 ms |
| `set_enabled` | 5 | 52 ms | 578 ms |

Noted, not failures: slot 11 is refused as "not a button on this mouse", and unsorted
stages such as 1600,800 are kept in that order (the overlay always sorts them).

Result: **pass**.

## 2026-09-17: a profile directory that fails its checksum (#16)

Reproduced the damage reported in #16 and recovered from it with the release build. The
daemon was stopped for the test and started again afterwards. A scratch script, holding
the device lock, wrote sector `0000` with its entries unchanged, byte 22 set to `0x01`
and the checksum `ffff`, only after checking that the sector matched a fresh backup.

`memoryWriteEnd` answered with HID++ error `0x04`, yet the bytes were stored: a fresh
backup showed sector `0000` differing from the original at bytes 22, 253 and 254 only,
and every other sector identical. The firmware checks the checksum when a write ends
but keeps a sector that fails it, so a writer that ignores that error leaves exactly
this state, as does an interrupted write.

| Step | Result |
|---|---|
| `omalogi profiles`, `profiles edit 3 --rate 500 --dry-run` | refused, naming `omalogi profiles repair` |
| `omalogi backup` | 9 sectors saved, `0000` flagged in `invalid_checksums`, with a warning |
| `omalogi profiles repair --dry-run` | listed profiles 1–3 on, 4–5 off; nothing written |
| `omalogi profiles repair` | backup saved first; directory rewritten and verified |
| Fresh backup | all 9 sectors byte-identical to the original, none flagged |
| Damage again, `omalogi restore <original> --dry-run` | would write sector `0000` only |
| `omalogi restore <original>` | restored and verified; the pre-restore backup flags `0000` |
| `omalogi restore <pre-restore backup> --dry-run` | refused: sector `0000` was saved with an invalid checksum |
| Final backup | all 9 sectors byte-identical to the original |

Result: **pass**. The mouse ended exactly as it started, and the daemon was running again.
The overlay's Repair card was checked with the model tests only.

## 2026-09-21: OpenLogi 0.8.6

OpenLogi 0.8.6 reworks how `openlogi-hidpp` matches replies to requests: a reply that
arrives after its request timed out is now held back for up to a second and discarded,
instead of being taken as the answer to the next request with the same header. Every
read and write Omalogi makes goes through that code, so the upgrade was checked on the
G502 X before merging, with the daemon running.

| Check | Result |
|---|---|
| `backup`, `--json info`, `--json profiles` with the 0.8.3 helper and the 0.8.6 build | identical: all 9 sectors, device info and every profile |
| `scripts/hardware-selftest.py --profile 3` | 1979 checks passed, 0 failed, in 30 s; `apply` median 271 ms, as before |
| Fresh backup after the self-test | all 9 sectors byte-identical to the backup before it |

Result: **pass**.

## 2026-09-30: turning a profile on or off keeps the profile in use

Following the G502 X Lightspeed finding above, reproduced on the wired G502 X (U1
60.00.B0009) with the daemon running and no rules configured, so nothing else switched
profiles. Profile defaults: 1 at 2100 DPI, 2 at 800, 3 at 1600, so the live DPI shows
which profile the mouse is running. Profile 3 in use, profile 1 placed before it.

| Step | Before the fix | With the fix |
|---|---|---|
| `profiles activate 3` | reports 3, live 1600 | reports 3, live 1600 |
| `profiles disable 1` | reports **2**, live 1600: still running profile 3 | reports 3, live 1600 |
| `profiles enable 1` | reports **1**, live **2100**: switched to profile 1 | reports 3, live 1600 |

The G502 X and the Lightspeed move their current profile by different rules, so the fix
does not predict the rule: `set_profile_enabled` reads the current profile before and
after the directory write and, if it moved, selects the profile in use again, which the
firmware loads. The emulated device gained a switch that names the outcome, and a test
that fails without the fix.

Each run started from a backup and ended with profile 2 in use at 800 DPI and all 9
sectors byte-identical to it.

Result: **pass**.

## 2026-09-30: G502 X Lightspeed mouse picture and button positions

Device: the G502 X Lightspeed of the 2026-09-29 self-test, through its receiver.
`omalogi picture` uses depot `g502x_lightspeed`, whose metadata names buttons
`g502x-lightspeed_g<N>_m1`, with a hyphen where the depot has an underscore. With
markers drawn on the renders, each position was compared with the firmware's default
binding for slot N−1 on this mouse, and with the name Logitech's quick-start guide
prints for that button:

| Id | Position on the render | Logitech's name | Slot N−1 default |
|---|---|---|---|
| g1, g2, g3 | left button, right button, wheel | G1, G2, G3 | left, right, middle click |
| g4 | rear thumb button | G4 | back |
| g5 | front thumb button | G6 | DPI shift |
| g6 | middle thumb button | G5 | forward |
| g7, g8 | wheel tilt left, right | G10, G11 | scroll left, scroll right |
| g9 | lower button behind the wheel | G9 | cycle profile |
| g10, g11 | upper and lower left-edge buttons | G8, G7 | DPI up, DPI down |

All 11 agree, so the overlay maps g*N* to slot N−1 for the Lightspeed too. The ids are
not the names printed on the mouse, so the overlay labels each button with Logitech's
name from this table; it used to show G*N*, which named six of the G502 X family's
buttons wrongly (the sniper button read G5). `scroll1` and `scroll2` mark wheel up and down (Logitech's G12, G13), which
have no slot; the button above G9 switches the wheel mode mechanically and has no
marker.

Actions assigned through the markers took effect on the matching physical button: g4,
the rear thumb button, did DPI up and then a volume key. The edits were undone, and a
backup afterwards was byte-identical, in all 9 sectors, to the one taken before them.

Result: **consistent**.

## 2026-10-01: a firmware action keeps its bytes and gets a name, on the G502 Hero

Device: Logitech G502 Hero SE, wired, USB 046d:c08b, profile layout (1, 2), 11 buttons,
5 profiles of 256 bytes. Run by @Oreshec for #38, on the fix that follows #50: a slot's
firmware action is now named whatever bytes it is stored with, and writing that action
back writes nothing.

Read first, on the running mouse, with the daemon stopped. Every user profile except
profile 1 stores its firmware actions with the tail `ff ff`; profile 1, the one with the
owner's own bindings, stores them with `00 00`:

| Slot | Profile 1 | Profile 3 |
|---|---|---|
| 5 | `90 0b 00 00` G-Shift | `90 0b ff ff` G-Shift |
| 8 | `90 0a 00 00` cycle profile | `90 0a ff ff` cycle profile |
| 9, 10 | `90 02 00 00`, `90 01 00 00` tilt | `90 02 ff ff`, `90 01 ff ff` tilt |

What the same profile read as text, `--json profiles`:

| Slot | 0.3.5 | With the fix |
|---|---|---|
| 5, 8, 9, 10 of profile 3 | `null` | `gshift`, `profile-cycle`, `scroll-right`, `scroll-left` |
| labels | already named (`G-Shift (hold)`, ...) | unchanged |

`profiles edit 3 --button 5=gshift --button 8=profile-cycle --button 9=scroll-right
--button 10=scroll-left --dry-run` on profile 3, whose slots already hold exactly those
four actions: `the profile already has these settings; nothing was written`. On 0.3.5 the
same command is refused, because none of those four actions has a text form.

| Check | Result |
|---|---|
| `scripts/hardware-selftest.py --profile 3` on this branch | **1637 checks passed, 0 failed, 55 s** |
| Slots kept as the mouse stores them | default layer 5, 8, 9, 10 (the `ff ff` ones), noted by the run; the G-Shift layer spells all 11 |
| Every other slot | written with each action in turn, both layers, and read back |
| Each `ff ff` slot sent its own action back | 4 checks, `takes_effect` null: nothing written |
| Start and end backups of the profile's own run | identical in every sector |
| A fresh backup after the run | identical to the run's end backup |
| Independent cross-check | none: `probe_readonly.py` only speaks 046d:c099 |

The profile's name was set to "Omalogi Test" before the run, so the pre-run snapshot and
the final one differ in sector 0003 by the name and its checksum alone. A restore from the
snapshot taken before the run put all 12 sectors back byte for byte, confirmed with a
fresh backup; the daemon was restarted afterwards and the mouse was on profile 1 again.

Result: **pass**.

## 2026-10-19: setting up a profile directory that was never written

Device: Logitech G502 X Lightspeed, through its LIGHTSPEED receiver (046d:c547), WPID
409f, firmware MPM 30.00.B0014, bootloader BL1 48.00.B0014. Host: Arch Linux (Omarchy
4.0.5, Hyprland 0.56.2). The mouse had never been set up by G HUB, and the 0.3.6
helper refused it: `omalogi profiles` reported a directory checksum mismatch, and
`omalogi profiles repair` answered "it lists no profiles".

Its user memory was erased flash: sectors `0000` to `0005` every byte `0xff`. The
factory directory `0100` lists factory profiles `0101` and `0102`, both on, and the
mouse ran them. Read with the release build of this change; nothing else used the
mouse (no daemon, no ratbagd).

| Step | Result |
|---|---|
| `omalogi profiles` | refused: "the mouse has no profile directory yet, so it runs its factory profiles" |
| `omalogi backup` | 9 sectors saved; `0000` to `0005` flagged in `invalid_checksums`, all `0xff`. Unwritten user sectors read without a HID++ error |
| `omalogi profiles repair --dry-run` | profiles 1 and 2 on as copies of `0101` and `0102`, 3 to 5 off as copies of `0101`; would write `0001`–`0005`, then `0000`; nothing written |
| `omalogi profiles repair` | backup saved first; six sectors written and each verified |
| Fresh backup | no sector flagged. `0001`–`0005` equal their factory profile but for the checksum, `0000` lists sectors 1–5 with flags `1 1 0 0 0` and reserved byte `0xff`, all byte-identical to the plan. `0100`–`0102` unchanged |
| `omalogi profiles` | five profiles; profile 1 active: 1000 Hz, DPI 800/1200/1600/2400/3200, default 1600. Profile 2 the same at 500 Hz, as libratbag decodes the factory profiles |
| `omalogi profiles repair --dry-run` | refused: the directory's checksum matches, nothing to repair |
| `profiles edit 1 --rate` 500, 125, 1000 | each backed up, written, verified and in use at once (`omalogi info`) |
| `profiles edit 1 --default-dpi`, overlay | the DPI change in use at once; the overlay lists and edits the profiles |

Result: **pass**. The memory written is what the wired G502 X stores for its own factory
profiles (`tests/fixtures/g502x-c099.json`), and the mouse behaved as before until edited.
The erased state cannot be written back (a restore never writes a sector saved with an
invalid checksum), so this run cannot be repeated on the same mouse.

## 2026-10-23: `omalogi verify`, the self-test built into the helper

Device: Logitech G502 X, wired (046d:c099), firmware U1 60.00.B0009. Host: Arch Linux
(Omarchy 4.0.6, Hyprland 0.56.2). The release build of the `omalogi verify` branch, run
with `--yes` while the daemon was running; it held the device lock for the whole run.
Profiles 1 to 3 on, 4 and 5 off, profile 3 in use.

| Step | Result |
|---|---|
| A backup taken by hand before the run | 9 sectors |
| `omalogi check`, run by `verify` first | passed |
| Slot picked | profile 4, the first one turned off; turned on and named "Omalogi Test" |
| The six phases, through an in-process `serve` | **1980 checks passed, 0 failed, 32 s**; `apply` median 271 ms (88 requests), as with the script |
| Notes | slot 11 is past the 11 buttons and refused; unsorted stages read back as written |
| Sectors besides the directory and profile 4 | unchanged |
| Restore of the run's own backup, then a fresh backup | identical to it |
| A backup taken by hand after the run | identical to the one before it in all 9 sectors |
| Afterwards | profile 3 in use, profiles 4 and 5 off, `omalogi check` passes all 29 checks, daemon active |

The live DPI was the profile's default (1600) afterwards: the test switches to the test
profile and back, and a G502 X in onboard mode refuses a live DPI change, so a DPI picked
with the mouse's buttons before the run is not kept. The prompt says so.

Result: **pass**.

## 2026-10-24: G502 Lightspeed mouse picture and button positions

Device: Logitech G502 Lightspeed, through its LIGHTSPEED receiver, WPID 407f, firmware
BOT 92.00.B0008 and active MPM 17.00.B0008. Read only: `omalogi profiles --json` for the
factory bindings, and the cached OpenLogi render for depot `g502_wireless` (model id
407f only; wired c08d has no picture in the index). Nothing was written. `omalogi verify`
was not run, and the model stays untested in the device table.

The render prints G4, G5, G7, G8 and G9 on the buttons. Logitech's quick-start guide
(logitech.com/assets/65648/2/g502-lightspeed.pdf) names the same buttons: G1 left, G2
right, G3 middle, G4 back, G5 forward, G6 the sniper button, G7 DPI down, G8 DPI up, G9
battery status. It describes the wheel tilts as scroll left and scroll right and does
not print a G-number on them. The metadata marks those tilts `g10` (right of the wheel)
and `g11` (left of the wheel), so the overlay calls them G10 and G11, continuing the
printed numbers. The ids omit the depot's underscore: `g502wireless_g<N>_m1`.

Compared with the first factory profile's binding for slot N−1:

| Id | Position on the render | Logitech's name | Slot N−1 factory binding |
|---|---|---|---|
| g1, g2, g3 | left button, right button, wheel | G1, G2, G3 | left, right, middle |
| g4 | rear thumb button, printed G4 | G4 | back |
| g5 | middle thumb button, printed G5 | G5 | forward |
| g6 | sniper button, ahead of G5 | G6 | DPI shift |
| g7 | lower left-edge button, printed G7 | G7 | DPI down |
| g8 | upper left-edge button, printed G8 | G8 | DPI up |
| g9 | button below the wheel, printed G9 | G9 | no action text |
| g10 | wheel tilt, right side | G10 | scroll right |
| g11 | wheel tilt, left side | G11 | scroll left |

All 11 agree, so the overlay maps g*N* to slot N−1 for this depot too. Slot 8's factory
binding has no action text; the guide calls that button battery status, which Omalogi
does not name. No button was pressed, and no assignment was written through a marker.

Result: **consistent**. The model is not marked verified.

## 2026-10-24: G502 Lightspeed through its LIGHTSPEED receiver

Device: Logitech G502 Lightspeed, through its LIGHTSPEED receiver, slot 1, WPID 407f,
firmware BOT 92.00.B0008, MPM 17.00.B0008 (active) and Softdevice 00.00.B0169. Host:
Arch Linux (Omarchy 4.0.6, Hyprland 0.56.2). Helper `omalogi` 0.3.8, onboard mode.
Profiles 1 and 2 on, 3 to 5 off, profile 2 in use. Wired USB id c08d was not connected.

| Step | Result |
|---|---|
| `omalogi check` | 29 checks passed. Nothing written. Layout memory model 1, profile format 3, already in `VERIFIED_LAYOUTS` |
| `omalogi verify --yes` | profile 3, the first one turned off. **1810 checks passed, 0 failed, 103 s** |
| Timings | `apply` median 888 ms (88 requests, max 1267 ms); `set_enabled` median 2029 ms (6 requests) |
| Notes | slot 8 on both layers stayed as the mouse stores it; slot 11 is past the 11 buttons and was refused; unsorted stages read back as `[1600, 800, null, null, null]` |
| Restore | every sector was as it was before the test. A later `omalogi profiles` matched the listing from before the run: profile 2 in use, profiles 3 to 5 off |

The test switches to the test profile and back, so the mouse then runs the home profile's
default DPI. Profile 2's default was already the DPI the mouse was running.

Result: **pass**.

## 2026-10-24: G502 Lightspeed over USB

Same mouse as the receiver run above, now opened on its cable. Device: Logitech G502
Lightspeed, USB 046d:c08d, firmware BOT 92.00.B0008, MPM 17.00.B0008 (active) and
Softdevice 00.00.B0169. The LIGHTSPEED receiver was still plugged in; Omalogi opened the
cable. Host: Arch Linux (Omarchy 4.0.6, Hyprland 0.56.2). Helper `omalogi` 0.3.8,
onboard mode. Profiles 1 and 2 on, 3 to 5 off, profile 2 in use.

| Step | Result |
|---|---|
| `omalogi check` | 29 checks passed. Nothing written. Layout memory model 1, profile format 3, already in `VERIFIED_LAYOUTS` |
| `omalogi verify --yes` | profile 3, the first one turned off. **1810 checks passed, 0 failed, 30 s** |
| Timings | `apply` median 247 ms (88 requests, max 597 ms); `set_enabled` median 575 ms (6 requests) |
| Notes | slot 8 on both layers stayed as the mouse stores it; slot 11 is past the 11 buttons and was refused; unsorted stages read back as `[1600, 800, null, null, null]` |
| Restore | every sector was as it was before the test. A later `omalogi profiles` matched the listing from before the run: profile 2 in use, profiles 3 to 5 off |

Result: **pass**. USB 046d:c08d and receiver WPID 407f are both verified. The wired
G502 X Lightspeed (c098) is a different mouse and stays untested.

## 2026-11-25: G502 Proteus Spectrum over USB

Device: Logitech G502 Proteus Spectrum, USB 046d:c332, firmware U1 03.02.B0012 (active)
and BOT 14.00.B0007. Host: Arch Linux (Omarchy 4.5.0, Hyprland 0.56.2). Helper
`omalogi` 0.3.8, onboard mode. Profiles 1 to 3 on (3 of 3 slots), profile 1 in use,
running 2600 DPI at 1000 Hz.

| Step | Result |
|---|---|
| `omalogi check` | 19 checks passed. Nothing written. Layout memory model 1, profile format 2, already in `VERIFIED_LAYOUTS` |
| `omalogi verify --profile 3 --yes` | profile 3, since every profile is on and profile 1 is in use. **1638 checks passed, 0 failed, 54 s** |
| Timings | `apply` median 564 ms (91 requests, max 1097 ms); `set_enabled` median 71 ms (2 requests) |
| Notes | default slots 5, 8, 9 and 10 stayed as the mouse stores them; slot 11 is past the 11 buttons and was refused; unsorted stages read back as `[1600, 800, null, null, null]`; profile 3 has a single DPI stage, so the default DPI switch live check was skipped; every profile is on, so the off-profile toggle checks were skipped |
| Restore | every sector was as it was before the test. A later `omalogi check` passed all 19 checks, a fresh `omalogi backup` matched the one taken before the run sector for sector, and `omalogi profiles` still listed profiles 1 to 3 on with profile 1 in use |

Result: **pass**.

## 2026-11-27: the self-test puts the DPI stage in use back, G502 X over USB

Device: Logitech G502 X, USB 046d:c099, firmware U1 60.00.B0009 (active) and BL1
59.00.B0002. Helper `omalogi` 0.3.9 built from the `fix/verify-keeps-dpi-stage` branch,
onboard mode. Profiles 1 to 3 on, 4 and 5 off, profile 1 in use with stages 800, 1200,
2100 and 2400 DPI, default 2100.

| Step | Result |
|---|---|
| Before the fix | the mouse ran at 800 DPI, stage 1, before `omalogi verify` and at 2100 DPI, the default stage, after it, with profile memory identical |
| `getCurrentDpiIndex` (0x0B) | read 2 at 2100 DPI and 0 at 800 DPI: the stage in use, 0-based |
| `setCurrentDpiIndex` (0x0C) to 0 | accepted; the mouse then reported stage 0 and 800 DPI. Profile memory unchanged |
| `setCurrentDpiIndex` to 4, past the profile's 4 stages | refused by the mouse with `InvalidArgument`; stage and DPI unchanged |
| `omalogi verify --yes` at 800 DPI | profile 4. **1981 checks passed, 0 failed, 32 s**, one more than before: the stage check. The mouse was at 800 DPI afterwards |
| Restore | a fresh `omalogi backup` matched the one taken before the run in all 9 sectors, `omalogi check` passed all 29 checks, and profile 1 was still in use |

Result: **pass**.

## 2026-11-29: MX Master 4 over Bluetooth, a mouse without onboard profiles

Device: Logitech MX Master 4, Bluetooth 046d:b042, firmware RBM 27.03.B0019 (active) and
LD 04.00.B0000. Helper `omalogi` 0.3.9 built from the `feat/host-configured-mice` branch.
No other Logitech mouse connected. Access to the hidraw node was granted for the session
with `setfacl`, since the installed udev rule did not cover it yet.

| Step | Result |
|---|---|
| Feature table, read directly | 45 features. `DeviceTypeAndName` (0x0005) says mouse; `AdjustableDPI` (0x2201) and `UnifiedBattery` (0x1004) are present; `OnboardProfiles` (0x8100) and `ReportRate` (0x8060) are absent |
| Report descriptor | one hidraw node with the long HID++ report (0x11) alone, on usage page 0xFF43 |
| `omalogi info` before this branch | `no supported Logitech mouse found` |
| `omalogi info` | model, firmware, 1000 DPI, sensor range 200 to 8000, battery 55 %, and that settings are kept on the computer |
| `omalogi dpi 1600`, then `omalogi dpi` | the mouse reported 1600 DPI both times, and the pointer moved faster |
| `omalogi dpi 1025`, `omalogi dpi 9000` | refused before anything is sent: not values the sensor lists |
| `omalogi dpi 1000` | back to 1000 DPI |
| `omalogi profiles`, `omalogi check` | refused: the mouse has no onboard profiles |

Result: **pass**. Not tested: the same mouse through a Bolt receiver, whether the DPI
survives turning the mouse off and on, and the udev rule's Bluetooth match after a
reconnect.

## Observations

- 2026-09-16: during the in-use phase of the self-test, one `omalogi dpi` read right after
  a profile reload failed with `ETIMEDOUT` (os error 110) on the G502 X. The run stopped,
  its automatic restore put all profile memory back byte for byte (confirmed with a fresh
  backup), and the daemon logged nothing. The self-test now retries live-DPI reads twice,
  0.5 s apart, and picks its DPI cases from each sensor's own supported values; the next
  full run passed.

- 2026-09-13 20:00:34: one daemon poll failed with `ETIMEDOUT` (os error 110) from the
  hidraw write, with no other Omalogi traffic; the daemon reconnected at once. USB
  autosuspend is off for the mouse (`power/control` = `on`, never suspended). Cause
  unknown. Follow-up: a cross-process device lock around memory writes, and the daemon
  tolerates a single transient timeout.

## Not yet tested on hardware

- The rollback path after a failed verification (tested on the emulated device only).
- Unplugging the mouse during a write.
- A write started from the overlay editor (preview and rendering are tested).
- Device access through the udev rule alone, after a replug.
