# Piggy 人工验收清单（5 分钟）

适用包：`piggy-0.1.0-alpha.0-linux-x86_64.tar.gz`
包 SHA256：`cf82fdfad0c2e3dfa76cd9da20f6b7501d28f0c878f2ea93e652fd0645293916`

目标：主人用 5 分钟按顺序点完 6 组功能；每组给出「预期看到什么」和「不符合时报什么」。

截图路径均相对 `docs/notes/`。

## 准备（一次性，约 1 分钟）

1. 复制一份存档，不要用真实存档：

   ```sh
   export PIGGY_SAVE_DIR=/path/to/piggy-accept-save
   cp -r /path/to/现有存档 "$PIGGY_SAVE_DIR"
   ```

2. 加速番茄钟，避免等 15 分钟：

   ```sh
   export PIGGY_POMODORO_TEST_SECONDS=20
   export PIGGY_POMODORO_TEST_BREAK_SECONDS=20
   ```

3. 解包发布包并启动：

   ```sh
   ./bin/run-panel.sh
   ```

4. 准备两张图：一张正常 PNG/JPG（记作 `<图片>`），一个 `.txt` 文件（记作 `<坏文件>`）。
5. 通知实发可选：另复制一份 `satiety=19` 的存档（记作 `<饥饿存档>`）：

   ```sh
   cp -r "$PIGGY_SAVE_DIR" "$PIGGY_SAVE_DIR-hungry"
   python3 - "$PIGGY_SAVE_DIR-hungry/piggy.save.json" <<'PY'
   import json, sys
   p = sys.argv[1]
   d = json.load(open(p))
   d["pig"]["satiety"] = 19
   json.dump(d, open(p, "w"), ensure_ascii=False, indent=2)
   PY
   ```
6. 更新检查/回滚需要测试清单和公钥；没有就只看「更新源未配置」并标「未执行」，不要用真实发版源。

## 不符合时的统一报法

```text
步骤：
看到：
预期：
包 SHA256：
PIGGY_SAVE_DIR：
截图：
相关日志最后 20 行：
```

相关日志：通知 `piggy.notify.log`、托盘 `piggy.tray.log`、更新相关在 `updates/`。存档关键字段在 `piggy.save.json`。

## 1. 通知与免打扰任意分钟（约 60 秒）

操作：

1. 设置 → 系统通知 → 开启。
2. 起始输入 `07:05`，结束输入 `23:59`，点「保存」。
3. 关闭再打开设置，确认输入框仍是 `07:05` / `23:59`。
4. 把结束改成 `07:05`，保存，确认被拒绝。保存后提示在页面顶部；如果已滚到通知块，先向上滚或看 `pig.notifyQuiet` 是否保持不变。

预期：

- 保存后提示「免打扰已设为 07:05-23:59（已保存）」。
- 存档 `pig.notifyQuiet` 为 `"07:05-23:59"`。
- 起止相同时提示「免打扰起止时间不能相同」，存档不变。
- 非法格式/越界时提示格式或范围错误，不写存档。

通知实发（可选，约 30 秒）：

1. 用 `<饥饿存档>` 和 `PIGGY_NOTIFY_TEST_HOUR=12` 启动，设置免打扰 `12:00-12:01` 并保存，重启。
2. 期望 `piggy.notify.log` 出现 `event=hungry outcome=quiet minute=720`。
3. 改成 `13:00-13:01` 保存，重启；期望出现 `outcome=sent`（或系统通知不可用时的 `outcome=fallback` + 应用内气泡）。
4. 没有 `<饥饿存档>` 就跳过实发，标「未执行」并引用 `m1.127-notify.png`。

不符合时报告：具体输入值、提示原文、`pig.notifyQuiet`、`piggy.notify.log` 最后几行。

自动化测试：

- `notify::tests::quiet_clock_parses_arbitrary_minutes_and_rejects_bad_values`
- `notify::tests::quiet_custom_first_last_minute_and_cross_midnight`
- `notify::tests::quiet_modes_cover_the_expected_hours`

实际系统通知发送无纯单测，以 `piggy.notify.log` 和截图为准；没有 notify-send 时应看到应用内 fallback 气泡。

截图：`m1.147-quiet.png`、`m1.143-arbitrary.png`、`m1.140-cross.png`、`m1.127-notify.png`

## 2. 托盘显示 / 隐藏 / 退出（约 30 秒）

操作：

1. 看顶栏是否有 Piggy 图标。
2. 点图标 → 菜单「隐藏面板」；再点图标 →「显示面板」。
3. 点图标 →「退出」。

预期：

- 隐藏：在首页从 `292×416` 缩到 `1×1`（其他页按当前页高），任务栏/屏幕上不再看到面板。
- 显示：恢复原尺寸，位置与隐藏前一致。
- 退出：面板进程结束，顶栏图标消失。
- 鼠标悬停图标时 tooltip 显示头像/番茄状态或「今天完成 N 个」。

不符合时报告：隐藏前后 `xwininfo` 尺寸、顶栏截图、`piggy.tray.log`。

自动化测试：无纯单元测试；托盘依赖 GNOME AppIndicator + `wmctrl`，以 222 冒烟为准。

截图：`m1.138-tray.png`、`m1.138-hidden.png`、`m1.138-shown.png`

## 3. 开机自启写入与撤销（约 20 秒）

操作：

1. 设置 → 开机自启，打开。注意：操作后顶部会出现应用内提示，窗口可能上移，按屏幕上可见的开关继续。
2. 检查 `~/.config/autostart/piggy-panel.desktop` 是否出现。
3. 关闭开关，再检查文件是否删除。

预期：

- 开启：写入 `.desktop`，内容包含 `Type=Application`、`Exec=".../piggy-panel"`、`X-GNOME-Autostart-enabled=true`。
- 关闭：文件被删除，开关回到关闭。

不符合时报告：`.desktop` 全文、文件是否存在、开关状态。

自动化测试：`autostart::tests::desktop_entry_has_required_fields`

截图：`m1.138-autostart-on.png`、`m1.138-autostart-off.png`、`m1.139-autostart-on.png`、`m1.139-autostart-off.png`

## 4. 头像内置款与本地裁剪（约 60 秒）

操作：

1. 首页居民卡 → 鼠标移入头像 → 点头像上的铅笔；在展开的头像选项中确认内置头像。
2. 点内置 🐽，确认预览变化；再点 🐷。
3. 首次点「选择本地图片」，确认系统资源器窗口出现；立即取消，再回到居民卡重复打开并取消。
4. 再点「选择本地图片」，选 `<图片>`；随后再次打开，选 `<坏文件>`。

本地图片选择器是系统原生窗口，需在隔离测试存档中选择测试图片。

预期：

- 内置款立即切换，存档 `avatarKind=emoji`、`avatarValue` 为对应表情。
- 首次打开、快速取消后重开均不退出程序；取消或重开后仍回到居民卡头像编辑区。
- 本地图：裁成 96×96，存档 `avatarKind=image`，文件名形如 `avatar-<ms>-<序号>.png`；预览立即更新。之前已经是 image 时，旧 `avatar-*.png` 会被清理。
- 首页标题左侧和居民卡显示同一头像；托盘 tooltip 前缀为「自定义头像」。
- `.txt` 被拒绝，提示「头像处理失败：不支持的图片格式，请选择 PNG/JPG/WebP」，存档保持不变。

不符合时报告：选择的文件、提示原文、`avatarKind/avatarValue`、`avatar-*.png` 列表、截图。

自动化测试：

- `pages::avatar::tests::crops_and_scales_to_fixed_avatar`
- `pages::avatar::tests::rejects_unsupported_extension_and_oversized_file`
- `pages::avatar::tests::rejects_oversized_dimensions_before_decode`
- `pages::avatar::tests::cleanup_removes_stale_avatar_files_only`

截图：`m1.141-builtin.png`、`m1.141-picker.png`、`m1.141-custom.png`、`m1.141-home.png`、`m1.141-card.png`、`m1.141-bad.png`、`m1.141-large.png`

文件选择器补充检查（在隔离测试存档中执行）：

1. 首页 → 换肤 → 导入皮肤 ZIP；分别检查首次打开、快速取消后重开、有效包和损坏包。每次关闭文件选择器后确认仍回到皮肤页，成功时换上导入皮肤，错误时显示提示且原皮肤仍可用。同一 ZIP 再导入一次后玩家皮肤列表仍只有一条；来回穿戴多款皮肤后，换肤列表、图鉴和详情仍将每款皮肤记为唯一持有；关闭并重开后结果一致。
2. 首页 → 设置 → 存档同步 → 导入存档；检查首次打开、快速取消后重开、有效包和损坏包。成功时回到导入存档后的首页，取消或失败时原居民与存档内容保持不变。
3. 如复现闪退，先记录操作系统/桌面环境、是点击后立刻退出还是关闭文件选择器后退出、对应入口（居民卡头像/皮肤/存档）及最后可见提示，再按上述入口逐项复测。

## 5. 番茄完整周期（约 60 秒，使用加速时钟）

操作：

1. 首页第 2 页 → 番茄钟 → 选 15 分钟。
2. 等倒计时结束（加速后约 20 秒）。
3. 看金币、心情、今日完成和休息倒计时。
4. 休息中重启面板，确认休息继续；休息结束后回到选择页。

预期：

- 金币 +8、心情 +6、今日完成 +1。
- 工作结束提示「🍅 完成一个番茄：+8 🪙 · +6 💗（已保存）」。
- 进入 5 分钟休息（加速后约 20 秒），倒计时继续。
- 重启时工作/休息截止时间来自存档，不从满时长重来；到点只结算一次。

不符合时报告：金币/心情前后值、`pomodoroDone`、`pomodoroWorkEndsAtMs`、`pomodoroRestEndsAtMs`、重启前后截图。

自动化测试：

- `pomodoro_reward_adds_coins_and_clamps_happiness`
- `pomodoro_durations_default_and_test_override`
- `pomodoro_state_restores_running_work`
- `pomodoro_expired_work_requests_settlement`
- `pomodoro_work_fields_clear_rest_fields`
- `pomodoro_settlement_is_idempotent`
- `pomodoro_state_restores_done_and_rest_from_save`

截图：`m1.125-work1.png`、`m1.125-rest1.png`、`m1.125-rest-end.png`、`m1.125-restart.png`、`m1.8-work-resume.png`、`m1.142-pomo-resume.png`、`m1.142-pomo-break.png`

## 附加. 活动期间状态页照顾

使用隔离测试存档，分别在旅行、打工、上课和兴趣活动中进入状态页，依次打开食物、洗浴和玩具货架并使用一件物品。三类货架都应能从状态页打开并显示保存成功；返回状态页、关闭并重开后，物品消耗与属性变化已保存，原活动类型、起止时间和进度保持。饥饿时玩耍仍不可用；未孵化或已死亡时照顾按钮仍不可用；摸摸在活动期间继续显示“不在家”。

## 6. 更新检查与回滚（约 30 秒，可选）

操作：

1. 设置 → 更新；打开设置时通常已自动检查，显示「发现新版本 v0.1.1」后再点「检查更新」复核。
2. 有测试清单时（222 可用 `stable-channel/v0.1.1/piggy.update.json` + `piggy.update.pub`），确认显示「发现新版本 v0.1.1」。
3. 没有测试清单时，确认显示「更新源未配置」或「已是最新」，不崩溃、不误装。
4. 回滚只在准备了「故意坏的 0.1.1 包」时做：安装后重启，确认旧版本被拉起并显示回滚提示；没有坏包就标「未执行」，不要伪造。

预期：

- 检查更新：状态文案明确，不自动下载/安装。
- 有更新：显示版本/大小/下载按钮；失败有错误与重试。
- 回滚：旧二进制重新启动，`updates/` 留下 attempt/rollback 记录，提示可读。

不符合时报告：设置页原文、`updates/` 目录文件、`piggy.update.json`、重启后的版本与截图。

自动化测试：

- `newer_versions_are_detected`
- `manifest_only_returns_for_newer_versions`
- `install_round_trips_and_sets_executable_marker`
- `manifest_signature_binds_version_size_and_sha`
- `artifact_size_and_sha_are_enforced`
- `attempt_health_and_rollback_state_round_trip`
- `rollback_waits_for_grace_and_health`
- `install_clears_previous_heartbeat_and_clean_marker`

截图：`m1.117-available.png`、`m1.117-fail.png`、`m1.102-fail-available.png`、`m1.102-rollback.png`

## 通过标准

6 组都符合预期，或明确记录「环境不支持/未执行 + 原因」后，才算这轮人工验收完成。任何一项不符，按统一模板记录并带上包 SHA256。

## 2026-12-04 M1.149 自跑结果

按本清单在 222（GNOME/XWayland，包 `cf82fdfa…`）从头走了一遍，脚本在 `work/20261202-piggy-gpui/output/manual-accept/`，`run-all.sh` 全 PASS。

| 组 | 结果 | 证据 | 说明 |
| --- | --- | --- | --- |
| 1 通知 | 部分自动化 | `notify.sh` → `outcome=quiet minute=720` / `outcome=sent` | 实发日志自动；UI 保存/校验人工点击。错误提示在页面顶部，清单已补“向上滚” |
| 2 托盘 | 自动化已覆盖 | `tray.sh` → tooltip、1×1、292×416、quit | 通过 SNI D-Bus 菜单驱动；菜单实际文字是「显示面板/隐藏面板/退出」，清单已改 |
| 3 开机自启 | 自动化已覆盖 | `autostart.sh` → 写入/删除 `.desktop` | 操作后通知使窗口上移，自动化每次重启后重新定位；清单已加提示 |
| 4 头像 | 部分自动化 | `avatar.sh` → 内置 🐽、裁剪、坏文件拒绝 | 本地文件选择器是原生 Wayland 窗口，只能人工点；脚本用 `PIGGY_AVATAR_TEST_PATH` 走同一裁剪路径 |
| 5 番茄 | 自动化已覆盖 | `pomodoro.sh` → 工作中重启续跑、金币 1271/心情 76/done 1、休息续跑 | 5 秒休息不够重启验证，清单已改为 20 秒 |
| 6 更新 | 部分自动化 | `update.sh` → 发现 v0.1.1 截图 | 文案/真实回滚只能人工；核心状态机仍由 `piggy-core` 单测覆盖，本次未装坏包 |

### 自跑发现并已修的清单问题

- 托盘菜单名写成了「隐藏/显示」，实际是「隐藏面板/显示面板」。
- 通知保存后的错误提示在设置页顶部，滚到通知块时看不到；已补“向上滚或看存档不变”。
- 通知实发步骤缺少 `<饥饿存档>` 的具体生成命令；已补。
- 头像坏文件的提示实际带 `头像处理失败：` 前缀；已补。
- 番茄 5 秒休息不足以完成“休息中重启”；默认改为 20 秒。
- 更新设置打开时已自动检查，不一定需要先点「检查更新」；已补。

### 结论

- 清单可在 5 分钟内按顺序走完；自动脚本约 70 秒跑完可自动化部分。
- 仍需人工的两点：本地图片选择器（原生 Wayland 对话框）和真实更新回滚（需要预制坏包）。
- 自动化脚本：`work/20261202-piggy-gpui/output/manual-accept/run-all.sh`；截图/日志在 `work/20261202-piggy-gpui/output/manual-accept/evidence/`。

## CI 与一键命令（M1.150）

- `make accept-ci`：只跑不依赖 X/Wayland 的子集；CI 的 `acceptance` job 直接执行它。
- `make accept`：先跑 `accept-ci`，再尝试 X11 点击脚本；缺 `DISPLAY` / `PIGGY_PKG` / `PIGGY_TEMPLATE` / `PIGGY_HELPERS` 时打印 `[SKIP] X11 acceptance: ...` 并以 0 退出。
- X11 脚本入口：`scripts/acceptance/run-all.sh`。

| 清单组 | CI 覆盖 | 仍需 X / 人工 |
| --- | --- | --- |
| 1 通知/免打扰 | 解析、范围、跨零点、起止相同 | `notify.sh` 实发日志 |
| 2 托盘 | 无 | SNI 菜单、1×1 隐藏、恢复、退出 |
| 3 开机自启 | `.desktop` 字段单测 | UI 开关写入/删除 |
| 4 头像 | 裁剪、格式/大小、尺寸、清理单测 | 内置款/本地图 UI、原生文件选择器 |
| 5 番茄 | 奖励、状态恢复、工作/休息互斥、结算幂等 | `pomodoro.sh` 完整 UI 周期 |
| 6 更新/回滚 | 版本、签名、SHA/大小、attempt/rollback 状态机 | UI 文案、真实安装/回滚 |

CI job 名称：`acceptance`；本地对应 `make accept-ci`。
