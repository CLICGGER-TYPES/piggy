#!/usr/bin/env bash
set -Eeuo pipefail

INCOMING=${1:?usage: exterior-stairs-acceptance.sh <extracted-ci-package-root>}
OUT=${PIGGY_EXTERIOR_STAIRS_OUT:?evidence output required}
RUN_ROOT="$RUNNER_TEMP/exterior-stairs-${GITHUB_RUN_ID:-local}"
SAVE="$RUN_ROOT/fresh-save"
SCENE=$(find "$INCOMING" -type f -path '*/libexec/piggy-scene' -print -quit)
[[ -n $SCENE && -x $SCENE ]] || { echo 'FAIL: exact CI package has no executable libexec/piggy-scene' >&2; exit 1; }
BIN_DIR=$(dirname -- "$SCENE")
mkdir -p "$OUT" "$SAVE"
[[ ! -e "$SAVE/room_layout.json" ]] || { echo 'FAIL: supposed fresh save already contains room layout' >&2; exit 1; }

export DISPLAY=:99
export XDG_RUNTIME_DIR="$RUN_ROOT/xdg/runtime" XDG_CONFIG_HOME="$RUN_ROOT/xdg/config" XDG_CACHE_HOME="$RUN_ROOT/xdg/cache"
export PIGGY_BACKEND=x11 WGPU_BACKEND=vulkan PIGGY_X=100 PIGGY_Y=100 PIGGY_SAVE_DIR="$SAVE"
unset VK_DRIVER_FILES VK_ADD_DRIVER_FILES ZED_DEVICE_ID WAYLAND_DISPLAY DBUS_SESSION_BUS_ADDRESS
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"; chmod 700 "$XDG_RUNTIME_DIR"
ICD=$(find /usr/share/vulkan/icd.d /etc/vulkan/icd.d -type f -iname '*lvp*.json' -print -quit 2>/dev/null)
[[ -n $ICD ]] || { echo 'FAIL: Mesa lavapipe ICD missing' >&2; exit 1; }
export VK_ICD_FILENAMES="$ICD"

APP_PID= OPENBOX_PID= XVFB_PID= VIDEO_PID= WIN= WIDTH= HEIGHT= X= Y=
note(){ printf '%s\n' "$*" | tee -a "$OUT/summary.txt"; }
capture(){
  local name=$1
  scrot "$OUT/$name.png"
  convert "$OUT/$name.png" -crop "${WIDTH}x${HEIGHT}+$X+$Y" +repage "$OUT/$name-game.png"
  note "capture=$name-game.png"
}
click_game(){
  local gx=$1 gy=$2 label=$3
  note "real_mouse_click=$label game=($gx,$gy) absolute=($((X+gx)),$((Y+gy)))"
  xdotool mousemove --sync "$((X+gx))" "$((Y+gy))"; sleep .4; xdotool click 1; sleep .8
}
record_start(){
  local name=$1
  note "recording=$name.mp4"
  ffmpeg -hide_banner -loglevel error -y -f x11grab -framerate 8 -video_size "${WIDTH}x${HEIGHT}" -i "$DISPLAY+$X,$Y" -c:v libx264 -preset ultrafast -crf 25 -pix_fmt yuv420p "$OUT/$name.mp4" >"$OUT/ffmpeg-$name.log" 2>&1 & VIDEO_PID=$!
  sleep .5
}
record_stop(){
  [[ -n $VIDEO_PID ]] || return 0
  kill -INT "$VIDEO_PID" 2>/dev/null || true; wait "$VIDEO_PID" 2>/dev/null || true; VIDEO_PID=
  ffmpeg -hide_banner -loglevel error -y -i "$OUT/$1.mp4" -vf 'fps=2,scale=960:-1' "$OUT/$1-frame-%02d.png" || true
}
stop_app(){
  [[ -z $APP_PID ]] || { kill "$APP_PID" 2>/dev/null || true; wait "$APP_PID" 2>/dev/null || true; }
  APP_PID=; WIN=
}
cleanup(){
  local code=$?
  [[ -z $VIDEO_PID ]] || { kill -INT "$VIDEO_PID" 2>/dev/null || true; wait "$VIDEO_PID" 2>/dev/null || true; }
  stop_app
  [[ -z $OPENBOX_PID ]] || kill "$OPENBOX_PID" 2>/dev/null || true
  [[ -z $XVFB_PID ]] || kill "$XVFB_PID" 2>/dev/null || true
  exit "$code"
}
trap cleanup EXIT

note "product_source_sha=${SOURCE_SHA:-unknown}"
note "product_ci_run=${SOURCE_RUN_ID:-unknown}"
note "package_archive_sha256=${PACKAGE_SHA256:-unknown}"
note "qa_mode=${QA_MODE:-calibrate}; runner=GitHub-hosted Ubuntu/Xvfb 1920x1080/lavapipe; xdotool real mouse; isolated empty save"
note 'visual_geometry_target=Loft 20x20 world bounds x[-5,5],z[-5,5]; Upstairs/Basement 25x15 bounds x[-6,6.5],z[-3.5,4]; outer stair landing/rail geometry must remain beyond visible grid boundary'
note 'fresh_room_layout_prelaunch=absent'
sha256sum "$SCENE" | awk '{print "scene_binary_sha256=" $1}' | tee -a "$OUT/summary.txt"
Xvfb "$DISPLAY" -screen 0 1920x1080x24 -nolisten tcp >"$OUT/xvfb.log" 2>&1 & XVFB_PID=$!
for _ in $(seq 1 80); do xdpyinfo -display "$DISPLAY" >/dev/null 2>&1 && break; sleep .1; done
xdpyinfo -display "$DISPLAY" >/dev/null
openbox >"$OUT/openbox.log" 2>&1 & OPENBOX_PID=$!; sleep .5
vulkaninfo --summary >"$OUT/vulkan.log" 2>&1; grep -Eqi 'llvmpipe|lavapipe' "$OUT/vulkan.log"

start_app(){
  (cd "$BIN_DIR" && exec ./piggy-scene --standalone) >"$OUT/app.log" 2>&1 & APP_PID=$!
  WIN=
  for _ in $(seq 1 180); do
    while read -r candidate; do
      info=$(xwininfo -id "$candidate" 2>/dev/null || true)
      [[ "$info" == *'Map State: IsViewable'* ]] || continue
      WIDTH=$(awk '/Width:/{print $2;exit}' <<<"$info"); HEIGHT=$(awk '/Height:/{print $2;exit}' <<<"$info")
      [[ $WIDTH == 1152 && $HEIGHT == 756 ]] || continue
      WIN=$candidate; break
    done < <(xdotool search --onlyvisible --pid "$APP_PID" 2>/dev/null || true)
    [[ -n $WIN ]] && break
    kill -0 "$APP_PID" 2>/dev/null || { tail -n 60 "$OUT/app.log"; return 1; }
    sleep .25
  done
  [[ -n $WIN ]] || { echo 'FAIL: no viewable 1152x756 scene window' >&2; return 1; }
  sleep 8
  info=$(xwininfo -id "$WIN")
  X=$(awk '/Absolute upper-left X:/{print $4;exit}' <<<"$info")
  Y=$(awk '/Absolute upper-left Y:/{print $4;exit}' <<<"$info")
  WIDTH=$(awk '/Width:/{print $2;exit}' <<<"$info"); HEIGHT=$(awk '/Height:/{print $2;exit}' <<<"$info")
  note "scene_window=${WIDTH}x${HEIGHT} absolute_client_origin=($X,$Y) window_id=$WIN"
}

start_app
capture 00-main-hall-default-empty
if [[ -e "$SAVE/room_layout.json" ]]; then note 'fresh_default_layout_after_launch=present'; else note 'fresh_default_layout_after_launch=absent'; fi
if [[ ${QA_MODE:-full} == hand-control ]]; then
  click_game "${HAND_APPROACH_X:-503}" "${HAND_APPROACH_Y:-455}" 'approach central door from interior carpet at (503,455)'
  sleep 5; capture 01-approach-503-455-before-s
  note 'keyboard_input=default control-pig mode (no Tab); S held six seconds after mouse approach at (503,455)'
  record_start 02-hand-control-from-503-455
  xdotool keydown s; sleep 6; xdotool keyup s
  sleep 8; capture 02-hand-control-from-503-455-after-s; record_stop 02-hand-control-from-503-455
  stop_app; start_app; capture 10-main-hall-before-510-399
  click_game 510 399 'approach central door from interior carpet at (510,399)'
  sleep 5; capture 11-approach-510-399-before-s
  note 'keyboard_input=default control-pig mode (no Tab); S held six seconds after mouse approach at (510,399)'
  record_start 12-hand-control-from-510-399
  xdotool keydown s; sleep 6; xdotool keyup s
  sleep 8; capture 12-hand-control-from-510-399-after-s; record_stop 12-hand-control-from-510-399
  note 'acceptance_scope=two independent mouse approaches from interior floor, then default hand control toward the central front door'
  exit 0
fi
if [[ ${QA_MODE:-calibrate} == calibrate ]]; then
  # Capture upstairs and its editor through the visible scene menu. The
  # basement has no room-menu entry, so calibrate it through the exterior stair.
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open visible room menu for coordinate calibration'
  capture 01-room-menu-calibration
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close room menu after calibration capture'
  for spec in "upstairs:${UPSTAIRS_MENU_X:-240}:${UPSTAIRS_MENU_Y:-185}"; do
    IFS=: read -r name mx my <<<"$spec"
    click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" "open menu to select $name"
    click_game "$mx" "$my" "select $name for grid-coordinate calibration"
    click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" "close menu in $name"
    capture "02-$name-default"
    click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" "open $name decoration grid"
    capture "03-$name-decoration-grid"
    click_game "${DONE_X:-1080}" "${DONE_Y:-515}" "close $name decoration grid"
    click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" "open menu after $name grid"
    click_game "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}" 'return to main hall for next calibration'
    click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close menu in main hall'
  done
  click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" 'open main hall decoration grid'
  capture 04-main-hall-decoration-grid
  click_game "${DONE_X:-1080}" "${DONE_Y:-515}" 'close main hall editor before basement stair calibration'
  click_game "${STAIR_DOWN_X:-653}" "${STAIR_DOWN_Y:-642}" 'trial real-mouse route down right exterior stair for basement calibration'
  sleep 8; capture 05-basement-arrival-via-stair
  click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" 'open basement decoration grid reached by exterior stair'
  capture 06-basement-decoration-grid-via-stair
  click_game "${DONE_X:-1080}" "${DONE_Y:-515}" 'close basement editor before manual-control calibration'
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open room menu to restore main hall for control calibration'
  click_game "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}" 'restore main hall for control calibration'
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close room menu before manual-control calibration'
  note 'keyboard_input=default control-pig mode; W+D held for five seconds toward the visible main-door direction'
  record_start 07-hand-control-door-direction-probe
  xdotool keydown w keydown d; sleep 5; xdotool keyup w keyup d
  sleep 8; capture 07-hand-control-after-forward-diagonal; record_stop 07-hand-control-door-direction-probe
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'restore main hall after manual-control probe'
  click_game "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}" 'select main hall after manual-control probe'
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close room menu before door calibration'
  click_game "${PORCH_X:-694}" "${PORCH_Y:-145}" 'trial visible main-door click to calibrate porch and return'
  sleep 8; capture 08-porch-arrival-via-main-door
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' \
    "$OUT/00-main-hall-default-empty-game.png" \
    "$OUT/01-room-menu-calibration-game.png" \
    "$OUT/02-upstairs-default-game.png" \
    "$OUT/03-upstairs-decoration-grid-game.png" \
    "$OUT/04-main-hall-decoration-grid-game.png" \
    "$OUT/05-basement-arrival-via-stair-game.png" \
    "$OUT/06-basement-decoration-grid-via-stair-game.png" \
    "$OUT/07-hand-control-after-forward-diagonal-game.png" \
    "$OUT/08-porch-arrival-via-main-door-game.png" \
    -tile 3x -geometry 480x300+10+24 "$OUT/calibration-overview.png"
  note 'capture=calibration-overview.png'
  note 'calibration_result=manual_review_required; no interaction acceptance claimed'
  exit 0
fi

# Coordinates below are set only after inspecting screenshots from the exact
# complete CI package. Each route records the click, arrival feedback, and a
# continuous short video. OCR is diagnostic only; screenshots/video decide.
: "${STAIR_UP_X:?pin calibrated real-mouse coordinates before final run}"
: "${STAIR_UP_Y:?pin calibrated real-mouse coordinates before final run}"
: "${STAIR_DOWN_X:?pin calibrated real-mouse coordinates before final run}"
: "${STAIR_DOWN_Y:?pin calibrated real-mouse coordinates before final run}"
: "${UP_RETURN_X:?pin calibrated upstairs return coordinates before final run}"
: "${UP_RETURN_Y:?pin calibrated upstairs return coordinates before final run}"
: "${DOWN_RETURN_X:?pin calibrated basement return coordinates before final run}"
: "${DOWN_RETURN_Y:?pin calibrated basement return coordinates before final run}"
: "${PORCH_X:?pin calibrated porch door coordinates before final run}"
: "${PORCH_Y:?pin calibrated porch door coordinates before final run}"
: "${OLD_STAIR_PLACE_X:?pin a playable mouse position over an old stair tile before final run}"
: "${OLD_STAIR_PLACE_Y:?pin a playable mouse position over an old stair tile before final run}"

if [[ ${QA_MODE:-full} != stairs ]]; then
  # Capture editor bounds for the main hall. The final visual review compares
  # outer stair geometry against the grid edge; room grid cells remain usable
  # while the stair landings/rails lie beyond those visible boundaries.
  click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" 'open main hall decoration grid'
  capture 01-main-hall-decoration-grid-boundary

  # Replace the former stair footprint with a real catalog item through visible
  # mouse controls. The saved half-metre-grid coordinate is reviewed against the
  # prior stair footprint, and the same save is reopened below.
  click_game "${LIVING_TAB_X:-387}" "${LIVING_TAB_Y:-620}" 'select living catalog tab'
  capture 02-living-catalog
  click_game "${POUF_CARD_X:-760}" "${POUF_CARD_Y:-675}" 'select pouf catalog card'
  capture 03-pouf-selected
  click_game "$OLD_STAIR_PLACE_X" "$OLD_STAIR_PLACE_Y" 'place item at former stair footprint'
  capture 04-item-at-former-stair-position
  [[ -s "$SAVE/room_layout.json" ]] || { echo 'FAIL: real mouse placement did not save room layout' >&2; exit 1; }
  EXPECTED_TILE_X=${EXPECTED_OLD_FOOTPRINT_X:-3}
  EXPECTED_TILE_Z=${EXPECTED_OLD_FOOTPRINT_Z:-15}
  jq -e --argjson x "$EXPECTED_TILE_X" --argjson z "$EXPECTED_TILE_Z" \
    '.loft | any(.[]; .kind == "pouf" and .x == $x and .z == $z)' \
    "$SAVE/room_layout.json" >/dev/null || {
      echo "FAIL: no pouf persisted at the former stair footprint tile ($EXPECTED_TILE_X,$EXPECTED_TILE_Z)" >&2
      cp "$SAVE/room_layout.json" "$OUT/room-layout-after-placement-failed.json"
      exit 1
    }
  note "PASS: real mouse placed pouf at old stair footprint grid=($EXPECTED_TILE_X,$EXPECTED_TILE_Z)"
  cp "$SAVE/room_layout.json" "$OUT/room-layout-after-placement.json"
  PLACED_HASH=$(sha256sum "$SAVE/room_layout.json" | awk '{print $1}')
  note "former_stair_layout_sha256=$PLACED_HASH"
  click_game "${DONE_X:-1080}" "${DONE_Y:-515}" 'close editor after placing old stair-position item'
else
  note 'placement_save_reopen=skipped for independent stair-route run'
fi

# Show outdoor travel between up/down tests. The screenshot is judged by its
# visible destination/scene feedback, not OCR alone.
record_start 10-main-hall-to-porch
click_game "$PORCH_X" "$PORCH_Y" 'walk out through visible front door to porch'
sleep 8; capture 11-porch-arrival; record_stop 10-main-hall-to-porch
click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open visible room menu after porch visit'
click_game "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}" 'return to main hall from porch through visible room menu'
click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close room menu in main hall'
sleep 1; capture 13-porch-return-via-room-menu

click_game "${HAND_APPROACH_X:-503}" "${HAND_APPROACH_Y:-515}" 'walk to visible floor tile just inside central front door before hand control'
sleep 5; capture 14-hand-control-at-door-threshold
note 'keyboard_input=default control-pig mode (no Tab); S held three seconds from the visible interior tile'
record_start 15-hand-control-through-central-front-door
xdotool keydown s; sleep 3; xdotool keyup s
sleep 8; capture 16-hand-control-door-destination; record_stop 15-hand-control-through-central-front-door
click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open visible room menu to restore main hall after hand-control check'
click_game "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}" 'restore main hall after hand-control check'
click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close room menu before exterior stair checks'

record_start 20-real-walk-up-exterior-stairs
click_game "$STAIR_UP_X" "$STAIR_UP_Y" 'walk up left exterior stair from main hall'
sleep 8; capture 21-upstairs-arrival; record_stop 20-real-walk-up-exterior-stairs
click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" 'open upstairs decoration grid boundary'
capture 22-upstairs-decoration-grid-boundary
click_game "${DONE_X:-1080}" "${DONE_Y:-515}" 'close upstairs editor before return'
record_start 23-real-walk-down-upstairs-return
click_game "$UP_RETURN_X" "$UP_RETURN_Y" 'walk down exterior stair from upstairs to main hall'
sleep 8; capture 24-upstairs-return-to-main-hall; record_stop 23-real-walk-down-upstairs-return

record_start 30-real-walk-down-exterior-stairs
click_game "$STAIR_DOWN_X" "$STAIR_DOWN_Y" 'walk down right exterior stair from main hall'
sleep 8; capture 31-basement-arrival; record_stop 30-real-walk-down-exterior-stairs
click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" 'open basement decoration grid boundary'
capture 32-basement-decoration-grid-boundary
click_game "${DONE_X:-1080}" "${DONE_Y:-515}" 'close basement editor before return'
record_start 33-real-walk-up-basement-return
click_game "$DOWN_RETURN_X" "$DOWN_RETURN_Y" 'walk up exterior stair from basement to main hall'
sleep 8; capture 34-basement-return-to-main-hall; record_stop 33-real-walk-up-basement-return

if [[ ${QA_MODE:-full} != stairs ]]; then
  stop_app
  start_app
  capture 40-main-hall-after-reopen
  REOPENED_HASH=$(sha256sum "$SAVE/room_layout.json" | awk '{print $1}')
  [[ "$REOPENED_HASH" == "$PLACED_HASH" ]] || { echo 'FAIL: saved layout hash changed across reopen' >&2; exit 1; }
  cp "$SAVE/room_layout.json" "$OUT/room-layout-after-reopen.json"
  note "save_reopen_hash_match=$REOPENED_HASH"
  note 'acceptance_scope=default empty main hall, visible grid boundaries (Loft/upstairs/basement), old stair position item placement/save/reopen, porch exit/return, both exterior stair routes and both returns'
else
  note 'acceptance_scope=porch route, hand control, both exterior stairs and both returns; placement/save/reopen deferred to full run'
fi
if [[ ${QA_MODE:-full} == full && -n ${QA_TEST_SIDE_DOORS:-} ]]; then
  : "${PARLOR_ONE_DOOR_X:?calibrate the visible back-door click before the full home-door run}"
  : "${PARLOR_ONE_DOOR_Y:?calibrate the visible back-door click before the full home-door run}"
  : "${PARLOR_TWO_DOOR_X:?calibrate the visible left-door click before the full home-door run}"
  : "${PARLOR_TWO_DOOR_Y:?calibrate the visible left-door click before the full home-door run}"
  : "${PARLOR_THREE_DOOR_X:?calibrate the visible right-door click before the full home-door run}"
  : "${PARLOR_THREE_DOOR_Y:?calibrate the visible right-door click before the full home-door run}"
  : "${PORCH_GARDEN_DOOR_X:?calibrate the visible left porch door click before the full home-door run}"
  : "${PORCH_GARDEN_DOOR_Y:?calibrate the visible left porch door click before the full home-door run}"
  : "${PORCH_RIVERSIDE_DOOR_X:?calibrate the visible right porch door click before the full home-door run}"
  : "${PORCH_RIVERSIDE_DOOR_Y:?calibrate the visible right porch door click before the full home-door run}"
  : "${PORCH_MAIN_DOOR_X:?calibrate the visible central Porch-to-Loft door click before the full home-door run}"
  : "${PORCH_MAIN_DOOR_Y:?calibrate the visible central Porch-to-Loft door click before the full home-door run}"
  : "${PORCH_MENU_X:?calibrate the visible Porch room-menu option before the full home-door run}"
  : "${PORCH_MENU_Y:?calibrate the visible Porch room-menu option before the full home-door run}"
  visit_visible_door(){
    local label=$1 dest=$2 gx=$3 gy=$4
    record_start "door-$label"
    click_game "$gx" "$gy" "real mouse click $label portal toward $dest"
    sleep 8
    capture "door-$label-arrival"
    record_stop "door-$label"
  }
  return_to_visible_scene(){
    local scene=$1 mx=$2 my=$3
    click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" "open visible room menu to return to $scene"
    click_game "$mx" "$my" "select visible $scene menu option"
    click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" "close visible room menu in $scene"
  }
  # The three interior side doors must be reached by their real doorway hit areas.
  visit_visible_door main-back-to-parlor-one ParlorOne "$PARLOR_ONE_DOOR_X" "$PARLOR_ONE_DOOR_Y"
  return_to_visible_scene main-hall "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  visit_visible_door main-left-to-parlor-two ParlorTwo "$PARLOR_TWO_DOOR_X" "$PARLOR_TWO_DOOR_Y"
  return_to_visible_scene main-hall "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  visit_visible_door main-right-to-parlor-three ParlorThree "$PARLOR_THREE_DOOR_X" "$PARLOR_THREE_DOOR_Y"
  return_to_visible_scene main-hall "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  # The visible front door reaches Porch; its two side doors must reach both outdoor destinations.
  visit_visible_door main-front-to-porch Porch "$PORCH_X" "$PORCH_Y"
  visit_visible_door porch-left-to-garden Garden "$PORCH_GARDEN_DOOR_X" "$PORCH_GARDEN_DOOR_Y"
  return_to_visible_scene porch "$PORCH_MENU_X" "$PORCH_MENU_Y"
  visit_visible_door porch-right-to-riverside Riverside "$PORCH_RIVERSIDE_DOOR_X" "$PORCH_RIVERSIDE_DOOR_Y"
  return_to_visible_scene porch "$PORCH_MENU_X" "$PORCH_MENU_Y"
  visit_visible_door porch-center-back-to-main-hall Loft "$PORCH_MAIN_DOOR_X" "$PORCH_MAIN_DOOR_Y"
  note 'side_door_routes=real visible mouse clicks to all three parlors, both porch destinations and the main hall; each arrival captured before visible room-menu return'
fi
if [[ -n ${QA_HOME_AESTHETICS_SCENARIO:-} ]]; then
  [[ ${QA_MODE:-full} == full ]] || { echo 'FAIL: home-aesthetics capture requires QA_MODE=full after the stair/save regression' >&2; exit 1; }
  [[ -n $WIN && -n $X && -n $Y && -n $WIDTH && -n $HEIGHT ]] || { echo 'FAIL: no visible game window geometry for the home-aesthetics capture' >&2; exit 1; }
  HOME_AESTHETICS_OUT="$OUT/home-aesthetics"
  mkdir -p "$HOME_AESTHETICS_OUT"
  GAME_WINDOW_ID="$WIN" GAME_WINDOW_X="$X" GAME_WINDOW_Y="$Y" \
    GAME_WINDOW_WIDTH="$WIDTH" GAME_WINDOW_HEIGHT="$HEIGHT" \
    python3 "$(dirname -- "${BASH_SOURCE[0]}")/home-aesthetics-evidence.py" \
      "$QA_HOME_AESTHETICS_SCENARIO" "$HOME_AESTHETICS_OUT"
  note "home_aesthetics_capture_dir=$HOME_AESTHETICS_OUT"
fi
