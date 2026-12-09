# 已知限制（如实清单，2026-12-09）

## 明确未做 / 未达标

- **搏斗动画**：圆盘/竖条/拉扯为静态进度形态，点击后数值跳变；
  指针缓动、绳索抖动等 tween 未实现。
- **3 人房间**：房间桌面槽位支持 3 人，但验收只实拍过 2 人同房。
- **真实旧档**：存档迁移只用合成样本（v4/v7/v10/v13/v15 + 5 类坏档）演练过，
  没有拿真实玩家旧档副本跑；未知字段靠 `legacy_opaque` 保底不丢。
- **AppImage**：未提供。本机无 `appimagetool`/`linuxdeploy`，且纪律禁止 sudo/装包；
  等价方案是自包含目录 + `run.sh` + tar.gz（见 PLAY-GUIDE.md）。
  打 AppImage 需要装 appimagetool 与 linuxdeploy（或提供 AppRun 工具链）。
- **独显 RSS**：Wayland 场景在独显路径内存未压测达标，默认走集显低功耗路径。
- **Wayland 帧时间**：场景 60/144Hz 真实帧率验收未完全达标（VM llvmpipe 数据为主），
  面板 Xvfb 144 锁帧通过。
- **房间动作立绘**：远端猪只有 idle 一张，没有按动作切换 eat/bathe/play。
- **皮肤动作帧**：13 款均为 idle 单张；自定义 ZIP 皮肤的其余动作按玩家包自带。
- **Windows/macOS**：不在本包范围，Linux x86_64 only。
- **自动更新服务器**：包内 `piggy.update.json` 为 play 本地清单，未发布到任何通道；
  更新检查在本机无服务器时只会提示失败，不影响离线试玩。

## 操作提醒

- 试玩请用隔离存档目录（`PIGGY_SAVE_DIR=$PWD/save-data`），不要指向现有存档。
- 222 冒烟在 Xvfb + lavapipe 软件渲染下完成，性能数字不能代表真实 GPU。
