# Manual acceptance automation (222)

Scripts behind `docs/notes/manual-acceptance.md`.

## Usage

Headless subset (CI, no X):

```sh
make accept-ci
```

Full local run:

```sh
make accept
```

`make accept` always runs the headless subset; if `DISPLAY`, `PIGGY_PKG`,
`PIGGY_TEMPLATE` and `PIGGY_HELPERS` are present it also runs the X11 click-through
scripts, otherwise prints `[SKIP]` and exits 0.

On `piggy-vm` (222):

```sh
export DISPLAY=:0
export XAUTHORITY=$(ls /run/user/1000/.mutter-Xwaylandauth.* | head -1)
export PIGGY_ROOT=/home/z/piggy-regression-m189
export PIGGY_PKG=$PIGGY_ROOT/pkg-m149
export PIGGY_TEMPLATE=$PIGGY_ROOT/save-live-m197
export PIGGY_HELPERS=/home/z
make accept
```

Artifacts go to `$PIGGY_ROOT/manual-accept-out/` (`update.png`, `avatar*.png`, `pomodoro-resume.png`, panel log).

Defaults:

```text
PIGGY_OUT=<repo>/target/manual-accept
PIGGY_WORK_SAVE=<PIGGY_ROOT>/save-manual-accept  (or <PIGGY_OUT>/save)
PIGGY_HELPERS=                                    (required for X11)
DISPLAY=                                          (required for X11)
```

## Coverage

| Script | Covers | CI | X11 |
| --- | --- | --- |
| `notify.sh` | arbitrary quiet 12:00-12:01 / 13:00-13:01, `piggy.notify.log` quiet/sent | parser tests | yes |
| `tray.sh` | SNI tooltip, hide 1×1, show 292×416, quit | no | yes, via D-Bus menu |
| `autostart.sh` | switch on writes `.desktop`, switch off removes it | desktop-entry test | yes |
| `avatar.sh` | built-in 🐽, local crop via `PIGGY_AVATAR_TEST_PATH`, bad `.txt` rejected | crop/format tests | crop path yes; native picker manual |
| `pomodoro.sh` | 20 s work / 20 s break, restart resume, +8/+6/done 1 | state tests | yes |
| `update.sh` | start with test manifest, open update section, screenshot | core update tests | screenshot only; text/rollback manual |

## Manual-only

- Choosing a real file in the native file picker (Wayland dialog, not XTest-reachable).
- Reading the update status text and doing a real rollback with a prepared bad package.
- Physical tray icon/menu appearance if the owner wants visual confirmation; `tray.sh` verifies behavior via SNI/D-Bus and window geometry.

## Notes

- `run-all.sh` kills existing `piggy-panel` processes and rewrites `save-manual-accept`; never point `PIGGY_TEMPLATE` at the real save.
- `autostart.sh` backs up and restores `~/.config/autostart/piggy-panel.desktop`.
- `pomodoro.sh` uses accelerated test clocks; it does not touch the production timer defaults.
