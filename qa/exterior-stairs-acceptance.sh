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
hover_game(){
  local gx=$1 gy=$2 label=$3
  note "real_mouse_hover=$label game=($gx,$gy) absolute=($((X+gx)),$((Y+gy)))"
  xdotool mousemove --sync "$((X+gx))" "$((Y+gy))"; sleep 1
}
camera_drag(){
  local start_x=$1 start_y=$2 end_x=$3 end_y=$4 label=$5
  local dx=$((end_x-start_x)) dy=$((end_y-start_y)) segments=12 i px py
  note "real_camera_orbit=right-drag $label window=($start_x,$start_y)->($end_x,$end_y) absolute=($((X+start_x)),$((Y+start_y)))->($((X+end_x)),$((Y+end_y)))"
  xdotool mousemove --sync "$((X+start_x))" "$((Y+start_y))"
  xdotool mousedown 3
  for ((i=1; i<=segments; i++)); do
    px=$((start_x + dx * i / segments)); py=$((start_y + dy * i / segments))
    xdotool mousemove --sync "$((X+px))" "$((Y+py))"
    sleep 0.035
  done
  xdotool mouseup 3
  sleep 1.5
}
camera_zoom(){
  local steps=$1
  local button=4 direction=up
  if (( steps < 0 )); then button=5; direction=down; steps=$((-steps)); fi
  note "real_camera_zoom=mouse-wheel-$direction steps=$steps window=(780,350) absolute=($((X+780)),$((Y+350)))"
  xdotool mousemove --sync "$((X+780))" "$((Y+350))"
  xdotool click --repeat "$steps" --delay 120 "$button"
  sleep 1.5
}
camera_pan(){
  local dx=$1 dy=$2 label=$3
  local segments=12 i px py
  note "real_camera_pan=middle-drag $label delta=($dx,$dy) start_window=(780,350) end_window=($((780+dx)),$((350+dy)))"
  xdotool mousemove --sync "$((X+780))" "$((Y+350))"
  xdotool mousedown 2
  for ((i=1; i<=segments; i++)); do
    px=$((780 + dx * i / segments)); py=$((350 + dy * i / segments))
    xdotool mousemove --sync "$((X+px))" "$((Y+py))"
    sleep 0.035
  done
  xdotool mouseup 2
  sleep 1.5
}
capture_camera_angles(){
  local prefix=$1 pan_dx=${2:-0} pan_dy=${3:-0}
  capture "$prefix-default-angle"
  if (( pan_dx != 0 || pan_dy != 0 )); then camera_pan "$pan_dx" "$pan_dy" "$prefix-focus-doorway"; fi
  camera_zoom 2
  capture "$prefix-close-up"
  camera_drag 780 350 740 350 "$prefix-oblique-left"
  capture "$prefix-oblique-left"
  camera_drag 740 350 820 350 "$prefix-oblique-right"
  capture "$prefix-oblique-right"
  camera_drag 820 350 780 350 "$prefix-reset-yaw"
  camera_zoom -2
  if (( pan_dx != 0 || pan_dy != 0 )); then camera_pan "$((-pan_dx))" "$((-pan_dy))" "$prefix-reset-focus"; fi
}
make_angle_sheet(){
  local prefix=$1 output=$2
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' \
    "$OUT/$prefix-default-angle-game.png" "$OUT/$prefix-close-up-game.png" \
    "$OUT/$prefix-oblique-left-game.png" "$OUT/$prefix-oblique-right-game.png" \
    -tile 2x2 -geometry 480x300+10+24 "$OUT/$output"
  note "capture=$output"
}
SCENE_MENU_SPECS=(
  'loft:100:140'
  'parlor-one:240:140'
  'parlor-two:370:140'
  'parlor-three:100:185'
  'upstairs:240:185'
  'basement:370:185'
  'porch:100:230'
  'garden:240:230'
  'riverside:370:230'
)
select_visible_scene(){
  local name=$1 mx=$2 my=$3
  click_game "${ROOM_MENU_X:-80}" "${ROOM_MENU_Y:-43}" "open visible room selector for $name"
  click_game "$mx" "$my" "select $name from visible scene menu"
  click_game "${ROOM_MENU_X:-80}" "${ROOM_MENU_Y:-43}" "close visible room selector in $name"
  sleep 2
}
switch_visible_style(){
  local style=$1 mx=$2 my=$3
  click_game "${ROOM_MENU_X:-80}" "${ROOM_MENU_Y:-43}" "open visible style selector for $style"
  click_game "$mx" "$my" "select visible $style style"
  click_game "${ROOM_MENU_X:-80}" "${ROOM_MENU_Y:-43}" "close visible selector after choosing $style"
  sleep 2
}
capture_portal_angle_set(){
  local style=$1 prefix
  prefix="$style-"
  select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  capture_camera_angles "${prefix}main-hall-front-and-exterior-stairs" 0 -90
  select_visible_scene parlor-one 240 140; capture_camera_angles "${prefix}parlor-one-return-door" 0 80
  select_visible_scene parlor-two 370 140; capture_camera_angles "${prefix}parlor-two-return-door" 90 0
  select_visible_scene parlor-three 100 185; capture_camera_angles "${prefix}parlor-three-return-door" -90 0
  select_visible_scene upstairs "${UPSTAIRS_MENU_X:-240}" "${UPSTAIRS_MENU_Y:-185}"
  capture_camera_angles "${prefix}upstairs-rear-return-stair-door" 0 80
  select_visible_scene basement 370 185; capture_camera_angles "${prefix}basement-rear-return-stair-door" 0 80
  select_visible_scene porch 100 230; capture_camera_angles "${prefix}porch-three-doorways"
  select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  make_angle_sheet "${prefix}main-hall-front-and-exterior-stairs" "${style}-main-hall-front-and-exterior-stairs-angles.png"
  make_angle_sheet "${prefix}parlor-one-return-door" "${style}-parlor-one-return-door-angles.png"
  make_angle_sheet "${prefix}parlor-two-return-door" "${style}-parlor-two-return-door-angles.png"
  make_angle_sheet "${prefix}parlor-three-return-door" "${style}-parlor-three-return-door-angles.png"
  make_angle_sheet "${prefix}upstairs-rear-return-stair-door" "${style}-upstairs-return-stair-angles.png"
  make_angle_sheet "${prefix}basement-rear-return-stair-door" "${style}-basement-return-stair-angles.png"
  make_angle_sheet "${prefix}porch-three-doorways" "${style}-porch-three-doorways-angles.png"
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' \
    "$OUT/$style-main-hall-front-and-exterior-stairs-angles.png" \
    "$OUT/$style-parlor-one-return-door-angles.png" \
    "$OUT/$style-parlor-two-return-door-angles.png" \
    "$OUT/$style-parlor-three-return-door-angles.png" \
    "$OUT/$style-upstairs-return-stair-angles.png" \
    "$OUT/$style-basement-return-stair-angles.png" \
    "$OUT/$style-porch-three-doorways-angles.png" \
    -tile 2x -geometry 600x400+12+28 "$OUT/$style-all-doorway-angles-overview.png"
  note "capture=$style-all-doorway-angles-overview.png"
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
if [[ ${QA_MODE:-full} == portal-hints ]]; then
  probe_visible_portal(){
    local name=$1 gx=$2 gy=$3
    hover_game "$gx" "$gy" "portal destination hint: $name"
    capture "portal-hint-$name"
  }
  # Coordinates are relative to the 1152x756 visible X11 client window.
  for spec in \
    'front-left:620:510' 'front-center:660:520' 'front-right:700:530' 'front-edge-right:740:540' \
    'front-legacy:520:560' 'back-door-parlor-one:620:140' \
    'left-door-parlor-two:260:350' 'right-door-parlor-three:900:350' \
    'left-exterior-stair:324:553' 'right-exterior-stair:653:642'; do
    IFS=: read -r name gx gy <<<"$spec"; probe_visible_portal "$name" "$gx" "$gy"
  done
  hall_hints=("$OUT/portal-hint-front-left-game.png" "$OUT/portal-hint-front-center-game.png" "$OUT/portal-hint-front-right-game.png" "$OUT/portal-hint-front-edge-right-game.png" "$OUT/portal-hint-front-legacy-game.png" "$OUT/portal-hint-back-door-parlor-one-game.png" "$OUT/portal-hint-left-door-parlor-two-game.png" "$OUT/portal-hint-right-door-parlor-three-game.png" "$OUT/portal-hint-left-exterior-stair-game.png" "$OUT/portal-hint-right-exterior-stair-game.png")
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${hall_hints[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/main-hall-portal-hint-probes.png"
  select_visible_scene upstairs 240 185
  for spec in 'upstairs-return-left:435:270' 'upstairs-return-center:470:275' 'upstairs-return-right:505:280'; do
    IFS=: read -r name gx gy <<<"$spec"; probe_visible_portal "$name" "$gx" "$gy"
  done
  select_visible_scene basement 370 185
  for spec in 'basement-return-left:680:270' 'basement-return-center:715:285' 'basement-return-right:750:300'; do
    IFS=: read -r name gx gy <<<"$spec"; probe_visible_portal "$name" "$gx" "$gy"
  done
  return_hints=("$OUT/portal-hint-upstairs-return-left-game.png" "$OUT/portal-hint-upstairs-return-center-game.png" "$OUT/portal-hint-upstairs-return-right-game.png" "$OUT/portal-hint-basement-return-left-game.png" "$OUT/portal-hint-basement-return-center-game.png" "$OUT/portal-hint-basement-return-right-game.png")
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${return_hints[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/return-stair-portal-hint-probes.png"
  select_visible_scene porch 100 230
  for spec in 'porch-left-door:360:500' 'porch-right-door:600:500' 'porch-rear-door:660:120'; do
    IFS=: read -r name gx gy <<<"$spec"; probe_visible_portal "$name" "$gx" "$gy"
  done
  porch_hints=("$OUT/portal-hint-porch-left-door-game.png" "$OUT/portal-hint-porch-right-door-game.png" "$OUT/portal-hint-porch-rear-door-game.png")
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${porch_hints[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/porch-portal-hint-probes.png"
  note 'acceptance_scope=visible portal destination-hint coordinate calibration only; no click or route acceptance claimed'
  exit 0
fi
if [[ ${QA_MODE:-full} == title-probe ]]; then
  switch_visible_style warm "${WARM_STYLE_X:-207}" "${WARM_STYLE_Y:-305}"
  capture warm-title-probe-loft
  select_scene_with_menu_and_stable_title(){
    local name=$1 mx=$2 my=$3 phase=$4
    click_game "${ROOM_MENU_X:-80}" "${ROOM_MENU_Y:-43}" "open visible selector for $name title probe"
    sleep 2; capture "warm-title-probe-$name-$phase-menu-open"
    click_game "$mx" "$my" "select $name and hold its selected scene chip"
    sleep 2; capture "warm-title-probe-$name-$phase-menu-selected"
    click_game "${ROOM_MENU_X:-80}" "${ROOM_MENU_Y:-43}" "close visible selector in $name"
    sleep 5; capture "warm-title-probe-$name-$phase-stable"
  }
  select_scene_with_menu_and_stable_title garden 240 230 first
  select_visible_scene porch 100 230
  capture warm-title-probe-porch-between-garden
  select_scene_with_menu_and_stable_title garden 240 230 reentry
  select_visible_scene porch 100 230
  capture warm-title-probe-porch-between-riverside
  select_scene_with_menu_and_stable_title riverside 370 230 first
  select_visible_scene porch 100 230
  capture warm-title-probe-porch-between-riverside-reentry
  select_scene_with_menu_and_stable_title riverside 370 230 reentry
  title_probe_images=(
    "$OUT/warm-title-probe-garden-first-menu-open-game.png"
    "$OUT/warm-title-probe-garden-first-menu-selected-game.png"
    "$OUT/warm-title-probe-garden-first-stable-game.png"
    "$OUT/warm-title-probe-porch-between-garden-game.png"
    "$OUT/warm-title-probe-garden-reentry-menu-open-game.png"
    "$OUT/warm-title-probe-garden-reentry-menu-selected-game.png"
    "$OUT/warm-title-probe-garden-reentry-stable-game.png"
    "$OUT/warm-title-probe-riverside-first-menu-open-game.png"
    "$OUT/warm-title-probe-riverside-first-menu-selected-game.png"
    "$OUT/warm-title-probe-riverside-first-stable-game.png"
    "$OUT/warm-title-probe-porch-between-riverside-game.png"
    "$OUT/warm-title-probe-riverside-reentry-menu-open-game.png"
    "$OUT/warm-title-probe-riverside-reentry-menu-selected-game.png"
    "$OUT/warm-title-probe-riverside-reentry-stable-game.png"
  )
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${title_probe_images[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/warm-outdoor-title-reentry-probe.png"
  note 'capture=warm-outdoor-title-reentry-probe.png'
  note 'acceptance_scope=Warm outdoor title menu-open/selected/stable and leave-reenter diagnostic only'
  exit 0
fi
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
if [[ ${QA_MODE:-full} == angles ]]; then
  switch_visible_style warm "${WARM_STYLE_X:-207}" "${WARM_STYLE_Y:-305}"
  capture_portal_angle_set warm
  switch_visible_style aero "${AERO_STYLE_X:-96}" "${AERO_STYLE_Y:-305}"
  capture_portal_angle_set aero
  note 'acceptance_scope=visible room selection plus real camera orbit/zoom captures for required portal groups in Warm and Aero; route acceptance deferred'
  exit 0
fi
if [[ ${QA_MODE:-full} == aero-angles ]]; then
  capture_portal_angle_set aero
  note 'acceptance_scope=Aero real-camera portal views only; route acceptance deferred'
  exit 0
fi
if [[ ${QA_MODE:-full} == warm-angles ]]; then
  switch_visible_style warm "${WARM_STYLE_X:-207}" "${WARM_STYLE_Y:-305}"
  capture_portal_angle_set warm
  note 'acceptance_scope=Warm Wood real-camera portal views only; route acceptance deferred'
  exit 0
fi
if [[ ${QA_MODE:-calibrate} == calibrate || ${QA_MODE:-calibrate} == rooms ]]; then
  # The selector is visible and has nine choices in three rows at 1152x756.
  # Capturing all scenes in both themes verifies titles against fresh presets.
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open visible room menu for coordinate calibration'
  capture 01-room-menu-calibration
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close room menu after calibration capture'
  scene_specs=(
    'loft:100:140'
    'parlor-one:240:140'
    'parlor-two:370:140'
    'parlor-three:100:185'
    'upstairs:240:185'
    'basement:370:185'
    'porch:100:230'
    'garden:240:230'
    'riverside:370:230'
  )
  select_visible_scene(){
    local name=$1 mx=$2 my=$3
    click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" "open visible room selector for $name"
    click_game "$mx" "$my" "select $name from visible scene menu"
    click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" "close visible room selector in $name"
    sleep 2
  }
  for spec in "${scene_specs[@]}"; do
    IFS=: read -r name mx my <<<"$spec"
    select_visible_scene "$name" "$mx" "$my"
    capture "room-aero-$name"
  done
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open scene menu to switch all rooms to warm wood'
  click_game "${WARM_STYLE_X:-207}" "${WARM_STYLE_Y:-305}" 'select visible Warm Wood style'
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close menu after selecting Warm Wood style'
  select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  capture room-warm-title-loft
  for spec in "${scene_specs[@]:1}"; do
    IFS=: read -r name mx my <<<"$spec"
    select_visible_scene "$name" "$mx" "$my"
    capture "room-warm-title-$name"
  done
  # Confirm the outdoor warm labels after settling and against the menu's
  # selected scene chip, so stale-title timing or a mis-hit cannot be mistaken.
  select_visible_scene garden 240 230
  sleep 5; capture warm-garden-title-after-settle
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open scene menu to verify Warm Garden selection highlight'
  capture warm-garden-selected-menu
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close Warm Garden verification menu'
  sleep 5; capture warm-garden-title-after-menu
  select_visible_scene riverside 370 230
  sleep 5; capture warm-riverside-title-after-settle
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open scene menu to verify Warm Riverside selection highlight'
  capture warm-riverside-selected-menu
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close Warm Riverside verification menu'
  sleep 5; capture warm-riverside-title-after-menu
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' \
    "$OUT/warm-garden-title-after-settle-game.png" "$OUT/warm-garden-selected-menu-game.png" \
    "$OUT/warm-garden-title-after-menu-game.png" "$OUT/warm-riverside-title-after-settle-game.png" \
    "$OUT/warm-riverside-selected-menu-game.png" "$OUT/warm-riverside-title-after-menu-game.png" \
    -tile 2x -geometry 576x378+12+24 "$OUT/warm-outdoor-title-stability.png"
  note 'capture=warm-outdoor-title-stability.png'
  # Rotate and zoom over each required portal group under both visual themes.
  capture_portal_angle_set(){
    local style=$1 prefix
    prefix="$style-"
    select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
    capture_camera_angles "${prefix}main-hall-front-and-exterior-stairs"
    select_visible_scene parlor-one 240 140; capture_camera_angles "${prefix}parlor-one-return-door"
    select_visible_scene parlor-two 370 140; capture_camera_angles "${prefix}parlor-two-return-door"
    select_visible_scene parlor-three 100 185; capture_camera_angles "${prefix}parlor-three-return-door"
    select_visible_scene upstairs "${UPSTAIRS_MENU_X:-240}" "${UPSTAIRS_MENU_Y:-185}"
    capture_camera_angles "${prefix}upstairs-rear-return-stair-door"
    select_visible_scene basement 370 185; capture_camera_angles "${prefix}basement-rear-return-stair-door"
    select_visible_scene porch 100 230; capture_camera_angles "${prefix}porch-three-doorways"
    select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
    make_angle_sheet "${prefix}main-hall-front-and-exterior-stairs" "${style}-main-hall-front-and-exterior-stairs-angles.png"
    make_angle_sheet "${prefix}parlor-one-return-door" "${style}-parlor-one-return-door-angles.png"
    make_angle_sheet "${prefix}parlor-two-return-door" "${style}-parlor-two-return-door-angles.png"
    make_angle_sheet "${prefix}parlor-three-return-door" "${style}-parlor-three-return-door-angles.png"
    make_angle_sheet "${prefix}upstairs-rear-return-stair-door" "${style}-upstairs-return-stair-angles.png"
    make_angle_sheet "${prefix}basement-rear-return-stair-door" "${style}-basement-return-stair-angles.png"
    make_angle_sheet "${prefix}porch-three-doorways" "${style}-porch-three-doorways-angles.png"
    montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' \
      "$OUT/$style-main-hall-front-and-exterior-stairs-angles.png" \
      "$OUT/$style-parlor-one-return-door-angles.png" \
      "$OUT/$style-parlor-two-return-door-angles.png" \
      "$OUT/$style-parlor-three-return-door-angles.png" \
      "$OUT/$style-upstairs-return-stair-angles.png" \
      "$OUT/$style-basement-return-stair-angles.png" \
      "$OUT/$style-porch-three-doorways-angles.png" \
      -tile 2x -geometry 600x400+12+28 "$OUT/$style-all-doorway-angles-overview.png"
    note "capture=$style-all-doorway-angles-overview.png"
  }
  capture_portal_angle_set warm
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open visible style selector to restore Aero for portal views'
  click_game "${AERO_STYLE_X:-96}" "${AERO_STYLE_Y:-305}" 'select visible Aero style before portal view set'
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close menu after restoring Aero for portal views'
  capture_portal_angle_set aero
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'open scene menu to restore Aero for detail calibration'
  click_game "${AERO_STYLE_X:-96}" "${AERO_STYLE_Y:-305}" 'restore visible Aero style'
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close menu after restoring Aero style'
  select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  mkdir -p "$OUT"
  aero_rooms=("$OUT/room-aero-loft-game.png" "$OUT/room-aero-parlor-one-game.png" "$OUT/room-aero-parlor-two-game.png" "$OUT/room-aero-parlor-three-game.png" "$OUT/room-aero-upstairs-game.png" "$OUT/room-aero-basement-game.png" "$OUT/room-aero-porch-game.png")
  aero_rooms_all=("${aero_rooms[@]}" "$OUT/room-aero-garden-game.png" "$OUT/room-aero-riverside-game.png")
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${aero_rooms_all[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/nine-aero-title-overview.png"
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${aero_rooms[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/seven-room-aero-overview.png"
  outdoor_rooms=("$OUT/room-aero-garden-game.png" "$OUT/room-aero-riverside-game.png")
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${outdoor_rooms[@]}" -tile 2x1 -geometry 480x300+10+24 "$OUT/outdoor-destinations-aero-overview.png"
  warm_rooms=("$OUT/room-warm-title-loft-game.png" "$OUT/room-warm-title-parlor-one-game.png" "$OUT/room-warm-title-parlor-two-game.png" "$OUT/room-warm-title-parlor-three-game.png" "$OUT/room-warm-title-upstairs-game.png" "$OUT/room-warm-title-basement-game.png" "$OUT/room-warm-title-porch-game.png" "$OUT/room-warm-title-garden-game.png" "$OUT/room-warm-title-riverside-game.png")
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${warm_rooms[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/nine-warm-title-overview.png"
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "$OUT/room-aero-loft-game.png" "$OUT/room-warm-title-loft-game.png" -tile 2x1 -geometry 720x473+12+28 "$OUT/main-hall-aero-vs-warm-wood.png"
  note 'capture=seven-room-aero-overview.png'
  note 'capture=outdoor-destinations-aero-overview.png'
  note 'capture=nine-aero-title-overview.png'
  note 'capture=nine-warm-title-overview.png'
  note 'capture=main-hall-aero-vs-warm-wood.png'
  if [[ ${QA_MODE:-calibrate} == rooms ]]; then
    note 'acceptance_scope=fresh-save nine-scene overviews and 18 title snapshots; portal angles and route/save acceptance run separately'
    exit 0
  fi
  # Restore the main hall and decorate rooms through their actual opening routes.
  select_visible_scene upstairs "${UPSTAIRS_MENU_X:-240}" "${UPSTAIRS_MENU_Y:-185}"
  capture upstairs-arrival-through-visible-menu
  click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" 'open upstairs decoration grid'
  capture upstairs-decoration-grid
  click_game "${DONE_X:-1080}" "${DONE_Y:-515}" 'close upstairs decoration grid'
  select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" 'open main hall decoration grid'
  capture main-hall-decoration-grid
  click_game "${DONE_X:-1080}" "${DONE_Y:-515}" 'close main hall editor before basement stair calibration'
  click_game "${STAIR_DOWN_X:-653}" "${STAIR_DOWN_Y:-642}" 'trial real-mouse route down right exterior stair for basement calibration'
  sleep 8; capture basement-arrival-via-exterior-stair
  click_game "${DECOR_X:-1080}" "${DECOR_Y:-708}" 'open basement decoration grid reached by exterior stair'
  capture basement-decoration-grid
  click_game "${DONE_X:-1080}" "${DONE_Y:-515}" 'close basement editor before manual-control calibration'
  select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  note 'fresh_room_capture_scope=all nine scenes selected via visible menu in both styles; seven housing/porch scenes and two outdoor destination titles'
  # These room/title captures are diagnostic; full acceptance proves actual routes.
  note 'keyboard_input=default control-pig mode; W+D held for five seconds toward the visible main-door direction'
  record_start 07-hand-control-door-direction-probe
  xdotool keydown w keydown d; sleep 5; xdotool keyup w keyup d
  sleep 8; capture 07-hand-control-after-forward-diagonal; record_stop 07-hand-control-door-direction-probe
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'restore main hall after manual-control probe'
  click_game "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}" 'select main hall after manual-control probe'
  click_game "${ROOM_MENU_X:-144}" "${ROOM_MENU_Y:-43}" 'close room menu before door calibration'
  # Probe the previous candidate and visible pixels around the front opening.
  # The HUD's actual destination hint confirms a hotspot before a route click.
  probe_visible_portal(){
    local name=$1 mx=$2 my=$3
    hover_game "$mx" "$my" "visible portal hint probe $name"
    capture "portal-hint-$name"
  }
  for spec in \
    'front-legacy:520:560' \
    'front-a:620:510' 'front-b:660:520' 'front-c:700:530' 'front-d:740:540' \
    'back-door-parlor-one:620:140' \
    'left-door-parlor-two:260:350' \
    'right-door-parlor-three:900:350' \
    'left-exterior-stair:324:553' \
    'right-exterior-stair:653:642'; do
    IFS=: read -r name mx my <<<"$spec"
    probe_visible_portal "$name" "$mx" "$my"
  done
  hall_hints=("$OUT/portal-hint-front-legacy-game.png" "$OUT/portal-hint-front-a-game.png" "$OUT/portal-hint-front-b-game.png" "$OUT/portal-hint-front-c-game.png" "$OUT/portal-hint-front-d-game.png" "$OUT/portal-hint-back-door-parlor-one-game.png" "$OUT/portal-hint-left-door-parlor-two-game.png" "$OUT/portal-hint-right-door-parlor-three-game.png" "$OUT/portal-hint-left-exterior-stair-game.png" "$OUT/portal-hint-right-exterior-stair-game.png")
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${hall_hints[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/main-hall-visible-portal-hints.png"
  select_visible_scene upstairs "${UPSTAIRS_MENU_X:-240}" "${UPSTAIRS_MENU_Y:-185}"
  for spec in 'upstairs-return-a:435:270' 'upstairs-return-b:470:275' 'upstairs-return-c:505:280'; do
    IFS=: read -r name mx my <<<"$spec"; probe_visible_portal "$name" "$mx" "$my"
  done
  select_visible_scene basement 370 185
  for spec in 'basement-return-a:680:270' 'basement-return-b:715:285' 'basement-return-c:750:300'; do
    IFS=: read -r name mx my <<<"$spec"; probe_visible_portal "$name" "$mx" "$my"
  done
  select_visible_scene Loft "${LOFT_MENU_X:-100}" "${LOFT_MENU_Y:-140}"
  return_hints=("$OUT/portal-hint-upstairs-return-a-game.png" "$OUT/portal-hint-upstairs-return-b-game.png" "$OUT/portal-hint-upstairs-return-c-game.png" "$OUT/portal-hint-basement-return-a-game.png" "$OUT/portal-hint-basement-return-b-game.png" "$OUT/portal-hint-basement-return-c-game.png")
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' "${return_hints[@]}" -tile 3x -geometry 480x300+10+24 "$OUT/return-stair-visible-portal-hints.png"
  montage -background '#f4f0e8' -fill '#222222' -font DejaVu-Sans -pointsize 12 -label '%f' \
    "$OUT/00-main-hall-default-empty-game.png" \
    "$OUT/01-room-menu-calibration-game.png" \
    "$OUT/nine-aero-title-overview.png" \
    "$OUT/seven-room-aero-overview.png" \
    "$OUT/nine-warm-title-overview.png" \
    "$OUT/main-hall-aero-vs-warm-wood.png" \
    "$OUT/warm-outdoor-title-stability.png" \
    "$OUT/aero-all-doorway-angles-overview.png" \
    "$OUT/warm-all-doorway-angles-overview.png" \
    "$OUT/main-hall-visible-portal-hints.png" \
    "$OUT/return-stair-visible-portal-hints.png" \
    -tile 3x -geometry 480x300+10+24 "$OUT/calibration-overview.png"
  note 'capture=calibration-overview.png'
  note 'calibration_result=visible-doorway-scenes-and-hover-destination-hints; no route acceptance claimed'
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
