# M1.1 面板外壳与主屏骨架

日期：2026-12-02  
状态：M1.1 外壳与主屏、M1.2 状态页、M1.3 存档只读接入、M1.4 居民卡只读、M1.5 背包货架只读、M1.6 物品使用/照顾闭环（内存态）、M1.7 共享 TextField/居民卡编辑、M1.8 编辑写回存档、M1.9 设置页/背包写回、M1.10 状态写回/备份清理/重试、M1.11 商店/购买/音效、M1.12 六货架/购买数量、M1.13 图鉴五分区、M1.14 图鉴详情、M1.15 学习面板、M1.16 打工面板、M1.17 番茄钟骨架、M1.18 旅行面板、M1.19 皮肤面板、M1.20 钓鱼面板、M1.21 扩展页、M1.22 扩展开关写回、M1.23 番茄钟结算、M1.24 换肤写回、M1.25 学习上课写回、M1.26 打工上工写回、M1.27 旅行出发写回、M1.28 纪念品出售写回、M1.29 旅行计时/活动中状态、M1.30 旅行召回、M1.31 离线结算、M1.32 学习/打工离线结算、M1.33 兴趣课离线结算、M1.34 应用内学习计时、M1.35 应用内打工计时、M1.36 应用内兴趣课计时、M1.37 设置收尾、M1.38 自动钓鱼、M1.39 桌面设置项、M1.40 手动钓鱼搏斗、M1.41 鱼获出售/喂食、M1.42 鱼获尺寸价格、M1.43 鱼饵/鱼竿难度、M1.44 鱼饵选择与鱼竿购买、M1.45/46 钓点与快捷补饵、M1.47 鱼种独立尺寸难度、M1.48 逃脱概率曲线、M1.49 鱼获详情卡、M1.50 对话气泡骨架、M1.51 状态页气泡、M1.52 场景气泡、M1.53 自动换句/点击触发、M1.54 圆角气泡、M1.55 场景心情读存档、M1.56 气泡阴影/出现动画、M1.57 换句重新弹入/浮动、M1.58 对话输入/本地回复、M1.59 场景动作事件联动、M1.60 小猪尺寸设置、M1.61 更新检查、M1.62 诊断导出、M1.63 HTTP 更新源与下载校验、M1.64 场景→面板回传、M1.65 场景动作写回、M1.66 无面板时场景直写、M1.67 单实例锁与 PID 校验、M1.68 OS flock 与 SIGTERM 清理、M1.69 Windows 锁实现、M1.70 动作冷却、M1.71 面板侧限流、M1.72 事件 HMAC 来源校验、M1.73 每进程 Ed25519 签名、M1.74 nonce/时间窗重放缓存、M1.75 持久化 nonce 账本、M1.76 只追加签名账本、M1.77 窗口位置记忆、M1.78 自动监听窗口移动、M1.79 原生 X11 移动、M1.80 面板统计页

## 范围

- 新 crate `crates/piggy-ui`：冻结旧面板的令牌，提供可复用组件。
- `apps/piggy-gpui`：292px 透明无边框窗口、主屏、页面路由。
- 所有 13 个旧 App 都保留入口；9 个在首页，4 个在第二页。
- 除主屏外，各 App 先显示统一占位页（返回键可用）。

## 组件

| 组件 | 旧实现 | 当前 |
|---|---|---|
| ThemeTokens | `css-base.js` / `css-tiles.js` | `piggy_ui::theme`：颜色、圆角、间距、tile 调色板、阴影 |
| PanelShell | `.dp-card` | `panel_shell()`：292px、20px 圆角、2px 浅边框、`0 8px 24px` 阴影 |
| ScrollArea | `.dp-content` | `panel_content()`：12/13px 内边距、纵向滚动、稳定 id |
| AppHeader | `.dp-drill` | `app_header()`：26px 圆形返回键、emoji 标题、右侧 info |
| TileGrid/Tile | `.dp-tiles` / `.dp-tile` | `tile_grid()` / `tile()`：3 列、10/8px gap、50px 方块、悬停加深阴影 |
| SectionTitle | `.dp-title` | `section_title()`：11px 粗标题 + 10.5px 右值 |
| KeyValueRow | `.dp-row` | `key_value_row()`：11px 左标签 + 粗体右值 |
| EmptyState | `.dp-empty` | `empty_state()`：一行 10.5px 灰字 |
| Meter | `.dp-meter` | `meter()` / `labelled_bar()`：9px 药丸轨道，四种填充色 |
| Button/ActionArea | `.dp-btn` / `.dp-actions` | `button()` / `action_area()`：11px/700 药丸按钮，2 列 8px gap |

## 窗口行为

- 透明背景，`WindowDecorations::Client`，X11 服务端标题栏已去掉。
- 高度随内容收缩：主屏 337px，占位页 120px（旧面板最小高度）。
- 主屏 13 个入口：状态、居民卡、图鉴、换肤、学习、打工、商店、旅行、背包、番茄钟、钓鱼、扩展、设置。
- 第二页通过底部 9px 圆点切换；页数固定为 2。
- 内置 Noto Color Emoji（OFL），不依赖系统 emoji 字体。

## 验证

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`：`piggy-core` 18 lib + 2 integration，`piggy-ui` 2，`piggy-gpui` 2。
- Ubuntu 24.04 CI 产物 `piggy-panel-linux-x86_64`，在 `piggy-vm` 的 GNOME/XWayland 实跑。
- 用 XTest 点击第一个 tile（256,160）进入状态占位页，再点返回（226,125）回主屏；截图见 `m1-panel-home.png`、`m1-panel-app.png`。
- 验证前已把 VM 的 `~/.fonts/NotoColorEmoji.ttf` 移走并 `fc-cache`，确认 emoji 来自内置字体。

## 已知缺口

- **窗口定位**：GNOME 忽略 GPUI 启动时的 X/Y 请求；本次截图用 `wmctrl` 移到 (200,100)。正式双窗口外壳需要在应用内做 X11 ConfigureWindow / `_NET_WM_STATE_ABOVE`（M1.x）。
- **阴影裁切**：窗口与卡片同宽高，`0 8px 24px` 的阴影在窗口边缘被裁掉。若要保持 1:1，需要在窗口内给卡片留透明外边距，并同步修正定位偏移。
- **数据是演示值**：`PanelView::demo()`（猪猪 Lv.1、500 金币），尚未接 `SaveStore`。
- **App 页面是占位**：除主屏外只验证路由/返回/高度，内容迁移从 M1.2 状态页开始。
- 60Hz 仍按合同延期到 alpha 最终验收前。

## 下一步

M1.28：设置页收尾或纪念品出售/旅行计时。

## M1.2 状态页

- 等级：`piggy_core::growth` 冻结旧曲线（122 × L²，Lv1..60），等级、百分比、距下一级、称号全部由核心计算。
- 五条：等级、饱食、心情、清洁、健康；轨道 9px，填充色按旧版黄/粉/青/绿。
- 三维、体重、签到一行；底部 2×2 照顾按钮（喂食、洗澡、玩耍、摸摸）。
- 照顾按钮暂时只弹一条信息横幅，说明后续会跳到背包对应货架；横幅出现时窗口高度增加 39px，关闭页面时复位。
- 截图：`m1-panel-status.png`、`m1-panel-status-notice.png`。

## 测试

- `piggy-core`：23 lib + 2 integration；新增等级边界/进度/满级/称号 5 条。
- `piggy-ui`：2；`piggy-gpui`：3（含状态页高度变化）。
- VM 实测：主屏点击状态 tile → 状态页（292×405）；点喂食 → 横幅出现（292×444）；返回主屏高度复位。

## M1.3 存档只读接入

- 启动时读取 native 存档，查找顺序：`PIGGY_SAVE_DIR` → `$XDG_DATA_HOME/piggy` → `~/.local/share/piggy`。
- 只读 `piggy.save.json`，文件缺失或损坏时回退演示数据；本模块不写回存档。
- 映射：名字、金币、成长值、饱食/心情/清洁/健康、三维、体重、签到天数（旧 `daily.signIn.index % 7 + 1`）。
- 等级和称号由 `piggy-core::growth` 从成长值计算，不信任存档里的旧等级字段。
- 签名/性格/生日等居民卡字段还没有映射，留给 M1.4。
- 截图：`m1-panel-save-home.png`（团子 Lv.6 / 4321 金币）、`m1-panel-save-status.png`。

## 测试补充

- `piggy-gpui` 4 条：主屏分页、App 元数据、native 存档映射、状态页高度变化。
- VM 实测：`PIGGY_SAVE_DIR=/home/z/piggy-save-test` 启动后主屏显示存档里的团子/金币，状态页显示 55/66/77/4-5、三维 3/2/1、2.4 kg、第 4/7 天。

## M1.4 居民卡（只读）

- 新 `piggy-core::profile`：12 种性格及默认口头禅/签名、12 星座起止表、生日校验、阶段名（纸盒/幼年/青年/成年）。
- 卡片布局：72px 头像框（阶段 emoji）、名字、Lv/称号、阶段；生日、星座、性格、口头禅、签名五行；“养了 N 天 · 证书 · 纪念品 · 毕业”页脚。
- 档案映射：出生日期缺失时用 `bornAt` 的本地月/日；证书 = 兴趣 ≥5 的门数；纪念品 = 数组长度；毕业 = 课程数跨过 9/20/40/95 的次数。
- 卡片背景用固定 1.5px 暖色点阵近似旧版两层 CSS 点底（GPUI 0.2 没有渐变背景）；页脚用虚线。
- 本模块只读：铅笔编辑、性别符号、真实猪立绘（当前用阶段 emoji）留到后续；没有写回存档。
- 截图：`m1-panel-card.png`（团子 Lv.6、9 月 30 日、天秤座、元气、养了 2 天/证书 1/纪念品 1/毕业 2）。

## M1.5 背包货架（只读）

- 新 `piggy-core::items`：从旧 `shop.js` 生成 66 条食物/洗浴/玩具/鱼饵目录（key/label/emoji/kind），未知 key 在 UI 侧跳过。
- 背包页：食物/洗浴/玩具/鱼饵四个 chip（带数量）、3 列物品格、右上角 ×N 角标；高度按货架行数收缩（168px + 每多一行 81px）。
- 状态页“喂食/洗澡/玩耍”现在跳到背包对应货架，返回键回到状态页；“摸摸”仍只弹提示。
- 本模块只读：物品不可使用、不写回存档；药品/晋升货架、背包顶部状态条、物品使用弹窗留到后续。
- 截图：`m1-panel-bag.png`（食物货架：苹果 ×3、面包 ×1、奶油蛋糕 ×1）。

## M1.6 物品使用与照顾闭环（内存态）

- 背包物品可点：食物/洗浴/玩具按目录里的 satiety/happiness/cleanliness 改当前四维，数量 -1；球是默认玩具，不消耗；鱼饵点击提示去钓鱼页。
- 状态页“摸摸”直接 +10 心情；喂食/洗澡/玩耍进背包对应货架，用完后返回状态页能看到条变化。
- 背包使用后弹 Info 横幅（例：🍎 苹果：饱食 +22 · 心情 +3），窗口按 notice 增高 39px；物品用空后货架行数减少，窗口同步收缩。
- 全部只改内存，不写 `piggy.save.json`；重开回到存档值。冷却、饱食上限之外的反作用、体重变化、使用动画都未接。
- 截图：`m1-panel-bag-use.png`、`m1-panel-pet.png`。
- **居民卡铅笔编辑未做**：需要先做一个支持 IME/选区/剪贴板的 `TextField`，当前 GPUI 0.2 没有内置输入框；留到 M1.7，不能只用 key_down 拼英文。

## M1.7 共享 TextField 与居民卡编辑

- `piggy-ui::TextField`：单行输入，grapheme 级左右移动、Shift 选区、Ctrl+A/C/X/V、Home/End、鼠标拖动选区、IME 组合文本（marked range 下划线）、max_chars。
- 键盘绑定在应用启动时注册：backspace/delete/left/right/shift-left/shift-right/ctrl-a/ctrl-v/ctrl-c/ctrl-x/home/end。
- 居民卡名字、口头禅、签名旁加铅笔按钮；编辑时显示输入框 + 好/算了，提交只改内存，取消回退。
- 输入长度沿用旧上限：名字 5、口头禅 6、签名 24（字符数，不是 UTF-16 单元）。
- VM 实测：名字“团子”清空后输入“momo”提交成功；口头禅“嘿嘿”→“yay”提交成功；取消按钮能把“momo”回退为“团子”。截图：`m1-panel-textfield.png`、`m1-panel-card-edit.png`、`m1-panel-catchphrase-edit.png`。
- 仍缺：撤销/重做、双击选词、Enter 提交、输入法候选窗位置细调；居民卡编辑还没有写回存档。

## M1.8 居民卡编辑写回存档

- `SaveStore::write_native_with_backup()`：先校验，再把旧 `piggy.save.json` 复制到 `backups/piggy.save-v1-<ms>.json`，然后走原有 temp→fsync→rename 原子写；写失败把备份复制回 native 路径并返回错误。
- 应用保留启动时读到的 `NativeSave` 与 `SaveStore`；提交名字/口头禅/签名时先克隆存档改 `pig` 字段，写成功后才替换内存和 UI，写失败 UI 不变并显示错误。
- 卡片页现在会显示保存结果横幅：成功是“已保存到 piggy.save.json（旧档已备份）”；没有存档时提示“已改（没有找到可写入的存档）”。
- 测试：`write_with_backup_keeps_the_previous_file`、`failed_write_rolls_back_to_the_backup`（把目录设为只读，让写失败，断言 native 未变、备份保留）、`invalid_native_write_does_not_touch_the_file`。
- VM 实测：编辑名字“团子”→“momo”，保存后 native JSON 为 `momo`，`backups/` 出现 `piggy.save-v1-<ms>.json`；杀进程重启后居民卡仍显示 `momo`。截图：`m1-panel-save-write.png`、`m1-panel-save-restart.png`。
- 仍只写居民卡三个字段；物品使用、状态变化仍只在内存。失败横幅/重试入口和自动备份清理策略留到后续。

## M1.9 设置页与背包写回

- 设置页：音效（本机偏好，M1 未接声音输出）、时间倍率（1×/12×/30×/60×）、离线自动照顾开关。
- 时间倍率写 `pig.timeScale`，离线喂食写 `pig.isOfflineFeedEnabled`，复用 `write_native_with_backup`；成功后横幅提示，失败回滚并显示错误。
- 背包物品使用现在写回：`pig.satiety/happiness/cleanliness` + `owner.inventory`；先改存档克隆，写成功后才更新 UI；鱼饵仍提示去钓鱼页。
- 设置页高度 300，最后一项去掉了多余虚线；开关/分段控件进了 `piggy-ui`。
- VM 实测：时间倍率保存为 `60`、离线喂食保存为 `false`，重启设置页仍显示 60×/关；背包用苹果后 native JSON 为 `satiety=77`、`happiness=69`、`apple=2`，重启状态页仍是 77%/69%。截图：`m1-panel-settings.png`、`m1-panel-bag-write.png`、`m1-panel-bag-restart.png`。
- 仍缺：音效实际输出、摸摸/状态变化写回、备份清理与重试入口。

## M1.10 状态写回、备份清理与失败重试

- 状态页“摸摸”现在写回 `pig.happiness`；失败时 UI 不变，提示里带“重试保存”按钮。
- 所有写存档操作统一走 `PendingChange` + `write_candidate`：成功才应用 UI；失败把 `NativeSave` 候选和变更留在内存，重试成功后一次应用。
- `SaveStore::backup_files()` / `prune_backups(keep)`：只清理 `piggy.save-v*.json`，保留最近 10 份；设置页“备份”块显示当前份数并可手动清理。
- 重试按钮出现时提示区高度 70px（普通提示 39px），避免按钮把面板撑破。
- VM 实测：把存档目录设为只读后摸猪，出现 `Permission denied` + 重试；改回可写点重试，`happiness` 从 66 写为 76；备份从 12 份清理到 10 份。截图：`m1-panel-save-fail.png`、`m1-panel-retry-success.png`、`m1-panel-settings-backup.png`。
- 仍缺：音效实际输出、离线结算写回、备份清理确认弹窗。

## M1.11 商店、购买写回与音效输出

- `piggy-core::items` 增加 `price`，仍是旧 `shop.js` 的 67 条目录；商店只展示价格 >0 的食物/洗浴/玩具/鱼饵。
- 商店页：四货架 chip、3 列物品格、价格行、已有数量角标；点物品直接买一件。
- 购买走 `PendingChange::Purchase`：检查金币、扣金币、库存 +1，保存仍复用原子写 + 备份 + 失败重试。
- 音效：内置 `assets/click.wav`，打开音效后购买/摸摸/用物品/开音效会尝试 `pw-play` → `paplay` → `aplay`，失败静默；音效偏好仍只在本机内存。
- VM 实测：商店买苹果，金币 `4321→4315`、库存 `3→4`，native JSON 已写入；提示“买了 🍎 苹果（-6 金币，已保存）”。VM 的 `pw-play`/`aplay` 播放测试退出 0（无听感验收）。截图：`m1-panel-shop.png`、`m1-panel-shop-buy.png`。
- 仍缺：药品/晋升/装扮货架、购买数量选择、多种音效与音量、音效偏好持久化。

## M1.12 商店六货架与购买数量

- 商店改成旧版两层：第一层 6 个货架方块（食物/洗浴/玩具/鱼饵/药品/晋升），第二层才是货。
- `piggy-core::items` 增加到 90 条：补 20 种疾病药 + 百草丹 + 王冠 + 恶魔契约，带 price。
- 点商品先出数量条：`- / 数量 / + / 总价 / 买 / 算了`，数量 1–99；确认后才扣金币和写存档。
- 晋升商品已拥有时点击只提示“已拥有”，不重复创建数量条。
- VM 实测：苹果 ×2，金币 `4321→4309`、库存 `3→5`，提示“买了 🍎 苹果 ×2（-12 金币，已保存）”；药品、晋升货架截图见下。
- 截图：`m1-panel-shop-shelves.png`、`m1-panel-shop-medicine.png`、`m1-panel-shop-promotion.png`、`m1-panel-shop-quantity.png`。
- 仍缺：装扮/复活/体型药货架；药品使用与治疗逻辑；购买数量上限按金币动态收紧。

## M1.13 图鉴五分区（只读）

- 新 `piggy-core::dex_catalog`：形态 2、皮肤 13、鱼类 100 条（从旧 `evolution/skins/fish` 生成）。
- 图鉴首页五个分区：形态、皮肤、鱼类、道具、纪念品；每格显示已解锁/总数。
- 分区页：3 列格子，已解锁显示名称/emoji/数量角标，未解锁显示“未知{分区}”+🔒并降透明度；道具复用 90 条商品目录。
- 数据来自 `owner.dex` 的 forms/skins/fish/items/souvenirs 映射；纪念品没有静态表，显示存档里的 label/emoji。
- VM 团子档注入 dex 后实测：形态 1/2、皮肤 2/13、鱼类 2/100、道具 2/90、纪念品 1/1；鲫鱼 ×3、苹果 ×4、王冠形态解锁、恶魔形态锁定。截图：`m1-panel-dex.png`、`m1-panel-dex-forms.png`、`m1-panel-dex-fish.png`、`m1-panel-dex-items.png`。
- 仍缺：图鉴详情页、真实立绘/鱼图、成就分区、皮肤套用。

## M1.14 图鉴详情页（只读）

- 任意图鉴格子可点进详情：形态/皮肤/鱼/道具/纪念品共用一套详情卡。
- 详情显示：大图标、名称、已收录/未解锁、描述、分类、获得次数、来源；鱼类多一行稀有度（中文：普通/少见/稀有/传说）。
- 未解锁显示“🔒 未知{分区}”、0 次、占位描述；分类和来源仍展示。
- 形态/皮肤描述与来源来自静态目录；道具描述自动生成“类别 + 售价”；纪念品读存档 label/description。
- VM 实测：猪猪王（1 次、加冕·王冠）、恶魔猪（未解锁、0 次）、鲫鱼（3 次、河流、普通）。截图：`m1-panel-dex-detail-king.png`、`m1-panel-dex-detail-locked.png`、`m1-panel-dex-detail-fish.png`。
- 仍缺：真实立绘/鱼图、详情里的皮肤套用、成就分区。

## M1.15 学习面板（只读）

- 新 `piggy-core::school`：9 门课（语文/数学/政治/音乐/艺术/礼仪/体育/劳技/武术）+ 5 个学段（小学/中学/大学/研究生/学无止境）。
- 学习页按科目列 9 行：科目图标、名称、当前课程次数、下一节课所在学段、时长、学费、主属性/副属性收益。
- 数据来自 `pig.lessons`；总课时显示在页头；本模块只读，不上课、不扣学费。
- VM 团子档注入 `chinese=20, mathematics=8, art=40, pe=3, wushu=95`：总 166 节；语文大学 45 分钟/60🪙/+3智力+1魅力，艺术研究生 60/120/+4魅力+2智力，武术学无止境 60/150/+5武力。截图：`m1-panel-study.png`。
- 仍缺：上课动作/扣学费/涨属性/课程计时、兴趣课、学段筛选。

## M1.16 打工面板（只读）

- 新 `piggy-core::jobs`：33 个职业，含职业名/emoji/主属性/时长/报酬/饱食/清洁消耗/门槛摘要。
- 打工页：全部/武力/魅力/智力四个筛选 chip；职业行显示报酬、时长、主属性、饱食/清洁消耗、等级+课程门槛。
- 页头显示“33 / 33 · 只读”；明确注明班次消耗为饱食/清洁（旧版数据）。
- VM 实测：搬砖 Lv.1 +40🪙/30分钟/武力/-6饱食/-4清洁；送外卖 Lv.5·体育3节；木匠 Lv.6·劳技9节。截图：`m1-panel-work.png`。
- 仍缺：出发/计时/结算、门槛勾叉详情、短班、职业外观解锁。

## M1.17 番茄钟骨架

- 番茄钟页：15/25/45/60 分钟四选项，25 分钟高亮；点选启动本地倒计时。
- 运行态：大倒计时 `MM:SS`、总分钟、放弃按钮；每秒刷新，完成时今天完成 +1。
- 统计条：今天完成 N 个、奖励文案 +8🪙/+6💗；本模块不结算、不写存档。
- VM 实测：15 分钟启动后 3 秒显示 `14:57`；空态和运行态截图见下。
- 截图：`m1-panel-pomodoro-idle.png`、`m1-panel-pomodoro-running.png`。
- 仍缺：到点结算金币/心情、休息计时、浏览器通知/系统通知、自定义时长、重启续跑。

## M1.18 旅行面板（只读）

- 新 `piggy-core::travel`：15 个目的地，含时长/花费/心情/饱食消耗/纪念品数量/最高稀有度/职业前置。
- 旅行页按目的地列 15 行：名称、时长、金币、心情收益、饱食消耗、纪念品数量与最高稀有度；太空站标注“需 当过宇航员”。
- 页头“15 地点 · 只读”，注明出发/结算待接。
- VM 实测：公园 15 分钟/15🪙/心情+5/纪念品3 普通；名山大川 180 分钟/200🪙/心情+16/纪念品4 传说。截图：`m1-panel-travel.png`。
- 仍缺：出发/旅行计时/纪念品掉落与出售、锁定期判断。

## M1.19 皮肤面板（只读）

- 列默认小猪 + 13 个内置皮肤 + 存档里的自定义皮肤；显示当前/可用/职业解锁状态。
- 职业皮肤用 `dex.skins` 判断是否解锁；未解锁显示“🔒 职业解锁”。
- VM 团子档当前 `mint`，chef 已通过 dex 解锁，astronaut 锁定，自定义“测试皮肤”在列表里；头部 12/15。截图：`m1-panel-skins.png`。
- 仍缺：换肤动作、真实立绘、自定义皮肤导入/落点校准。

## M1.20 钓鱼面板（只读）

- 新 `piggy-core::fishing`：4 个钓点（小河/湖/海边/夜潭）和 4 根鱼竿（竹竿/碳素/专业/传说）。
- 钓鱼页显示钓点价格与当前钓点、鱼竿价格与当前竿、鱼类图鉴进度；页头 `2/100 鱼类·只读`。
- 数据读 `pig.fishing.spot/rod` 和 `owner.dex.fish`。
- VM 团子档：当前小河、竹竿；湖 1500🪙、海边 4000🪙、夜潭 9000🪙。截图：`m1-panel-fishing.png`。
- 仍缺：抛竿/等待/搏斗/鱼篓/自动钓鱼/买竿买钓点。

## M1.21 扩展页（只读）

- 新 `piggy-core::extensions`：两个内置扩展（番茄钟、钓鱼）。
- 扩展页分「已安装 / 未安装」两组；每项显示 emoji、名称、内置标记、说明、启用状态（开/关/未安装）。
- 安装状态读 `owner.extensionsRemoved`；启用状态读 `owner.extensions`。
- VM 档标记 fishing 已移除：番茄钟已安装/开、钓鱼未安装；页头 1/2·只读。截图：`m1-panel-extensions.png`。
- 仍缺：安装/更新/开关/删除动作、在线扩展目录、下载、导入 ZIP。

## M1.22 扩展开关/安装/移除写回

- 扩展页现在可交互：已安装扩展有开关和「移除」，未安装扩展有「安装」。
- 开关写 `owner.extensions[key]`，安装/移除写 `owner.extensionsRemoved`，统一走 `PendingChange::Extensions` + 原子写 + 备份 + 失败重试。
- 成功横幅显示“番茄钟已关（已保存）”；失败保留候选并给重试按钮。
- VM 实测：番茄钟从开→关，native `extensions.pomodoro=false`；钓鱼从移除→安装，`extensionsRemoved=[]`、`extensions.fishing=true`。截图：`m1-panel-extensions-toggle.png`、`m1-panel-extensions-install.png`。
- 仍缺：在线扩展目录、下载、更新、删除确认、扩展数据清理。

## M1.23 番茄钟结算

- 倒计时到 0 结算：金币 +8、心情 +6（上限 100），写回 `owner.coins` / `pig.happiness`，复用 `PendingChange` + 原子写 + 备份 + 失败重试。
- 每完成一个番茄只结算一次；`PomodoroState::mark_settled` 做幂等保护，重复 tick 不再加钱。
- 页内横幅显示“完成一个番茄：+8🪙 · +6💗（已保存）”；今日完成 +1。
- 写失败保留候选 + 变更，横幅带「重试保存」。
- VM 用 `PIGGY_POMODORO_TEST_SECONDS=2` 启动 15 分钟选项，2 秒后到点，不真等 25 分钟：金币 4321→4329、心情 66→72；再等 2 秒仍为 4329/72，确认幂等。截图：`m1-panel-pomodoro-result.png`。
- 仍缺：休息计时、系统通知、运行中番茄重启续跑、今日完成持久化。

## M1.24 换肤动作（写回）

- 已解锁皮肤有「使用」按钮，当前皮肤显示「使用中」；职业皮肤未解锁不可点。
- 点使用后写 `pig.skin`，走 `PendingChange::Skin` + 原子写 + 备份 + 失败重试；成功后立即标记使用中，居民卡头像改为皮肤 emoji。
- 失败保留候选并显示「重试保存」。
- 单测：成功写 save、失败保留候选且 UI 不变、default/内置/职业/custom 解锁判断。
- VM 实测：当前薄荷 → 默认小猪，native `pig.skin=default`，提示「已换上 默认小猪（已保存）」。截图：`m1-panel-skins-before.png`、`m1-panel-skins-after.png`。
- 仍缺：真实皮肤立绘、自定义皮肤导入、形态优先显示联动。

## M1.25 学习上课写回

- 学习页每门课加「上课」按钮；金币不足 / 饱食 <15 / 健康 ≤1 时禁用并显示原因（金币不足显示差额）。
- 点了：扣当前学段学费、`pig.lessons[科目] +1`、主属性 +gain、副属性 +secondaryGain；走 `PendingChange::Study` + 原子写 + 备份 + 失败重试。
- 成功后页头总课时/金币即时刷新，行内课时和收益更新；失败保留原值并给重试按钮。
- VM 实测：语文 20 节、4321🪙、智力3/魅力2/武力1；点「上课」后 21 节、4261🪙、智力6/魅力3/武力1，提示“上完语文第21节：+3智力/+1魅力（已保存）”。截图：`m1-panel-study-before.png`、`m1-panel-study-after.png`。
- 仍缺：真实课程计时/活动中状态、毕业礼物、饱食/心情消耗、等级门槛（旧表没有额外等级门槛）。

## M1.26 打工上工写回

- 每个岗位加「上工」按钮；等级、课程、九门/任意门、证书、健康、饱食不满足时禁用并显示原因（等级/课程/证书/太饿等）。
- 点了：金币 +job.coins、饱食 +job.satiety、清洁 +job.cleanliness；走 `PendingChange::Work` + 原子写 + 备份 + 失败重试。
- 成功后页头金币、行内消耗即时更新；失败保留原值并给「重试保存」。
- 单测：工作门槛（等级/健康/饱食）与 Work 变更应用；`jobs` 表结构化门槛。
- VM 实测：搬砖前 4261🪙 / 饱食55 / 清洁77；上工后 4301🪙 / 饱食49 / 清洁73，提示「上工搬砖：+40🪙 · 饱食-6 · 清洁-4（已保存）」。截图：`m1-panel-work-before.png`、`m1-panel-work-after.png`。
- 仍缺：真实班次计时/活动中状态、短班、属性加成/报酬百分比、职业外观解锁。

## M1.27 旅行出发写回

- 每个目的地加「出发」按钮；金币不足 / 健康太弱 / 太饿 / 太空站未解锁（需当过宇航员）时禁用并显示原因。
- 点了：金币 -cost、心情 +happiness、饱食 +satiety；按 trip.souvenirs 数量把最高稀有度纪念品加入 `owner.souvenirs`，并写入 `owner.dex.souvenirs`。
- 走 `PendingChange::Travel` + 原子写 + 备份 + 失败重试；页头新增金币/心情/饱食/纪念品四项统计，成功后立即刷新。
- 单测：金币/饥饿/宇航员门槛、Travel 变更应用（四值 + 纪念品数量 + dex）。
- VM 实测公园：出发前 4301🪙/66💗/49🍚/1🧳；出发后 4286🪙/71💗/46🍚/4🧳，dex ginkgo count=3，提示“去了公园：-15🪙 · 心情+5 · 饱食-3 · 纪念品+3（已保存）”。截图：`m1-panel-travel-before.png`、`m1-panel-travel-after.png`。
- 仍缺：旅行计时/活动中状态、纪念品出售、真实纪念品掉落随机。

## M1.28 纪念品目录与出售写回

- `piggy-core::travel` 落旧版 15 个目的地、52 件纪念品全表（key/emoji/label/rarity/story/price）；新增 `souvenir_by_key`、`best_rarity`、`pick_souvenir`（70/25/5 稀有度权重，在本目的地目录内随机）。
- 旅行出发改为随机带回 1 件（替换 M1.27 的固定 sample + 一次 +3）；仍写 `owner.souvenirs` 与 `owner.dex.souvenirs` 的 count/firstAt。
- 旅行页新增「纪念品」列表：emoji / 名称 / 稀有度 + 「卖掉 +N🪙」；卖出移除该条、金币 +price、`owner.stats.sales +1`，dex 发现数不动；走 `PendingChange::SellSouvenir` + 原子写 + 备份 + 失败重试。
- 兼容旧存档：字符串条目（如 `"shell"`）和 emoji/label 写反的旧对象都按 key 查目录展示与定价。
- 单测：15/52 目录与价格、随机 pick 在目录内、卖出金币/移除/dex 不变、未持有/不在目录拒绝、写失败保留 retry 候选且 view 不变、旧字符串条目可卖。
- VM 实测：卖出「🐚 一枚海螺」前 4286🪙 / 71💗 / 46🍚 / 4🧳；后 4606🪙 / 71💗 / 46🍚 / 3🧳，`owner.stats.sales` 缺省→1，`dex.souvenirs.ginkgo.count` 仍为 3。截图：`m1-panel-souvenir-before.png`、`m1-panel-souvenir-after.png`。
- native JSON 差异：`owner.coins 4286→4606`、`owner.souvenirs` 4→3（移除 `"shell"`）、`owner.stats.sales 0→1`；`owner.dex.souvenirs` 不变。
- 仍缺：旅行计时/活动中状态、批量出售/价格波动、真实概率测试与掉落动画、纪念品详情页。

## M1.29 旅行计时与活动中状态

- `piggy-core::travel` 新增 `TripActivity`：开始/结束时间、目的地、费用与收益；`from_value` 兼容旧存档（缺失 `endsAt` 时按 `startedAt + minutes` 推算，非 trip 活动返回 None）。
- 出发写回 `pig.activity = {kind:"trip", key, ..., startedAt, endsAt}`；金币/心情/饱食仍在出发时结算，纪念品改为到期再随机掉落。
- 旅行页显示「旅途中 · 目的地 · mm:ss 后回来」，所有「出发」按钮禁用并显示「旅途中」；到期自动结算 1 件随机纪念品并写回 `owner.souvenirs` + `owner.dex.souvenirs`，清除 `pig.activity`。
- 应用内用 1 秒 tick 计时；重启后若存档仍有活动，进入面板会自动接管。已到期但未结算时，页面额外给「结算」按钮，作为明确的手动入口。
- 测试：core 活动 round-trip/旧存档补 endsAt/到期判断；gpui 活动门槛、Travel 变更应用与清除。
- VM 用 `PIGGY_TRAVEL_TEST_SECONDS=6`：出发前 4606🪙/71💗/46🍚/3🧳；出发公园后 4591🪙/76💗/43🍚/3🧳 + `pig.activity=trip park`；6 秒后 4591🪙/76💗/43🍚/4🧳，`pig.activity=null`，`dex.souvenirs.ginkgo.count=4`，提示「从公园回来：带回「银杏叶」⚪普通（已保存）」。截图：`m1-panel-travel-timer-before.png`、`m1-panel-travel-timer-active.png`、`m1-panel-travel-timer-done.png`。
- 仍缺：旅行期间离线衰减/跨进程后台结算、召回退款、非旅行活动的兼容迁移、真实分钟级等待测试。

## M1.30 旅行召回（按剩余时间退款）

- `piggy-core::travel` 新增 `TripRefund` 与 `TripActivity::recall_refund(now)`：按未使用时间比例退回金币、撤回心情加成、恢复饱食；出发时全额、到期为零，四舍五入。
- 旅行页活动中状态新增「召回」按钮；点击先出确认条「召回「公园」？按剩余时间退：+X🪙 · -Y💗 · +Z🍚」，取消/确认召回。
- 确认后写回金币/心情/饱食并清 `pig.activity`，不发纪念品、不动 dex；走 `PendingChange::Travel` + 原子写 + 备份 + 失败重试。
- 单测：core 退款 100%/50%/1%/0%（按剩余时间）与四舍五入；gpui 召回变更应用、活动清除、纪念品保留。
- VM 实测（`PIGGY_TRAVEL_TEST_SECONDS=20`，约半程召回）：出发前 4591🪙/76💗/43🍚/4🧳；出发后 4576🪙/81💗/40🍚/4🧳；召回后 4582🪙/79💗/41🍚/4🧳，`pig.activity=null`，纪念品与 dex 未变，提示「提前召回：+6🪙 · -2💗 · +1🍚（已保存）」。截图：`m1-panel-travel-recall-before.png`、`m1-panel-travel-recall-active.png`、`m1-panel-travel-recall-confirm.png`、`m1-panel-travel-recall-after.png`。
- 仍缺：召回冷却/手续费、非旅行活动迁移、离线衰减与跨进程后台结算、真实分钟级等待测试。

## M1.31 旅行离线结算与离线衰减

- `piggy-core::offline::settle_offline(&mut NativeSave, now)`：
  - `pig.activity` 未到期保留；到期随机补 1 件纪念品写入 `owner.souvenirs` + `owner.dex.souvenirs`，并清 `pig.activity`。
  - 离线时长按 `pig.lastSeenAt`（旧存档 fallback `lastActiveAt`）到 now 计算；`satiety` 按 0.08/分钟、`happiness` 按 0.04/分钟衰减，再乘 `pig.timeScale`（默认 1）。
  - 仅当 `pig.isOfflineFeedEnabled != false` 时衰减；时钟回拨时 `elapsed_ms=0`，不产生负数或 panic。
  - 有变化时把 `pig.lastSeenAt=now`；面板每次成功写回也会 stamp `lastSeenAt`。
- 面板首帧运行一次（不只在旅行页），走 `PendingChange::Offline` + 原子写 + 备份 + 失败重试；Home 也显示横幅。
- 单测：未到期不动、到期补纪念品并清活动、开关关闭不衰减、timeScale 倍率生效、时钟回拨安全。
- VM 行程结算：m130 基线 4582🪙/79💗/41🍚/4🧳；出发公园 4567🪙/84💗/38🍚/4🧳 + `pig.activity=trip park`，6 秒测试时长下直接杀进程；16 秒后重启 → 4567🪙/84💗/38🍚/5🧳，`pig.activity=null`，`dex.balloonstring.count=1`，横幅「离开 16 秒：🎈 公园回来，带回「气球绳」⚪普通（已保存）」。截图：`m1-panel-offline-trip-active.png`、`m1-panel-offline-trip-home.png`。
- VM 衰减：把 `lastSeenAt` 改到 1 小时前、`timeScale=1`、`isOfflineFeedEnabled=true` → 饱食 38→33、心情 84→82，横幅「离开 60 分钟：饱食 -5 · 心情 -2（已保存）」，`lastSeenAt` 更新为启动时刻。截图：`m1-panel-offline-decay-home.png`。
- native JSON 差异（行程）：`pig.activity` 对象→null、`owner.souvenirs` 4→5（新增 balloonstring）、`owner.dex.souvenirs.balloonstring={count:1,firstAt:…}`、`pig.lastSeenAt` 更新；金币/心情/饱食不变（秒级离线衰减四舍五入为 0）。
- 仍缺：真正退出时刻的 lastSeen（当前用最后一次成功写回近似）、清洁/生病/死亡/自动照料等完整离线管线、非旅行活动迁移、真实长离线与系统时区测试。

## M1.32 非旅行活动离线结算

- `settle_offline` 现在解析 raw `pig.activity`：`kind=trip` 走旅行结算，`kind=study` 走课程结算，`kind=work` 走打工结算；只处理 `endsAt <= now`，未到期保留，未知 kind 不动。
- 学习：`pig.lessons[科目] +1`，按活动 `stage`（缺失则按当前课时推下一学段）加主/副属性，扣学段饱食/心情；对应 `owner.stats.courses/lessons` 尚未写（面板 M1.25 也不写）。
- 打工：金币 +job.coins（支持 `legacyCoins`/短班 `share`），饱食/清洁 +job 值，`owner.stats.jobs +1`、`coinsEarned += coins`。
- 结算后清 `pig.activity`；走启动 `PendingChange::Offline` + 原子写 + 备份 + 重试，Home 横幅显示结算摘要。
- 单测：到期学习（固定 stage）、到期打工（金币/饱食/清洁/stats）、未到期保留；原有旅行/衰减/开关/倍率/时钟回拨测试继续通过。
- VM 学习：m133 活动 `study chinese college` 到期，启动后 语文 21→22 节、智力 6→9、魅力 3→4、饱食 33→23、心情 82→79、金币不变、`activity=null`，横幅「离开 23 分钟：语文上完第22节（智力 +3、魅力 +1）（已保存）」。截图：`m1-panel-offline-study.png`。
- VM 打工：m134 活动 `work bricks` 到期，启动后金币 4567→4607、饱食 23→17、清洁 73→69、`stats.jobs=1`、`stats.coinsEarned=40`、`activity=null`，横幅「离开 30 分钟：搬砖回来：+40🪙 · 饱食-6 · 清洁-4（已保存）」。截图：`m1-panel-offline-work.png`。
- 仍缺：兴趣课/自动钓鱼等活动、应用内非旅行活动计时、旧版课程掉落/毕业礼/成长、真实退出时刻 lastSeen。

## M1.33 兴趣课离线结算

- `piggy-core::interests` 移植旧版 16 门兴趣课（key/label/emoji/trait/minutes/cost/gain/certificate），`CERTIFICATE_AFTER=5`。
- `settle_offline` 支持 `kind=interest`：到期后 `pig.traits[trait] += gain`、`pig.interests[key] += 1`、饱食 -4、心情 +3、`owner.stats.interests += 1`，清 `pig.activity`；第 5 次在横幅里提示拿到证书。
- 未到期保留；未知 key 原样保留，不清活动、不结算。
- 单测：到期摄影（charm 4→6、interests 4→5、sat 50→46、happy 50→53、stats.interests=1、证书）、未到期保留、未知 key 不动。
- VM 实测 m135：活动 `interest photography` 到期，启动后魅力 4→6、`pig.interests.photography` 4→5、饱食 17→13、心情 79→82、`stats.interests=1`、`activity=null`、金币不变，横幅「离开 33 分钟：📷 学完摄影：魅力 +2，拿到摄影证（已保存）」。截图：`m1-panel-offline-interest.png`。
- native JSON 差异：`pig.traits.charm 4→6`、`pig.interests.photography 4→5`、`pig.satiety 17→13`、`pig.happiness 79→82`、`pig.activity 对象→null`、`owner.stats.interests 0→1`；金币/纪念品/dex 不变。
- 仍缺：应用内非旅行活动计时、自动钓鱼、兴趣课开始/扣费/成长/掉落、旧版证书在 owner.interests 的兼容映射。

## M1.34 应用内学习活动计时

- `piggy-core::school::StudyActivity`：`kind=study` 的 subject/stage/startedAt/endsAt；`offline::settle_due_activity` 抽出到期活动结算入口，供启动离线与面板 tick 共用。
- 学习页「上课」改为：扣当前学段学费，写 `pig.activity={kind:"study", key, stage, startedAt, endsAt}`；不再立即加课时/属性。
- 页头下方显示「📚 上课中 · 语文 · mm:ss 后下课」，所有「上课」按钮禁用并显示「上课中」；到期由 1 秒 tick 调用 `settle_due_activity`，走 `PendingChange::Offline` 原子写，清 activity，横幅「语文第23节上完：智力 +3、魅力 +1（已保存）」。
- 应用重启读到未完成学习活动会继续计时；`PIGGY_ACTIVITY_TEST_SECONDS` 可把课程时长压到秒级（VM 用 6 秒）。
- 单测：`StudyActivity` round-trip/到期判断、`settle_due_activity` 不跑离线衰减、学习开始扣学费并写活动、Offline 变更清活动并应用课时/属性、学习门槛「上课中」。
- VM m136：语文 22 节、金币 4607、智力9/魅力4、饱食17/心情79；点「上课」后金币 4547、`activity=study chinese college` 6 秒、按钮全禁用；6 秒后语文 23 节、金币 4547、智力12/魅力5、饱食7/心情76、`activity=null`。截图：`m1-panel-study-activity-active.png`、`m1-panel-study-activity-done.png`。
- native JSON 差异：开始 `owner.coins 4607→4547`、`pig.activity null→study object`；到期 `pig.lessons.chinese 22→23`、`pig.traits.intel 9→12`、`charm 4→5`、`pig.satiety 17→7`、`pig.happiness 79→76`、`pig.activity object→null`。
- 仍缺：应用内打工/兴趣课计时、旧版课程掉落/毕业礼/成长、真实分钟级等待测试、自动钓鱼。

## M1.35 应用内打工计时

- `piggy-core::jobs::WorkActivity`（job/startedAt/endsAt）与 `job_by_key`；到期结算复用 `settle_due_activity` 的 work 分支。
- 打工页「上工」改为：门槛检查通过后写 `pig.activity={kind:"work", key, startedAt, endsAt}`，不再立即加金币/扣饱食清洁；页头显示「💼 打工中 · 搬砖 · mm:ss 后收工」，所有「上工」按钮禁用并显示「打工中」。
- 1 秒 tick 到期走 `settle_due_activity` → `PendingChange::Offline` 原子写，清 activity；横幅「搬砖收工：+40🪙 · 饱食-6 · 清洁-4（已保存）」。
- 重启读到未完成打工活动会继续计时；`PIGGY_ACTIVITY_TEST_SECONDS` 同样适用（VM 6 秒）。
- 上工只检查健康/饱食/等级/课程/证书门槛；饱食和清洁仍按旧版 `finishWork` 在收工时结算，不在开工时预扣。
- 单测：`WorkActivity` round-trip/到期、上工只写活动不改金币/饱食/清洁、Offline 清活动并应用班次收益、现有打工门槛测试。
- VM m137：搬砖前金币 4607、饱食17、清洁69、心情79、`stats.jobs=1`；上工后金币/四维不变、`activity=work bricks` 6 秒、按钮全禁用；6 秒后金币 4647、饱食11、清洁65、心情79、`stats.jobs=2`、`coinsEarned=80`、`activity=null`。截图：`m1-panel-work-activity-active.png`、`m1-panel-work-activity-done.png`。
- native JSON 差异：开始 `pig.activity null→work object`（金币/饱食/清洁不变）；到期 `owner.coins 4607→4647`、`pig.satiety 17→11`、`pig.cleanliness 69→65`、`owner.stats.jobs 1→2`、`coinsEarned 40→80`、`pig.activity object→null`。
- 仍缺：应用内兴趣课计时（M1.36）、打工属性加成/短班/职业外观/掉落、真实分钟级等待、自动钓鱼。

## M1.36 应用内兴趣课计时

- `piggy-core::interests::InterestActivity`（interest/startedAt/endsAt），到期复用 `settle_due_activity` 的 interest 分支。
- 学习页新增「🎯 16 门兴趣课」入口，进入 `Route::Interests`；16 门课程列表显示花费/时长/属性/进度（x/5、已拿证）。
- 兴趣课页「开班」：检查健康/饱食/金币，扣学费并写 `pig.activity={kind:"interest", key, startedAt, endsAt}`；页头显示「🎨 兴趣课中 · 摄影 · mm:ss 后下课」，所有「开班」按钮禁用并显示「学习中」。
- 1 秒 tick 到期走 `settle_due_activity` → `PendingChange::Offline` 原子写，清 activity；横幅「摄影下课：魅力 +2，拿到摄影证（已保存）」。
- 重启读到未完成兴趣课继续计时；`PIGGY_ACTIVITY_TEST_SECONDS` 同样适用。
- 单测：`InterestActivity` round-trip/到期、开班扣学费写活动、Offline 清活动并应用 counts/属性、兴趣课金币/饥饿/学习中门槛。
- VM m138：摄影课前金币 4607、饱食17、心情79、魅力4、`pig.interests.photography=4`；开班后金币 4567、activity=interest photography 6 秒、按钮全禁用；6 秒后金币 4567、饱食13、心情82、魅力6、`photography=5`、`stats.interests=1`、`activity=null`，横幅提示拿到摄影证。截图：`m1-panel-interest-activity-active.png`、`m1-panel-interest-activity-done.png`。
- native JSON 差异：开始 `owner.coins 4607→4567`、`pig.activity null→interest object`；到期 `pig.traits.charm 4→6`、`pig.interests.photography 4→5`、`pig.satiety 17→13`、`pig.happiness 79→82`、`owner.stats.interests 0→1`、`pig.activity object→null`；金币不再变化。
- 仍缺：自动钓鱼、真实分钟级等待、旧版兴趣课成长/掉落、`owner.interests` 证书兼容映射、打工/学习活动与兴趣课互斥的更多入口提示。

## M1.37 设置页收尾

- 音效开关从内存偏好改为写入 `pig.soundOn`：启动读取，点击开关 `PendingChange::Sound` + 原子写/备份，开启时播放提示音。
- 设置页新增「存档」信息块：原生路径、schema 版本、文件大小、备份份数；「清理旧备份」保留最近 10 份。
- 设置页高度从 360 调到 420，信息块和路径换行不裁切。
- 单测：`PendingChange::Sound` 更新 view、`update_sound_field` 写 native `pig.soundOn`；原有时间倍率/离线开关测试继续通过。
- VM m139：设置页初始音效「关」，存档信息 `/home/z/piggy-save-m139/piggy.save.json · schema v1 · 3.4 KB · 0 份备份`；点开关后 `pig.soundOn=true`，横幅「音效已开（旧档已备份）」，备份 1 份。截图：`m1-panel-settings.png`、`m1-panel-settings-sound-on.png`。
- native JSON 差异：`pig.soundOn` 缺省→true；`pig.timeScale=1`、`pig.isOfflineFeedEnabled=false` 保持不变。
- 仍缺：自动钓鱼、桌面尺寸/气泡大小、免打扰、更新入口、日志导出等旧版桌面设置；真实分钟级活动等待。

## M1.38 自动钓鱼

- `piggy-core::fishing` 新增 `pick_fish`（按钓点/来源 + 旧版稀有度权重）与 `catch_auto_fish`：读取 `pig.autoFish`/`autoFishAt`/`autoFishEvery`，到期按间隔结算鱼获，写入 `pig.fishing.bag`、`owner.dex.fish`、`stats.fishCaught/fishingAuto`，并把 `autoFishAt` 推到下一次。
- 离线 `settle_offline` 复用 `catch_auto_fish`，单次最多补 8 条；`OfflineReport.fish` 供横幅显示。
- 钓鱼页新增「自动钓鱼」开关：写 `pig.autoFish=true/false`、`autoFishAt`、`autoFishEvery`（默认 30 分钟；`PIGGY_ACTIVITY_TEST_SECONDS` 可压到 6 秒），页头显示「下一次收竿 mm:ss」；1 秒 tick 到期收竿并原子写，横幅报鱼名，开关保持开启继续下一轮。
- 单测：按钓点选鱼、到期多轮结算/鱼篓/dex/stats、关闭或未到期不动、Offline 结算鱼获。
- VM m140（6 秒）：开启前 4567🪙、鱼篓 0、dex 鲫鱼3/鲤鱼1；开启后 `autoFish=true`、`autoFishEvery=6000`、横幅「自动钓鱼已开启：每 00:06 收一竿」；6 秒后钓到「鳊鱼」🐟，鱼篓 1、dex 鳊鱼1、`fishCaught=1`、`fishingAuto=1`，`autoFishAt` 推到下一轮。截图：`m1-panel-autofish-active.png`、`m1-panel-autofish-done.png`。
- native JSON 差异：`pig.autoFish` 缺省→true、新增 `autoFishAt/autoFishEvery`、`pig.fishing={bag:[鳊鱼],seq:1}`、`owner.dex.fish.fish_bream={count:1,...}`、`owner.stats.fishCaught=1`、`fishingAuto=1`；金币/饱食/心情不变。
- 仍缺：鱼饵/鱼竿稀有度/抄网/鱼篓容量/6 小时窗口、手动抛竿搏斗、鱼获出售/喂食、真实分钟级挂机与桌面设置项。

## M1.39 桌面设置项

- 设置页新增三块并写入 native：
  - 面板尺寸 `pig.panelScale`：90/100/110%，窗口宽度即时生效（`panel_shell_width`），高度沿用当前页布局。
  - 气泡大小 `pig.bubbleScale`：80/100/120%，先持久化；对话气泡接入后再应用。
  - 免打扰 `pig.quiet`：开关先持久化；猪主动说话/气泡接入后再应用。
- 设置页高度 420→620；三个设置各有独立 PendingChange + 原子写/备份。
- 单测：`PendingChange::PanelScale/BubbleScale/Quiet` 更新 view、三个 `update_*_field` 写 native 字段。
- VM m141：设置页点 110% 后面板宽度即时变宽；气泡 120%、免打扰开；native `pig.panelScale=110`、`pig.bubbleScale=120`、`pig.quiet=true`；横幅「面板尺寸已设为 110%（已保存）」。截图：`m1-panel-settings-extra.png`。
- native JSON 差异：`pig.panelScale` 100→110、`pig.bubbleScale` 100→120、`pig.quiet` false→true；`soundOn=true` 等保持不变。
- 仍缺：气泡大小/免打扰的实际运行效果（对话系统未接）、桌面小猪尺寸/更新入口/日志导出、真实分钟级活动等待、自动钓鱼的鱼饵/鱼竿/抄网/鱼篓容量。

## M1.40 手动钓鱼搏斗

- `piggy-core::fishing::award_manual_fish`：手动鱼获复用自动钓鱼的 `pig.fishing.bag` / `owner.dex.fish` / `stats.fishCaught` 字段，但不推进 `autoFishAt`、不增加 `fishingAuto`。
- 钓鱼页新增手动流程：
  - 「抛竿」按当前钓点随机选鱼（`pick_fish`），进入咬钩
  - 「提竿」进入搏斗，8 秒倒计时；每点一次「拉！」+50 进度，每 0.5 秒自然衰减 6
  - 进度 100 成功，调用 `award_manual_fish` 原子写入并显示「钓到「鲤鱼」🐟（已保存）」；超时/归零则「鱼脱钩了…」
  - 成功状态停留 5 秒后回到可抛竿
- 单测：手动鱼获写鱼篓/dex/stats、未知鱼 key 拒绝；原有自动钓鱼测试继续通过。
- VM m142：抛竿后「泥鳅·普通」咬钩，战斗进度截图；成功钓到「鲤鱼」🐟，鱼篓 0→1，`dex.fish.fish_carp` 1→2，`stats.fishCaught=1`，`autoFish/autoFishAt` 不变。截图：`m1-panel-fishing-fight.png`、`m1-panel-fishing-catch.png`。
- native JSON 差异：`pig.fishing={bag:[鲤鱼],seq:1}`、`owner.dex.fish.fish_carp={count:2,...}`、`owner.stats.fishCaught=1`；金币/饱食/心情/自动钓鱼字段不变。
- 仍缺：鱼饵消耗、鱼竿稀有度/难度、真实逃脱概率、鱼尺寸/价格、鱼获出售/喂食、自动钓鱼装备与鱼篓容量。

## M1.41 鱼获出售与喂食

- `piggy-core::fishing` 新增鱼类价格与喂食收益：普通 20🪙/喂 +10饱食+2心情，稀有度越高价格越高（uncommon 45、rare 120、legend 400；喂食封顶 60/30）。
- `sell_fish`：移除鱼篓一条、金币 +price、`owner.stats.sales/coinsEarned` 更新；dex 发现数不变。
- `feed_fish`：移除鱼篓一条、饱食/心情增加、`owner.stats.fishFed` +1；金币/dEX 不变。
- 钓鱼页新增「鱼篓」列表：每条显示 emoji/名称/稀有度 + 「卖N🪙」「喂+N」按钮；原子写/备份/失败重试。
- 单测：卖鱼金币/鱼篓/stats/dex 不变、喂鱼饱食心情/鱼篓/fishFed、空鱼篓拒绝；原有钓鱼测试继续通过。
- VM m143 卖鱼：鲤鱼 4567🪙→4587🪙，鱼篓 1→0，dex 鲤鱼仍 2，`stats.sales 1→2`、`coinsEarned 40→60`，横幅「卖掉「鲤鱼」：+20🪙（已保存）」。截图：`m1-panel-fish-sell.png`。
- VM m143 喂鱼：鲤鱼使饱食 13→23、心情 82→84、鱼篓 1→0、`stats.fishFed=1`，金币 4567 不变，dex 不变，横幅「喂了「鲤鱼」：饱食 +10 · 心情 +2（已保存）」。截图：`m1-panel-fish-feed.png`。
- native JSON 差异：卖鱼 `owner.coins +20`、`pig.fishing.bag` 1→0、`stats.sales/coinsEarned` +1/+20；喂鱼 `pig.satiety +10`、`pig.happiness +2`、`pig.fishing.bag` 1→0、`stats.fishFed=1`。
- 仍缺：鱼尺寸/价格浮动、鱼饵消耗、鱼竿难度/真实逃脱概率、出售价格按尺寸、鱼获详情页。

## M1.42 鱼获详情与按尺寸定价

- 新增 `fish_measure(rarity, seed)`：按稀有度生成尺寸（普通 8–25cm、uncommon 15–40、rare 30–80、legend 60–150）和浮动价格（基准价 × 0.7–1.3）。
- 自动/手动新鱼获写入 `sizeCm`、`price`；旧鱼篓条目缺字段时用 `fish_entry_measure` 稳定回退展示/定价。
- 卖鱼改为按条目 `price` 结算；鱼篓行显示「稀有度 · 22 cm · 值24🪙」和「卖24🪙」。
- 单测：尺寸区间/确定性、按条目价格卖鱼、旧条目回退、喂鱼仍按稀有度恢复。
- VM m144：自动钓到鲤鱼 `sizeCm=22`、`price=24`，鱼篓详情显示「普通 · 22cm · 值24🪙」；卖出后金币 4567→4591（+24），鱼篓 1→0，dex 鲤鱼仍为 2。截图：`m1-panel-fish-detail.png`、`m1-panel-fish-detail-sell.png`。
- native JSON 差异：鱼篓条目新增 `sizeCm:22`、`price:24`；卖出后 `bag:[]`、`owner.coins +24`、`stats.sales/coinsEarned` +1/+24，dex 不变。
- 仍缺：每种鱼独立尺寸/价格区间、鱼饵消耗、鱼竿难度/逃脱概率、鱼获详情页、按尺寸排序/筛选。

## M1.43 鱼饵、鱼竿难度与逃脱

- 抛竿消耗 1 个鱼饵，优先使用夜光 > 鲜虾 > 蚯蚓；鱼饵写入 `owner.inventory`，没有鱼饵时「抛竿」禁用显示「没鱼饵」。
- 鱼饵稀有度加成：蚯蚓 0、鲜虾 0.6、夜光 1.5，参与 `pick_fish_with_boost` 的稀有鱼权重。
- `RODS` 补 difficulty/rare（竹竿 1.6/0.8 … 传说竿 1.1/1.5）；`fish_fight_params` 按鱼稀有度和鱼竿计算每次拉力、衰减和时限（竹竿普通 34/6/8s，传说竿传奇约 36/4/11s）。
- 搏斗仍为 8 秒级：进度归零或超时即脱钩；高稀有度鱼更难拉。
- 单测：鱼竿/鱼饵参数、尺寸定价、鱼饵消耗库存、原有钓鱼测试。
- VM m145：蚯蚓 5→4，竹竿搏斗鲫鱼（13cm/18🪙），成功入篓并显示尺寸价格；截图 `m1-panel-fishing-bait-fight.png`、`m1-panel-fishing-bait-catch.png`。
- native JSON 差异：`owner.inventory.bait_worm 5→4`、`pig.fishing.bag` 新增 `{sizeCm:13,price:18}`、`stats.fishCaught=1`；金币/自动钓鱼字段不变。
- 仍缺：鱼饵选择 UI、鱼饵商店快捷购买、每种鱼独立难度/尺寸、鱼竿购买/切换、真实逃脱概率曲线。

## M1.44 鱼饵选择与鱼竿购买/切换

- 钓鱼页顶部新增鱼饵 chips：蚯蚓 / 鲜虾 / 夜光，显示库存并选中当前鱼饵；选择写入 `pig.fishing.bait`。
- 抛竿只消耗当前选中的鱼饵；选中鱼饵数量为 0 时按钮显示「没鱼饵」。
- 鱼竿列表改为可操作：
  - 当前竿：「使用中」
  - 已拥有：「切换」
  - 未拥有且金币够：「800🪙」等购买价
  - 金币不够：「金币不足」
- 购买/切换写入 `pig.fishing.rods` 数组和 `pig.fishing.rod`，购买时扣金币；旧存档只有 `rod` 时自动视为拥有当前竿+竹竿。
- 单测：买竿扣钱/写 rods、切换已有竿、未拥有切换拒绝、鱼饵选择、鱼饵库存消耗。
- VM m146：库存蚯蚓5/鲜虾2/夜光1；选中鲜虾写入 `bait_shrimp`；购买碳素竿 800🪙 后金币 4567→3767，`rods=[1,2]`、`rod=2`，竹竿显示「切换」。截图：`m1-panel-fishing-bait-select.png`、`m1-panel-fishing-rod-buy.png`。
- native JSON 差异：`pig.fishing.bait="bait_shrimp"`、`pig.fishing.rods=[1,2]`、`pig.fishing.rod=2`、`owner.coins 4567→3767`。
- 仍缺：鱼饵快捷购买、钓点购买、鱼竿属性展示、按鱼种独立难度/尺寸、真实逃脱曲线。

## M1.45 钓点购买 / M1.46 鱼饵快捷购买

- 钓点列表可操作：当前「使用中」、已拥有「切换」、未拥有显示价格、金币不足禁用；购买写 `pig.fishing.spots` + `spot` 并扣金币。
- 鱼竿列表补属性行「难度 x.xx · 稀有 ×x.x」。
- 鱼饵 chips 下方新增快捷补饵按钮 `🪱+5 / 🦐+5 / ✨+5`，一次买 5 个，写 inventory 并扣金币。
- 单测：core 买点扣钱/写 spots/切换/未拥有拒绝、买饵扣钱/加库存/非鱼饵拒绝；panel Spot/BaitBuy 变更应用。
- VM m147：先买夜光鱼饵 +5（-40🪙，库存 1→6），再买湖（-1500🪙），金币 3767→2227；`pig.fishing.spots=[lake,river]`、`spot=lake`；页面显示小河「切换」、湖「使用中」、鱼竿难度/稀有属性。截图：`m1-panel-fishing-gear.png`。
- native JSON 差异：`owner.coins 3767→2227`、`inventory.bait_glow 1→6`、`pig.fishing.spots=["lake","river"]`、`pig.fishing.spot="lake"`、`rods=[1,2]`、`rod=2`、`bait="bait_shrimp"`。
- 仍缺：每种鱼独立难度/尺寸、真实逃脱曲线、对话系统。

## M1.47 鱼种独立难度与尺寸

- 从旧 `data/fish.js` 移植 100 种鱼的 `difficulty/minCm/maxCm/price`，新增 `FishSpec` 表与 `fish_spec(key)`。
- `fish_measure(key, rarity, seed)` 优先用鱼种自己的尺寸/底价，缺失才回退稀有度区间；新鱼获的 `sizeCm/price` 按鱼种生成。
- `fish_fight_params(key, rarity, rod)` 用鱼种 difficulty 调整拉力/衰减，鱼竿难度与稀有加成继续生效。
- 单测：100 条鱼种表、鱼种尺寸/价格区间、旧条目回退、鱼竿+鱼饵参数。
- VM m148：自动钓鱼钓到「河鲈」31cm、价值20🪙（旧表 16–38cm / 底价18），鱼篓详情显示「普通 · 31cm · 值20🪙」。截图：`m1-panel-fishing-perfish.png`。
- native JSON 差异：`pig.fishing.bag` 新增 `{key:fish_perch,sizeCm:31,price:20}`、`owner.stats.fishCaught=1`、`fishingAuto=1`。
- 仍缺：真实逃脱概率曲线、鱼获详情页、对话系统/气泡。

## M1.48 真实逃脱概率曲线

- 新增 `fish_escape_chance(key, rod, bait, pulls)`：
  - 基于旧版 `0.95 - difficulty × rod.difficulty × 0.0075`
  - 鱼饵提升成功率（夜光 > 鲜虾 > 蚯蚓）
  - 连续拉扯次数越高，逃脱风险按 12%/次递增
  - 风险夹在 2%–90%
- `fishing_roll(seed)` 提供确定性 0–1 掷骰；面板支持 `PIGGY_FISH_SEED` 固定种子，便于 VM 复现。
- 搏斗行显示「剩 Xs · 逃脱 Y%」；每次「拉！」先掷骰，失败弹出「鱼挣脱了！逃脱风险 Y%」并清空搏斗。
- 单测：100 种鱼风险边界、鱼竿/鱼饵/连续拉扯影响、固定种子确定性。
- VM seed 52：第一次拉即「鱼挣脱了！逃脱风险 19%」，鱼饵 5→4，无鱼获。
- VM seed 1：搏斗显示「鳑鲏 · 剩5s · 逃脱24%」、进度 64%；继续拉到成功，鱼篓「普通 · 8cm · 值11🪙」，`stats.fishCaught=1`。截图：`m1-panel-fishing-escape.png`、`m1-panel-fishing-escape-chance.png`。
- native JSON 差异（成功）：`pig.fishing.bag` 新增 `{fish_bitterling,sizeCm:8,price:11}`、`stats.fishCaught=1`、`bait_worm 5→2`（额外点击多抛了两竿）。
- 仍缺：鱼获详情页、对话系统/气泡。

## M1.49 鱼获详情卡、M1.50 对话气泡骨架、M1.51 状态页气泡、M1.52 场景气泡、M1.53 自动换句/点击触发、M1.54 圆角气泡、M1.55 场景心情读存档、M1.56 气泡阴影/出现动画、M1.57 换句重新弹入/浮动、M1.58 对话输入/本地回复、M1.59 场景动作事件联动

- 鱼篓每行 emoji 可点，显示详情卡：
  - 名称 / 稀有度 / 尺寸 / 价值 / 钓获时间
- 详情卡出现时窗口高度 +64。
- VM m153：点鱼名后显示「📋 🐠 河鲈 · 普通 · 31cm · 值20🪙 · 钓于 03-13 15:01」，详情卡位于鱼篓列表上方。截图：`m1-panel-fish-detail-card.png`。
- 仍缺：对话系统/气泡待做。

## M1.50 对话系统与气泡骨架

- `piggy-core::dialogue` 新增心情判定与 5 组台词（饿/难过/生病/开心/普通），每组 3 句，`line_for` 循环取句。
- Home 新增猪猪气泡：
  - 按饱食/心情/健康选心情
  - 显示 `🐷 台词`
  - 「换一句」循环
  - 受 `pig.quiet` 控制，免打扰时隐藏
  - 气泡文字大小读取 `pig.bubbleScale`
- 单测：边界心情判定、每组台词非空、循环取句。
- VM m154：饱食 13 → 气泡显示「肚子在叫了，能吃点东西吗？」，「换一句」按钮可见。截图：`m1-panel-dialogue-bubble.png`。
- 仍缺：更多台词/触发时机、气泡出现在状态页/场景、对话输入、LLM/扩展对话。

## M1.51 气泡扩展到状态页与动作触发

- 抽出共享 `dialogue_bubble`，Home 与状态页共用：
  - 心情台词
  - 「换一句」
  - quiet 隐藏
  - bubbleScale 字号
- 状态页高度随气泡 +70；动作成功写回后 `dialogue_index` 自动前进一句，形成基础触发时机。
- 单测：状态页高度在气泡/免打扰/notice 三种情况下的变化。
- VM m155：状态页顶部显示「🐷 肚子在叫了，能吃点东西吗？」与「换一句」。截图：`m1-panel-dialogue-status.png`。
- 仍缺：Bevy 场景气泡（需要字体/文本资产）、更多触发时机、对话输入/LLM。

## M1.52 Bevy 场景气泡与中文字体资产

- 场景新增对话气泡：
  - 同 `piggy-core::dialogue` 台词表
  - 支持 `PIGGY_DIALOGUE_MOOD`（hungry/sad/sick/happy/idle）与 `PIGGY_DIALOGUE_INDEX`
  - 奶油色气泡 + 描边背景 + `Text2d`
- 中文字体：从 Noto Sans CJK SC 子集化，仅保留台词字符（45KB），附 SIL OFL 许可；场景 CI artifact 一并打包字体。
- VM m152：`PIGGY_DIALOGUE_MOOD=hungry` 场景气泡显示「肚子在叫了，能吃点东西吗？」。截图：`m1-panel-scene-dialogue.png`。
- 仍缺：圆角/气泡尾巴、场景内自动换句/触发、对话输入/LLM。

## M1.53 场景自动换句与动作触发

- 场景新增 `DialogueState`：
  - `PIGGY_DIALOGUE_CYCLE_SECS` 控制自动换句间隔（默认 8 秒，VM 用 2 秒）
  - 自动循环台词
- 点击小猪本体（场景内）会立即换下一句，同时保留弹跳反馈。
- VM m153：`hungry`、cycle=2s；自动换到「先喂我一口，再聊别的。」；点击猪后换回「肚子在叫了，能吃点东西吗？」。截图：`m1-panel-scene-dialogue-auto.png`、`m1-panel-scene-dialogue-click.png`。
- 仍缺：圆角气泡/尾巴、场景内根据存档状态自动选心情、对话输入/LLM。

## M1.54 圆角气泡与尾巴

- 场景气泡从两个矩形 Sprite 换成 SVG 导出的圆角气泡贴图：
  - 圆角 18px
  - 底部三角尾巴
  - 奶油填充 + 棕色描边
  - 透明背景 PNG
- VM m154：场景显示圆角气泡「肚子在叫了，能吃点东西吗？」。截图：`m1-panel-scene-bubble-rounded.png`。
- 仍缺：气泡阴影/动画、场景按存档心情选台词、对话输入/LLM。

## M1.55 场景心情读存档

- 场景启动读取 `PIGGY_SAVE_DIR/piggy.save.json`，按 `satiety/happiness/health` 用 `mood_for` 选心情；无存档/解析失败回退 Idle。
- 每 5 秒重新读取存档，心情变化时重置到该组第一句；`PIGGY_DIALOGUE_MOOD` 仍可覆盖并锁定，便于测试。
- VM m155：同一场景分别指向饱食13存档 → 「肚子在叫了」；指向饱食80/心情80 → 「今天心情超好！」。截图：`m1-panel-scene-mood-hungry.png`、`m1-panel-scene-mood-happy.png`。
- 仍缺：气泡阴影/出现动画、对话输入/LLM、把动作写回实时推给场景（当前 5 秒轮询）。

## M1.56 气泡阴影与出现动画

- 场景气泡新增黑色半透明阴影 Sprite，偏移 `(6, -6)`。
- 气泡登场从 65% 缩放到 100%，三次缓出，默认 0.8 秒；`PIGGY_BUBBLE_POP_SECS` 可调（VM 用 3 秒）。
- VM m156：`happy` + pop=3s，0.9 秒时气泡较小、阴影可见；3.5 秒时完整尺寸。截图：`m1-panel-scene-bubble-pop.png`、`m1-panel-scene-bubble-full.png`。
- 仍缺：换句时重新弹入、气泡位移动画、对话输入/LLM。

## M1.57 换句重新弹入与位移动画

- 台词变化（自动换句、点击猪、心情轮询变化）时重置气泡动画，重新从小弹到完整。
- 气泡与阴影每帧做轻微上下浮动（sin，约 ±2px）。
- VM m157：`PIGGY_BUBBLE_POP_SECS=3`；点击猪后 0.25s 气泡缩小并换句「我们去钓鱼吧…」；3 秒后恢复完整尺寸并保持浮动。截图：`m1-panel-scene-repop.png`、`m1-panel-scene-repop-full.png`。
- 仍缺：对话输入/LLM、真实动作事件推送、桌面设置余项。

## M1.58 对话输入与本地回复引擎

- Home 气泡下新增对话输入框（复用 `TextField`）与「说」按钮。
- 新增 `piggy_core::dialogue::reply_to(input, mood)`：
  - 关键词优先：吃/饿/喂、喜欢/爱/想你、钓/鱼、累/睡/休息、你好/嗨
  - 中英文关键词均可（英文仅用于 VM 键盘模拟）
  - 无关键词时按当前心情回一句
- 回复直接显示在气泡中，点「换一句」清除回复并回到日常台词。
- VM m158：输入 `fish` → 回复「走吧，去河边试试手气。」。截图：`m1-panel-dialogue-input.png`、`m1-panel-dialogue-reply.png`。
- 仍缺：远程 LLM 适配器（接口已隔离在 `reply_to`）、对话历史/多轮上下文、场景同步。

## M1.59 场景动作事件联动

- 新增 `piggy.scene-event.json` 小型事件文件：面板动作成功后原子写入 `{seq, kind}`，场景每 0.8 秒轮询，seq 变化时显示 5 秒反应台词。
- 事件：`petted/fed/bathed/played/fished/traveled/sold/focused/dressed`，反应台词集中在 `piggy_core::dialogue::event_line`。
- 面板在 `save_change` 成功写回后发布事件，覆盖喂食/洗澡/玩耍/摸摸/钓鱼/旅行/卖纪念品/番茄钟/换肤。
- VM m159：
  - 场景 `PIGGY_X=700 PIGGY_Y=250` + 面板同存档目录。
  - 面板点「状态 → 摸摸」，事件文件写入 `{"seq":...,"kind":"petted"}`。
  - 场景立即显示「摸摸头，最喜欢你了。」，约 5 秒后恢复普通心情台词。
  - 截图：`m1-panel-scene-event-petted.png`、`m1-panel-scene-event-restore.png`。
- 字体同步重新子集化，覆盖全部台词字符（102KB）；场景运行手册见 `apps/piggy-scene/assets/README.md`。
- 仍缺：双向事件（场景点击通知面板）、更多动作事件（卖鱼/喂鱼）、远程 LLM、桌面设置余项。

## M1.60 小猪尺寸设置

- 桌面设置页新增「小猪尺寸」：70% / 100% / 130%，写入 `pig.sceneScale`；设置页高度 700。
- 场景启动读取 `pig.sceneScale`，每 5 秒跟随存档变化；`PIGGY_SCENE_SCALE` 可临时覆盖。
- 设置页文案同步现状：气泡大小已生效、免打扰已生效。
- VM m160：场景 70% 时小猪较小；存档改为 130 后 6 秒内变大，设置页显示 130% 选中。截图：`m1-panel-settings-scene-scale.png`、`m1-panel-scene-scale-70.png`、`m1-panel-scene-scale-130.png`。
- 仍缺：更新检查、日志导出、窗口位置记忆；130% 时小猪会靠近气泡边缘。

## M1.61 更新检查

- 新增 `piggy_core::update`：
  - 解析 `{version, notes?, url?}` 更新清单
  - 支持 `v` 前缀、数字段比较、`-alpha.2` 预发布比较
  - 仅在新版本时返回清单
- 设置页新增「更新」区块：
  - 显示当前版本与检查结果
  - 进入设置时自动检查一次，「重新检查」可手动刷新
  - 更新源：`PIGGY_UPDATE_MANIFEST` 或存档目录下 `piggy.update.json`
  - 未配置/格式错误/已是最新/发现新版本均有明确文案
- VM m161：清单 `0.1.1`，设置页显示「当前 v0.1.0-alpha.0 · 发现新版本 v0.1.1」。截图：`m1-panel-settings-update.png`。
- 仍缺：HTTP 更新源、下载/校验/替换、发布页跳转、日志导出。

## M1.62 诊断导出

- 设置页「存档」区块新增「导出诊断」按钮，写入 `piggy.diagnostics.json`：
  - 版本、生成时间、OS/架构
  - 存档 schema/format、备份数量、最近更新检查结果
  - 不包含存档正文或个人信息
- 写文件使用临时文件 + rename，失败在设置页显示原因。
- VM m162：点击「导出诊断」后显示导出路径，文件内容为 `version=0.1.0-alpha.0`、`save_schema=1`、`backups=3`、`update_status=发现新版本 v0.1.1`。截图：`m1-panel-settings-diagnostics.png`。
- 同时 VM 点选小猪尺寸 70% 写回 `pig.sceneScale=70`，验证设置控件点击链路。
- 仍缺：HTTP 更新源/下载校验、诊断上传或日志文件、窗口位置记忆。

## M1.63 HTTP 更新源与下载校验

- 更新源支持 HTTP(S)：`PIGGY_UPDATE_URL`，仍兼容本地 `PIGGY_UPDATE_MANIFEST` / `piggy.update.json`。
- 清单新增 `url` 与 `sha256`：
  - 检查与下载都在后台线程执行，UI 每 150ms 轮询结果，不阻塞设置页
  - 下载写入 `updates/piggy-<version>.bin`
  - SHA-256 不匹配时丢弃，不写入目标文件
- 设置页在发现新版本且清单含 `url+sha256` 时显示「下载更新」；完成后状态显示校验结果与保存路径。
- VM m163：
  - VM 本地 HTTP 服务提供清单与 28B 测试包，清单版本 `0.1.1`
  - 设置页显示「发现新版本 v0.1.1」，点击「下载更新」
  - 文件落到 `/home/z/piggy-save-m163/updates/piggy-0.1.1.bin`，SHA-256 `c5d669…27bd9` 与清单一致
  - 截图：`m1-panel-settings-http-update.png`、`m1-panel-settings-update-downloaded.png`
- 仍缺：自动替换/重启、签名校验、发布说明展示、HTTP 缓存/代理配置。

## M1.64 场景点击回传面板

- 场景点击小猪时写入 `piggy.scene-ping.json`：`{seq, kind:"clicked"}`，原子写、失败静默。
- 面板启动后每秒轮询该文件；seq 变化时把气泡切到「桌宠被摸了一下，嘿嘿。」，不改存档。
- 与 M1.59 的面板→场景事件合起来形成双向事件通道。
- VM m164：场景与面板同存档并排运行；点击场景小猪后 ping 文件写入 seq，面板气泡从「今天心情超好！」切到「桌宠被摸了一下，嘿嘿。」。截图：`m1-panel-scene-ping-before.png`、`m1-panel-scene-ping-after.png`。
- 仍缺：场景点击写回存档（喂食/摸摸数值）、事件去抖/频率限制、窗口位置记忆。

## M1.65 场景点击写回存档

- 场景点击改为动作事件：
  - 左键 → `{kind:"pet"}`
  - 右键 → `{kind:"feed"}`
- 面板仍是唯一存档写入者：
  - 启动时忽略旧 ping，只处理新 seq
  - `pet` → `PendingChange::Pet`，心情 +10（上限 100）
  - `feed` → 选择背包中第一份食物，走 `use_bag_item` 扣数量并写回
  - 写回后沿用 M1.59 的场景事件，让桌宠显示「摸摸头」/「吃饱啦」
- VM m165：
  - 场景左键：心情 `60 → 70`，ping `kind=pet`
  - 场景右键：饱食 `60 → 82`、苹果 `3 → 2`，ping `kind=feed`
  - 面板气泡分别显示「摸摸头，心情 +10」与「🍎 苹果：饱食 +22 · 心情 +3（已保存）」
  - 截图：`m1-panel-scene-action-pet.png`、`m1-panel-scene-action-feed.png`
- 仍缺：面板未运行时场景单独写档（当前单写者设计）、动作频率限制、按喜好选食物。

## M1.66 面板未运行时场景直接写档

- 面板运行期间每秒写 `piggy.panel-heartbeat.json`（时间戳，原子写）。
- 场景点击时先看心跳：
  - 5 秒内新鲜 → 仍写 `piggy.scene-ping.json`，由面板统一写档
  - 心跳缺失/过期 → 场景直接读档、应用动作，并用 `SaveStore::write_native_with_backup` 原子写 + 备份
- 新增 `piggy_core::scene_actions`：
  - `pet` 心情 +10，上限 100
  - `feed_first_food` 选背包第一份食物、扣 1、应用饱食/心情/清洁效果
- VM m166：
  - 只开场景：左键后右键，心情 `60 → 73`（摸摸 +10、苹果 +3）、饱食 `60 → 82`、苹果 `3 → 2`
  - 未生成 ping 文件，产生 2 份备份
  - 随后启动面板，状态页显示饱食 82%、心情 73%
  - 面板运行时再点场景：生成 ping，面板把心情 `73 → 83`，证明心跳分流生效
  - 截图：`m1-panel-scene-offline-action.png`
- 仍缺：多实例锁/PID 校验、动作频率限制、窗口位置记忆。

## M1.67 单实例锁与 PID 校验

- 新增 `piggy_core::panel_lock`：
  - `piggy.panel.lock` 保存 `{pid, at_ms}`
  - 启动用 `create_new` 抢锁；锁内 PID 存活且心跳 10 秒内 → 第二个实例只读
  - 只有锁 owner 刷新心跳；PID 不存在或心跳过期可抢占
  - 场景用 PID 存活 + 心跳判断面板是否在跑
- 第二个面板实例：
  - 仍读取存档用于展示
  - `store=None`，不写档
  - Home 显示「已有面板实例运行（PID x），本窗口只读。」
- VM m167：
  - A（PID 593011）持锁；B（PID 593041）启动后锁仍是 A，B 显示只读提示
  - 杀掉 A 后锁成 stale；场景直接写档成功，无 ping（心情 83→96、饱食 82→100、苹果 2→1）
  - 新面板 C 抢占 stale 锁（PID 593465），正常进入
  - 面板 D 运行时点场景：生成 ping，心情 96→100
  - 截图：`m1-panel-second-instance.png`
- 仍缺：OS 级 `flock`、SIGTERM 时主动清理锁（当前靠 stale 抢占）、动作频率限制。

## M1.68 OS 级 flock 与 SIGTERM 清理

- `PanelLock` 持有锁文件句柄，Unix 上用 `flock(LOCK_EX|LOCK_NB)`：
  - 锁随进程存活自动保持，崩溃时由内核释放
  - 元数据仍写 `{pid, at_ms}`，场景继续用 PID + 心跳判断
  - 第二个面板拿不到 flock，进入只读模式
- 正常退出：`Drop` 删除锁文件。
- SIGTERM/SIGINT：`signal-hook` 监听线程先删除锁文件，再以 128+signal 退出。
- VM m168：
  - A 持锁时 `flock -n piggy.panel.lock` 返回 1；B 只读且锁仍是 A 的 PID
  - M1.69 起 flock 实际锁 `.panel.guard`，`.panel.lock` 仅存元数据
  - `kill -TERM A` 后锁文件消失，A 进程退出
  - 新面板 C 重新持锁（新 PID），`flock -n` 仍返回 1
  - 无面板时场景点击直写：心情 `50 → 63`、饱食 `50 → 72`、苹果 `3 → 2`，无 ping
  - 截图：`m1-panel-flock-second-instance.png`
- 仍缺：Windows 对应锁实现、锁文件损坏的极端恢复、动作频率限制。

## M1.69 Windows 锁实现

- 从 `libc::flock` 换成 `fs2::FileExt::try_lock_exclusive`：
  - Linux 继续走 flock 语义
  - Windows 走 `LockFileEx`，锁随句柄关闭释放
- 锁文件拆成两个，避免 Windows 在锁定区域上 truncate 失败：
  - `piggy.panel.guard`：空文件，仅用于 OS 锁
  - `piggy.panel.lock`：`{pid, at_ms}` 元数据，场景读取
- `Drop` 先关闭 guard，再删元数据和 guard，兼容 Windows 删除打开文件的限制。
- SIGTERM/SIGINT 同时清理 `.lock` 与 `.guard`。
- 新增 `windows-core` CI job：Windows Server 2022 上跑 `cargo test -p piggy-core` 与 clippy，锁测试已通过。
- VM m169：
  - A 持锁：`.guard` 上 `flock -n` 返回 1；`.lock` 上返回 0（元数据不锁）
  - B 只读，元数据仍是 A 的 PID
  - `kill -TERM A` 后 `.lock` 与 `.guard` 都消失
  - C 重新持锁并刷新 PID
  - 无面板时场景直写：心情 `63 → 73`，无 ping，1 份备份
  - 截图：`m1-panel-windows-lock-second-instance.png`
- Windows 实测范围：核心锁测试在 GitHub Actions `windows-latest` 通过；Windows GUI/场景尚未实测。
- Windows 手测清单（待做）：
  1. 构建并启动面板 A，再启动 B，确认 B 显示只读。
  2. 用任务管理器结束 A，确认 B 仍只读；启动 C，确认 C 可写。
  3. 正常关闭 C，确认 `.lock`/`.guard` 被清理。
  4. 强制结束 C，确认新实例能抢占，场景能直写。

## M1.70 动作冷却

- 场景新增 `ActionCooldown`：
  - 默认 800ms，`PIGGY_ACTION_COOLDOWN_MS` 可调
  - 左键/右键共用窗口；冷却中点击不触发 ping、不直写、不弹跳/换句
- 冷却在动作分流前生效，因此面板写回与无面板直写都受保护。
- 单测覆盖 0/500/900ms 边界。
- VM m170（cooldown=3000ms）：
  - 连续 5 次左键 → 只生效 1 次，心情 `50 → 60`，备份 1
  - 等 3.2s 再点 → `70`，备份 2
  - 等 3.2s 右键喂食 → 心情 `73`、饱食 `72`、苹果 `3 → 2`，备份 3
  - 记录：`m1-panel-action-cooldown.txt`
- 仍缺：面板侧限流（防止外部伪造 ping）、左右键独立冷却、Windows GUI 实测。

## M1.71 面板侧动作限流

- 面板 ping 轮询从 1s 调整为 250ms，动作前增加独立冷却：
  - `PIGGY_PANEL_ACTION_COOLDOWN_MS` 优先
  - 回退 `PIGGY_ACTION_COOLDOWN_MS`
  - 默认 800ms，与场景侧对齐
- 冷却只作用于 `pet/feed/clicked`：
  - 未到时间：仍更新已见 seq，但不写档、不改气泡
  - `clicked` 兼容旧事件；未知 kind 不触发动作
- 外部伪造 ping 即使快速写文件，也只能按冷却节奏落一次动作。
- 单测覆盖 0/799/800ms、时钟回退与 0 冷却。
- VM m171（panel only，cooldown=2000ms）：
  - 1 秒内伪造 4 次 pet ping → 只生效 1 次，心情 `50 → 60`，备份 1
  - 等 2.3s 再伪造 1 次 → `60 → 70`，备份 2
  - 记录：`m1-panel-action-cooldown-panel.txt`
- 仍缺：签名/来源校验（本地文件无法真正防伪造）、左右键独立冷却、Windows GUI 实测。

## M1.72 事件 HMAC 来源校验

- 新增 `piggy_core::event_auth`：
  - 每个存档目录一个 `piggy.event.key`（32 字节随机、64 hex、Unix 0600）
  - HMAC-SHA256 覆盖 `seq|kind|ts`
  - 面板↔场景的事件与 ping 都带 `ts` 与 `sig`
- 双向校验：
  - 面板发布 `piggy.scene-event.json` 前签名；场景验签后才显示反应
  - 场景发布 `piggy.scene-ping.json` 前签名；面板验签后才写档
  - 缺失/错误/篡改签名的文件直接忽略
- VM m172：
  - key 文件 `600`、64 字节
  - 正常场景点击：心情 `50 → 60`，ping 带 `sig=acf3514c…`
  - 伪造无签名 pet ping：心情保持 `60`
  - 伪造无签名 petted 事件：场景气泡保持「今天心情超好！」
  - 证据：`m1-panel-event-auth.txt`、`m1-panel-event-auth-before.png`、`m1-panel-event-auth-after.png`
- 防伪造边界（不夸大）：
  - 能挡住其他用户/误写入/简单手改文件（依赖密钥文件 0600 与目录权限）
  - 挡不住同一用户下的进程：它可读 key 后重新签名
  - 挡不住 root、内存抓取、替换 key 文件
  - 重放：面板忽略启动前的旧 seq；场景启动会接受当前已签名事件，未做时间窗外的重放拒绝
  - 这是本地事件完整性校验，不是进程身份认证或安全沙箱
- 仍缺：每进程独立密钥/公钥签名、时间窗+nonce 重放缓存、Windows GUI 实测。

## M1.73 每进程独立密钥与公钥签名

- 取代 M1.72 的共享 HMAC key：
  - 面板启动生成自己的 Ed25519 密钥对，公钥写 `piggy.event-key-panel.pub`
  - 场景启动生成自己的密钥对，公钥写 `piggy.event-key-scene.pub`
  - 私钥只留在进程内存，不落盘
  - 公钥文件 64 hex、Unix 0600
- 签名覆盖 `seq|kind|ts`：
  - 面板事件用 panel key 签，场景读 panel pub 验
  - 场景 ping 用 scene key 签，面板读 scene pub 验
  - 进程重启会生成新 key，接收方每次事件重新读对应 pub，旧签名自动失效
- VM m173：
  - 两个 pub 文件均 600、64 hex
  - 首次点击：心情 `50 → 60`，ping/event 均带 Ed25519 sig
  - 重启场景后 scene pub 变化；再次点击心情 `60 → 70`，面板成功验新 key
  - 无签名 ping：心情保持 `70`
  - 场景显示面板签名事件对应的「摸摸头，最喜欢你了。」
  - 证据：`m1-panel-pubkey-rotation.txt`、`m1-panel-event-pubkey-scene.png`
- 防伪造边界：
  - 私钥不落盘，其他用户不能仅凭文件伪造
  - 同一用户仍可替换 `.pub` 文件并用自己生成的 key 签名；目录/文件权限只能提高门槛
  - 不能防 root、内存抓取、进程注入
  - 公钥采用固定角色文件名（TOFU），没有证书链/身份根
  - 每进程重启轮换 key，旧签名失效；未做 nonce/时间窗重放缓存
- 仍缺：每用户长期身份密钥/证书、公钥文件完整性保护、重放缓存、Windows GUI 实测。

## M1.74 nonce 与重放时间窗

- 事件/ping 新增 16 字节随机 `nonce`（32 hex）
- Ed25519 签名覆盖 `seq|kind|ts|nonce`
- 新增 `ReplayCache`：
  - 默认时间窗 60 秒，`PIGGY_EVENT_WINDOW_SECS` 可调
  - `ts` 超出 `[now-window, now+window]` 直接拒绝
  - nonce 在窗口内只能使用一次；过期条目按时间窗清理
  - 空 nonce 拒绝
- 面板 ping watcher 与场景 event poll 各自持有进程内缓存。
- VM m174：
  - ping/event 均带 32 hex nonce
  - 首次点击心情 `50 → 60`
  - 面板重启后，旧签名 ping 仍在磁盘，但心情保持 `60`（启动时忽略旧 seq）
  - 单测覆盖重复 nonce、时间窗外、未来时间、空 nonce
  - 证据：`m1-panel-replay-cache.txt`、`m1-panel-replay-scene.png`
- 防重放边界：
  - 缓存只在进程内，重启后丢失；仍靠 60 秒时间窗和 seq 初始化降低风险
  - 同一用户若在窗口内重放并绕过 seq 初始化，理论上可重复触发；未做持久化 nonce 账本
  - 不防 root/内存抓取/替换公钥
- 仍缺：持久化 nonce 账本、每用户长期密钥、Windows GUI 实测。

## M1.75 持久化 nonce 账本

- 新增 `PersistentReplayCache`：
  - 接收方各一份 JSON 账本：
    - 面板：`piggy.nonce-ledger-panel.json`
    - 场景：`piggy.nonce-ledger-scene.json`
  - 条目 `{nonce, ts}`，Unix 0600
  - 打开时按时间窗裁剪；每次接受事件后写盘
  - 写盘使用临时文件 + rename（Windows 先删除目标）
- 面板/scene 的 ReplayCache 都换成持久化版本，进程重启后仍能拒绝旧 nonce。
- VM m175：
  - 两个账本均 600，并记录对应 nonce
  - 首次点击 `50 → 60`，场景显示「摸摸头，最喜欢你了。」
  - 仅重启场景，旧签名事件仍在磁盘；账本拒绝 nonce，气泡保持「今天心情超好！」
  - 证据：`m1-panel-persistent-nonce.txt`、`m1-panel-nonce-first.png`、`m1-panel-nonce-replay-rejected.png`
- 边界：
  - 账本同用户可改/删；损坏时按空账本启动，窗口内旧事件可能重放
  - 仍需公钥文件完整性与长期身份密钥才能真正抗同用户伪造
  - 未防 root/内存抓取/时钟回拨
- 仍缺：账本防篡改（签名/只追加）、每用户长期密钥、Windows GUI 实测。

## M1.76 只追加签名 nonce 账本

- 账本从整体 JSON 数组改为 JSONL 追加：
  - `piggy.nonce-ledger-panel.jsonl`
  - `piggy.nonce-ledger-scene.jsonl`
- 每行 `{nonce, ts, sig}`：
  - 每个接收方一份本地 Ed25519 ledger key（`*.key`，32B hex，0600）
  - 签名覆盖 `nonce|ts`
  - 新 nonce 只追加新行 + fsync，不再重写整个文件
- 启动时逐行验签：
  - 合法行进入 ReplayCache
  - 任意一行格式/签名错误 → 标记 tampered，后续 accept 全部 fail-closed，不追加
  - 旧 M1.75 `.json` 数组文件不再使用（新路径 `.jsonl`）
- VM m176：
  - 两个账本均 600，各 2 行签名记录；ledger key 64B/600
  - 两次点击心情 `50 → 60 → 70`
  - 篡改 scene 账本第一个 nonce 后重启场景并再点击：
    - scene 账本保持 2 行，不再追加（fail-closed）
    - 场景气泡不显示 petted 事件，只走普通心情台词
    - 面板仍写档（心情 `80`），因为 ping 本身验签通过
  - 证据：`m1-panel-ledger-signature.txt`、`m1-panel-ledger-append.png`、`m1-panel-ledger-tamper.png`
- 边界：
  - 账本/key 同用户可读可写，仍能重新签名或删除
  - 截断/删除整个账本无法检测（没有外部锚点）；删除 key 后旧账本全部失效并 fail-closed
  - 没有远程日志/透明日志，不能抗 root/内存抓取
- 仍缺：远程锚定/透明日志、每用户长期身份密钥、Windows GUI 实测。

## M1.77 窗口位置记忆

- 设置页新增「窗口位置」：
  - 显示当前记录坐标
  - 「记住当前位置」把 `window.bounds().origin` 写入 `pig.windowX/windowY`
- 启动时：
  - `PIGGY_X/PIGGY_Y` 优先
  - 否则读存档位置
  - Linux 上 Mutter 会忽略窗口创建时的位置 hint，因此用 `wmctrl -x -r piggy-panel.piggy-panel` 重试移动（最多 12 次 ×250ms）
  - 没有 `wmctrl` 时退回创建位置 hint，可能被 WM 忽略
- VM m177：
  - 初始窗口 350,180，点击「记住当前位置」，save 写入 `windowX=350/windowY=180`
  - 去掉 `PIGGY_X/PIGGY_Y` 重启，`xwininfo` 显示 `292x416+350+180`
  - 证据：`m1-panel-window-position.txt`、`m1-panel-window-position.png`、`m1-panel-window-restored.png`
- 边界：
  - 位置保存是手动按钮，不监听窗口拖动
  - Linux 恢复依赖 `wmctrl`；其他 WM/平台行为未验
  - 多显示器/负坐标未专门测试
- 仍缺：自动监听窗口移动、无 wmctrl 的原生 X11 移动、多显示器测试、Windows GUI。

## M1.78 自动监听窗口移动

- 面板注册 `observe_window_bounds`：
  - 启动 2 秒内忽略初始 bounds 事件，避免覆盖已保存位置
  - 位置变化后更新 `view.window_x/y`
  - 700ms 防抖后自动写入 `pig.windowX/windowY`，不需要点按钮
  - 连续移动只保存最后一次
- 设置页「窗口位置」的当前记录会随移动更新；「记住当前位置」保留为手动立即保存。
- VM m178：
  - 启动位置 350,180
  - `wmctrl` 移到 420,220
  - 约 2 秒后 save 自动变为 `420/220`
  - 去掉 `PIGGY_X/Y` 重启，`xwininfo` 显示 `292x416+420+220`
  - 证据：`m1-panel-window-auto.txt`
- 边界：
  - Linux 恢复仍依赖 `wmctrl`
  - 2 秒启动保护期内移动不会自动保存
  - 多显示器/负坐标/不同 WM 未验证
- 仍缺：无 wmctrl 的原生 X11 移动、多显示器测试、Windows GUI 实测。

## M1.79 无 wmctrl 的原生 X11 移动

- 移除启动恢复对 `wmctrl` 的依赖
- 使用 `x11rb`：
  - 连接本机 X11
  - 从 root 树按 `WM_CLASS` 查找 `piggy-panel`
  - `configure_window` 设置 x/y，短暂重试 10 次以覆盖 WM 重排
- 仍保留 `WindowOptions` 初始位置作为 Wayland/非 X11 的回退；Wayland 下客户端不能任意移动顶级窗口。
- VM m179（X11/XWayland）：
  - 不调用 wmctrl 启动，存档 420,220 → `xwininfo 292x416+420+220`
  - 测试脚本用 wmctrl 移到 460,260，约 2 秒后自动保存 `460/260`
  - 再次启动 → `292x416+460+260`
  - 证据：`m1-panel-native-x11-move.txt`
- 边界：
  - 仅实现 X11；Wayland 原生移动需要 compositor 协议，未做
  - 多显示器/负坐标未专门验证
  - WM 可能仍按策略重排；当前重试 10×200ms
- 仍缺：Wayland 移动、多显示器测试、Windows GUI 实测。

## M1.80 面板统计页（金币收支 + 钓鱼战绩）、M1.81 统计图表、M1.82 统计时间区间、M1.83 钓鱼统计区间过滤、M1.84 背包确认、M1.85 背包批量使用、M1.86 背包长按步进、M1.87 状态阈值与离线衰减、M1.88 状态 24 小时走势

- 新增 `AppKey::Stats` 首页第二页「统计」tile，页面高度 430。
- `piggy_core::stats` 汇总：
  - 金币：当前、累计收入、累计支出
  - 钓鱼：钓获总数、最大尺寸、稀有度分布（普通/少见/稀有/传说）
- 金币收支在唯一写档路径 `save_change` 统一累计：
  - 与上一次 save 的 coins 差值记入 `stats.coinIncome/coinExpense`
  - 旧档没有新字段时用 `stats.coinsEarned` 兜底
- 钓鱼最大尺寸：
  - 手动/自动钓获时更新 `stats.maxFishCm`
  - 统计页同时读取鱼篓条目，兼容旧档
- 稀有度分布优先读 `owner.dex.fish` 的历史 count；无 dex 时回退当前鱼篓。
- VM m180（测试存档）：
  - 金币 1234、累计收入 5000、累计支出 3766
  - 钓获 42、最大 120cm
  - 普通 20 / 少见 10 / 稀有 8 / 传说 4
  - 截图：`m1-panel-stats.png`，数据记录：`m1-panel-stats.txt`
- 仍缺：折线/柱状图、时间区间筛选、单鱼种详情。

## M1.81 统计页折线/柱状图

- 金币按天：
  - `save_change` 每次金币变化追加 `stats.coinHistory` 条目 `{at, delta}`，最多保留 500 条
  - 统计页聚合最近 7 天，收入/支出双柱
  - 旧档没有 history 时显示「暂无按天记录」
- 钓鱼尺寸分布：
  - 手动/自动钓获更新 `stats.fishSizeBuckets` 六档：0-20 / 20-40 / 40-60 / 60-80 / 80-100 / 100+ cm
  - 统计页柱状图；旧档无 buckets 时从当前鱼篓回退
- 统计页高度 700，VM m181：
  - 注入 7 天 coinHistory 与 buckets `[5,10,8,3,2,1]`
  - 金币双柱与尺寸六柱正常显示
  - 证据：`m1-panel-stats-charts.png`、`m1-panel-stats-charts.txt`
- 仍缺：按周/月筛选、悬停数值、单鱼种详情、旧档历史回填。

## M1.82 统计时间区间筛选

- 统计页新增「日 / 周 / 月」范围按钮：
  - 日：最近 7 天，按天聚合
  - 周：最近 8 周，按周起点聚合
  - 月：最近 6 个月，按月聚合
- 区间收入/支出与柱状图同步：
  - 汇总改为当前区间求和，不再固定全期
  - 图表标题同步「近 7 天 / 近 8 周 / 近 6 月金币」
- 钓鱼战绩仍为全期统计（暂未按时间过滤）。
- VM m182：
  - 日：收入 650 / 支出 150
  - 周：收入 1150 / 支出 250
  - 月：收入 1550 / 支出 250
  - 截图：`m1-panel-stats-range-day.png`、`m1-panel-stats-range-week.png`、`m1-panel-stats-range-month.png`
  - 记录：`m1-panel-stats-range.txt`
- 仍缺：钓鱼按时间过滤、区间切换动画、自定义日期范围。

## M1.83 钓鱼统计按时间过滤

- 新增 `stats.fishHistory`（最多 1000 条）：
  - 手动/自动钓获追加 `{at, key, rarity, sizeCm}`
- `piggy_core::stats::fishing_stats_since(save, since_ms)`：
  - 按时间过滤历史，汇总钓获数、最大尺寸、稀有度、尺寸桶
  - 无 fishHistory 的旧档回退全期，并在统计页标注「全期」
- 统计页与金币共用「日/周/月」选择：
  - 日=最近 7 天，周=最近 8 周，月=最近 6 个月
- VM m183（注入 fishHistory）：
  - 日：2 条、最大 55cm、普通 1 / 稀有 1
  - 周：3 条（加入 10 天前 30cm）
  - 月：5 条、最大 120cm（加入 40/100 天前记录）
  - 截图：`m1-panel-fishing-range-day.png`、`m1-panel-fishing-range-week.png`、`m1-panel-fishing-range-month.png`
  - 记录：`m1-panel-fishing-range.txt`
- 仍缺：按鱼种筛选、按稀有度筛选、历史回填旧档。

## M1.84 背包网格与使用确认

- 背包已有 3 列网格、分类 chips 与数量角标，保留。
- 点击食物/洗浴/玩具不再立即使用，先显示内联确认卡：
  - 物品名、当前数量
  - 效果（饱食/心情/清洁）
  - 「确认使用 / 取消」
- 确认后走 `use_bag_item`：
  - 扣数量
  - 写回 `piggy.save.json`
  - 刷新网格/分类计数
  - notice 显示「已保存」
- 鱼饵仍提示去钓鱼页使用。
- 确认卡占用 `BAG_CONFIRM_HEIGHT`，窗口同步加高。
- VM m184：
  - 苹果 ×3 → 确认 → ×2
  - 饱食 `50 → 72`，心情 `80 → 83`
  - 食物分类 `5 → 4`
  - 截图：`m1-panel-bag-confirm.png`、`m1-panel-bag-used.png`
  - 记录：`m1-panel-bag-confirm.txt`
- 仍缺：批量使用、按数量步进、使用动画。

## M1.85 背包批量使用与数量步进

- 确认卡新增数量步进：
  - `-` / `+` / `全部`
  - 数量夹在 `1..=可用数量`
  - 默认免费玩具固定 1
- 效果预览按数量相乘：
  - 饱食/心情/清洁都乘 N，再按 0–100 夹取
- 确认使用走 `use_bag_items(key, count)`：
  - 一次性扣 N 个
  - 单次写回存档
  - 网格/分类计数刷新
- `use_bag_item` 保留为数量 1 的包装，供场景事件与旧调用复用。
- VM m185：
  - 苹果 ×2，食物 4，饱食 72，心情 83
  - 加到 ×2，预览 `饱食 +44 · 心情 +6`
  - 确认后苹果清空、饱食 100、心情 89、食物 2
  - notice「苹果 ×2：饱食 +44 · 心情 +6（已保存）」
  - 截图：`m1-panel-bag-batch-qty.png`、`m1-panel-bag-batch-used.png`
  - 记录：`m1-panel-bag-batch.txt`
- 单测：请求 5 个、库存 3 个时夹到 3，效果按 3 倍计算。
- 仍缺：长按连续步进、批量选择多个物品、使用动画。

## M1.86 背包长按连续步进

- `-` / `+` 改为按下即步进，按住持续调整：
  - 首次按下立即 ±1
  - 400ms 后进入连发，每 120ms ±1
  - 松开或移出按钮停止
  - generation 防止旧连发任务继续
- 数量仍夹在 `1..=可用数量`；免费默认玩具固定 1。
- 快速点击仍只走一次（由 mouse down 处理，不再依赖 click）。
- VM m186：
  - 苹果 ×5，食物共 6
  - 按住 `+` 1.2 秒到 ×5
  - 预览「饱食 +110 · 心情 +15」
  - 确认后苹果清空、饱食 82→100、心情 54→69、食物 6→1
  - notice「苹果 ×5：饱食 +110 · 心情 +15（已保存）」
  - 截图：`m1-panel-bag-hold.png`、`m1-panel-bag-hold-used.png`
  - 记录：`m1-panel-bag-hold.txt`
- 单测：+100/-100 夹到 1..=5；无确认项时不改动数量。
- 仍缺：长按加速曲线、长按取消手势、多物品批量选择。

## M1.87 状态页阈值提示与离线衰减

- 状态页保留已有进度条 + 数值（饱食/心情/清洁/健康）。
- 低于阈值追加提示行：
  - 饱食/心情/清洁 < 30
  - 健康 < 最大健康 / 3
- 启动离线结算后保存 `OfflineReport` 到面板状态：
  - 状态页显示「离线 2h3m · 饱食 -10 · 心情 -5」
  - 无衰减时显示「未触发衰减」
- 状态页高度按提示行/离线行动态增加，VM 窗口 549px。
- VM m187：
  - 存档饱食/心情/清洁均 20、lastSeen 2 小时前
  - 启动后饱食 10、心情 15、清洁 20
  - 三条阈值提示 + 离线衰减行正常显示
  - 截图：`m1-panel-status-hints.png`
  - 记录：`m1-panel-status-hints.txt`
- 仍缺：按小时曲线、阈值颜色分级、离线活动详情展开。

## M1.88 状态页 24 小时走势

- 写档路径追加 `stats.statusHistory` 样本：
  - `{at, satiety, happiness, cleanliness}`
  - 值变化或距上次 ≥5 分钟才记录
  - 最多 500 条
- 状态页聚合最近 24 个小时格：
  - 每个小时取该小时最后样本，缺口沿用前值
  - 三条 24 柱 sparkline：饱食/心情/清洁
  - 右侧显示最新百分比
- 有历史时状态页高度 +112；VM m188 窗口 661px。
- VM m188：
  - 注入 24 小时样本，最新 11% / 24% / 26%
  - 三条走势与阈值提示、离线行同时显示
  - 截图：`m1-panel-status-history.png`
  - 记录：`m1-panel-status-history.txt`
- 仍缺：折线而非柱状、按天/周视图、历史回填旧档。
