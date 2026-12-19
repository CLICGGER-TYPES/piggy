<p align="center"><img src="assets/pig.png" width="96" alt="小猪"></p>
<h1 align="center">piggy</h1>
<p align="center">
  <a href="https://github.com/CLICGGER-TYPES/piggy/releases/tag/v0.1.4"><img alt="v0.1.4" src="https://img.shields.io/badge/release-v0.1.4-e07882"></a>
  <img alt="Linux | Windows" src="https://img.shields.io/badge/Linux%20%7C%20Windows-x86__64-397b91">
  <img alt="Rust 1.97" src="https://img.shields.io/badge/Rust-1.97-b65b29">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-498561"></a>
</p>
<p align="center">在桌面养一只小猪，工作时一起专注，休息时去家园串门。</p>

<table>
  <tr>
    <td width="34%"><img src="docs/screenshots/desktop-panel.png" alt="桌面上的小桃和麦芽，扩展页展示家园和番茄钟"></td>
    <td width="66%"><img src="docs/screenshots/my-home-aero.png" alt="Frutiger Aero 家园，阳光玻璃屋中的小猪、鱼缸和气泡喷泉"></td>
  </tr>
  <tr>
    <td align="center">桌宠与扩展面板</td>
    <td align="center">我的家园 · 阳光玻璃屋</td>
  </tr>
</table>

## 下载与安装（Windows & Linux）

### GitHub Releases

从 [v0.1.4 GitHub Release](https://github.com/CLICGGER-TYPES/piggy/releases/tag/v0.1.4) 下载对应系统的 **x86_64 完整包**，解压时保留 `libexec/`。本版完整包不附带 `piggy.update.pub` 或签名 `latest.json`；自动替换主程序仍只接受有效 Ed25519 签名清单，因此安装新版时需手动解压完整包。首次使用无需安装 Rust，也无需单独启动房间服务。

| 系统 | v0.1.4 安装包 | 启动 |
| --- | --- | --- |
| Windows | [piggy-0.1.4-windows-x86_64.zip](https://github.com/CLICGGER-TYPES/piggy/releases/download/v0.1.4/piggy-0.1.4-windows-x86_64.zip) | 全部解压后双击 `piggy.exe`。点击托盘小猪打开面板，右键可隐藏面板或退出。 |
| Linux | [piggy-0.1.4-linux-x86_64.tar.gz](https://github.com/CLICGGER-TYPES/piggy/releases/download/v0.1.4/piggy-0.1.4-linux-x86_64.tar.gz) | 用 `tar -xzf piggy-0.1.4-linux-x86_64.tar.gz` 解压，进入解压目录运行 `./piggy`。 |

**第一次见面**，戳开纸盒，给小猪起个名字。左键摸摸，按住拖动，右键打开面板。解压目录可写时，存档放在旁边的 `save-data/`。只读安装会使用下文的用户数据目录。手动换包前先退出小猪并备份存档。

### 国内网盘（夸克网盘）

- **首次下载（国内直链）**：前往固定的[夸克网盘分享](https://pan.quark.cn/s/2c97245679ad)；也可打开不变的[夸克总目录](https://pan.quark.cn/s/0ef88e5bda2d)。下载后，按同目录或 [v0.1.4 发布页](https://github.com/CLICGGER-TYPES/piggy/releases/tag/v0.1.4) 的 `SHA256SUMS.txt` 核对文件。
- **从 v0.1.0 或 v0.1.2 升级**：先退出小猪并备份存档。手动下载一次 v0.1.4 完整包并解压，保留已有的 `save-data/`；之后即可使用新版内的版本提醒与历史体验入口。

## 穿搭与换肤（源码版）

在换肤页的「自由穿搭」选择底色、头饰、服装、脸饰、背饰或小物。再点已选配饰可以卸下。底色始终保留。「套装库」提供 36 套搭配和 8 款经典外观。经典皮肤沿用原有解锁条件。「扩展与自定」可以保存、重穿和删除自己的搭配，也可以导入整套 ZIP 皮肤。切回经典或 ZIP 会停用分层显示，已收藏的穿搭会保留。

桌宠和我的家园共用 46 件穿搭部件，其中 12 件免费解锁；商店款按普通 65、稀有 160、史诗 320 金币定价，八种跨槽位主题礼盒按未拥有部件合计价的八折出售，涵盖邮差职场、田园暖阳、千禧梦核、星空魔法、复古学院、国风雅集、消防巡游和温柔冬日。另有 5 件盲盒限定款，单抽 120、五连抽 540 金币；稀有度概率为普通 69%、稀有 24%、史诗 6%、限定 1%，每五抽若仍有未拥有款则保证抽中一件未拥有款，重复款按稀有度返还 40/70/120/180 金币。旧存档中已穿的部件会迁移为永久解锁。更新时请保留安装目录的 `assets/wardrobe/`。邮差、园丁、雨衣、画家、消防员和音乐家旧整皮已退役；新版造型在套装库中。园丁职业不变。

### 自制穿搭包

将文件放在当前存档目录的 `wardrobe-packs/<包名>/`，重启后读取。每个目录包含 `manifest.json` 和所引用的透明 PNG。可参考 [官方清单](assets/wardrobe/manifest.json)，例如只增加一顶帽子和一套搭配时可写成

```json
{
  "version": 1, "canvas": [256, 256],
  "parts": [{
    "id": "my_sun_hat", "slot": "Head", "label": "晴天帽", "theme": "户外",
    "rarity": "Common", "source": "Free", "price": 0, "asset": "hat.png"
  }],
  "presets": [{
    "id": "my_summer", "label": "夏日散步", "theme": "户外",
    "description": "戴帽子去散步。", "slots": {"Base": "peach", "Head": "my_sun_hat"}
  }]
}
```

- 图层依次为 `Back → Base → Outfit → Face → Head → Prop`。每件使用 256 × 256、8 位 RGBA PNG，路径相对于包目录。底色用 `blink_asset` 指定闭眼图，其他槽位两帧共用。清单上限 1 MiB，每张图上限 2 MiB。
- 先载入官方清单，再按目录名合并扩展。自定义 ID 请加前缀，重名不会替换内置部件。官方目录可用 `PIGGY_WARDROBE_DIR` 指向含清单的目录。缺图时角色可以回到默认外观。
- `rarity` 支持 Common、Rare、Epic、Limited；`source` 支持 Free、Shop、BlindBox、Career、Extension。官方清单定义免费、商店和盲盒部件的来源、定价与分组，当前经济参数见本节开头的衣橱说明。
- 离线复查可在仓库根运行 `cargo run --offline -p piggy-core --example wardrobe_qa -- <帧目录>`，再运行 `python3 scripts/wardrobe_qa.py <帧目录> <拼图.png> --font <中文字体.ttc>`。拼图使用 Pillow，重新绘制图层还需 librsvg 的 `rsvg-convert`。

## v0.1.4 更新内容

- **3D 猪屋扩建与室内美学**：家园扩展为多房间布局，可继续扩建并分别布置各个室内空间；默认「动森暖木」风格，并提供「千禧梦核 / 阈限空间」主题。
- **门廊与四向步行**：小猪可在门廊四向行走、上下楼梯，并沿室内路径进出户外。
- **真实小猪哼哼采样**：桌宠声音加入真实小猪哼哼采样。
- **更流畅的 3D 家园**：提升场景帧率与交互流畅度；眨眼切换不再出现抽帧。
- **桌面稳定性**：改善 Linux X11、双 4K 面板布局以及桌宠拖拽稳定性。

## v0.1.3 更新内容

- **存档与证书迁移**：旧版 v4–v15 `state.json` 仍按原有流程导入并备份。证书资格从当前小猪的兴趣历史读取，修复换猪/切档时错误沿用账号级证书计数的问题；存档源数据保持不变。
- **桌宠透明留白**：Windows 桌宠透明区域的点击会传到底层窗口，可见小猪的点按与拖动仍由桌宠响应。
- **版本发现与历史体验**：启动后后台检查稳定版，首页提示与设置徽标按版本记已读；Release 列表只用于显示说明及官方完整包链接，不会安装该列表提供的程序。签名清单的 Ed25519 校验和原子安装约束保持不变。v0.1.0 与 v0.1.2 历史体验使用内置 SHA-256 校验、独立存档副本，并在打开前二次确认；切回当前版时关闭旧版窗口并照常启动当前版即可。

## v0.1.2 有什么好玩

- **动森风 UI Juice** 让拿起、落地、翻页都有回弹。点击外部自动收起菜单，可在「设置 → 外观窗口」关闭。4K / 8K 屏可用滑块或输入百分比独立缩放面板和气泡（70%–220%），以及小猪（50%–250%）。
- **小猪会主动聊天**。12 种性格共享 1,008 句对白，按时段、心情和照顾状态选词。空闲时约每分钟说一句，免打扰、专注、打开菜单或已有对话时暂停。逐字动森语在本机合成，问句会扬起尾音。总声音、交互音效、小猪说话声可分别开关，静音后保留字幕。
- **3D「我的家园」** 让 2D 纸片小猪在 3D 家具间走动、坐沙发、睡觉、用电脑、喂小鱼。点击左上角场景名展开收拢式下拉菜单，在默认的「动森暖木」与「千禧梦核」间切换，也能调整时段和天气。装修模式可摆放和旋转家具，来客在场时自动锁定。
- **零配置局域网联机**。客户端内嵌房主服务，一键建房，自动发现附近房间。单输入框识别邀请码、地址和房间号。好友可以来桌面串门，进入家园实时打字聊天、挥手、摸摸和加油。
- **小农场**。在「扩展 → 小农场」选择「进入小农场」照料前 6 块地，或点「大农场」打开独立窗口。在商店选种后，点击空地播种。起初有 6 块地，最多开垦 18 块。作物离线也会生长。照料菜地、收获并出售作物，攒金币买批量操作工具或雇帮工。给帮工管理的地块留好同种种子，方便它自动补种。
- **矿洞挖矿**。在「扩展 → 矿洞挖矿 → 进入矿洞挖矿」从入口旁的亮色岩块向外挖。找到梯子后可进入下一层，共 20 层。体力每分钟恢复 1 点，离线也有效。背包中的矿石可按种类出售或一键卖出。出售多余化石时，每种保留一件。化石单价取解锁层及以下最近解锁的矿石价格，同层取低价。升级矿镐可深入矿洞，电梯可从到过的站点重新出发。
- **扩展图片资源**。发行包会附带农场与矿洞图片；开发时可将 `PIGGY_EXTENSIONS_DIR` 指向包含 `farm/` 和 `mine/` 子目录的资源目录。
- **共用金币与存档**。农场和矿洞都使用小猪的金币。帮工和矿工猪最多积攒 6 小时的产出，记得收取。暂时不玩可在「扩展 → 管理」停用，卸载会清空对应游戏的进度。
- **番茄钟与进度条**。经典番茄红圆环支持 15、25、45 分钟和自定义时长，可暂停、继续。活动进度条可选「进度条 + 时间」「仅显示时间」「仅显示进度条」。
- **工作联动**。原生兼容 `dsh-piggy`、`agy-piggy`、`opencode-piggy`，统一使用 `piggy-work-events` v1。每批最多 256 条，保留最多 10 万条去重收据。

### 我的家园

从「扩展 → 我的家园 → 打开」进入。家园只在打开时启动独立 3D 进程。主厅和门廊通向三间小客厅、楼上、地下室、公园和钓鱼台。主厅保留正中的主门，门外小平台向左上楼、向右下地下室；楼上和地下室的回程梯位于后墙外侧。点击楼梯后，小猪先走到主门，再经过门外平台和实际楼梯进入目标房间；手控直走主门会进入门廊。点击门洞时，小猪会沿室内可走路径走到门口，再从目标房间入口走出。门洞使用与房间协调的柔和色调过渡。左上角场景菜单仍可直接切换场景。主厅地面为 20×20 格，小客厅各 15×15 格，楼上和地下室各 25×15 格，每格 0.5 米；外侧楼梯不占房间装修格，每个房间单独保存装修。镜头按室内边界和外侧楼梯取景，可继续滚轮缩放、右键环绕和中键平移。

装修目录有 90 件家具，分为起居、书房、餐厨、娱乐、庭院、花木、软装、卫浴、墙饰、顶饰、摆件、乐器、玩具、家电和休闲 15 类；落地家具、挂墙装饰和顶灯分别吸附到地面、墙面和天花板。点击分类页签浏览家具，每页显示六件，可拖动预览、旋转并放置。点家具可洗澡、开关灯具/窗帘/电器、演奏乐器、玩玩具、给花草浇水或坐下休息；来客在场时装修锁定。

新存档按所选风格生成有分区的默认陈设：玻璃大客厅组合起居与阅读区，楼上安排卧室，三间小客厅、活动室和门廊各有不同用途。切换风格使用相应默认布局；已保存的自定义房间不会被覆盖。装修界面的「重置布局」会将当前房间恢复成所选风格的默认布局。

| 世界菜单 · 场景、风格、时段和天气 | 房间聊天 · 来客与双人气泡 |
| :---: | :---: |
| [![家园世界菜单](docs/screenshots/my-home-menu.png)](docs/screenshots/my-home-menu.png) | [![小桃和麦芽的实时对话](docs/screenshots/my-home-chat.png)](docs/screenshots/my-home-chat.png) |

| 操作 | 按键或手势 |
| --- | --- |
| 控猪 / 控镜头 | Tab 切换，WASD 移动，右键环绕，中键平移，滚轮缩放 |
| 装修 | 点击类别浏览家具，`[` / `]` 切换类别；拖动预览后点击放置，`R` 旋转，`Delete` / `Backspace` 收回选中的家具，`Esc` 取消预览并保留已放置家具 |
| 聊天 | T 或回车打开，回车发送，Esc 收起并保留草稿 |
| 和好友互动 | 点击挥手，Shift + 点击摸摸，Ctrl + 点击加油，需房间服务支持 `cheer` |


### 渲染实测

Linux 下使用 Vulkan、Mutter 120 Hz 虚拟屏和 1152 × 756 的家园窗口，release 构建预热 3 秒后连续采样 12 秒。

| GPU | 应用平均帧率 | 帧耗时 P95 |
| --- | ---: | ---: |
| RTX 4060 Laptop | 200.37 FPS | 7.40 ms |
| Intel RPL-S 核显 | 81.39 FPS | 19.60 ms |

帧率按应用更新次数计算，实际可见帧数受屏幕刷新率限制。窗口退到后台会自动降频。此前在同机 RTX 4060 上切换焦点时，后台采样约每秒提交 4 次，整卡 GPU 利用率均值为 **0%**。分辨率、刷新率和其他 GPU 负载都会影响结果。

## 系统与启动选项

**Windows** 使用原生窗口置顶、托盘、系统音频和当前用户的开机自启设置。桌宠不占任务栏，置顶开关立即生效。家园使用 Bevy 的 DirectX 12 或 Vulkan 后端。桌宠在没有可用硬件显卡时会尝试 WARP 软件渲染。家园检测到 CPU 或虚拟 GPU 时使用 1 倍缩放、512 像素阴影贴图并关闭 MSAA。启动失败时，弹窗会列出原因和 `piggy-startup.log` 路径。日志优先写入存档目录，无法写入时使用 `%TEMP%`。

**Linux** 需要 Wayland 或 X11 图形会话和 Vulkan 驱动。音频按顺序尝试 PipeWire、PulseAudio 和 ALSA 播放器。默认优先原生 Wayland，适合分数缩放。GNOME Wayland 下可按 Alt+Space → 总在最前。需要应用内实时置顶时，用 `PIGGY_BACKEND=x11 ./piggy` 启动 XWayland。独占全屏仍可能优先。双显卡设备可用 `PIGGY_GPU=integrated ./piggy` 或 `PIGGY_GPU=discrete ./piggy` 指定偏好。

两端均可加 `--open-panel` 在启动时打开面板，或用 `--panel-only`、`--pet-only` 单独运行。每份存档只允许一个实例。

### 在线成长与离线照顾

只留桌宠、关掉面板时，小猪也会继续成长。正常在家一小时，饱食、心情和清洁分别下降 4.8、2.4 和 3.6 点。外出期间消耗加快到 1.4 倍。时间倍率影响年龄和成长，三项日常消耗按实际时间计算。

孵化后，健康、心情好且吃饱洗净的小猪每过一个猪小时可得 100 点经验。心情低落、挨饿、太脏或生病会减慢成长。喂食、洗澡和摸摸可以改善状态，动作本身没有固定经验奖励。学习、打工和旅行完成时另有经验奖励。

离线超过 30 秒，重新启动时会按离开期间的状态分段结算。设置中的「离线自动照顾」默认开启。饱食降到 25 或以下会吃食物，清洁或心情降到 35 或以下会分别使用清洁用品或玩具。小猪优先用背包里能一次恢复到阈值以上、价格最低的道具，不会自动买东西或用药。关掉此选项后，属性仍会随时间变化。

### 联机

「创建房间」自动启动本机局域网服务，随机分配 TCP 端口，通过 UDP 47826 发现房间。离开房间或退出程序会关服。局域网默认明文传输，仅在可信网络中使用。设置密码后房主复制的邀请码含密码，只分享给受邀者。

「加入房间」可点附近房间，或在同一个输入框粘贴邀请码、输入 `主机:端口`、`主机:端口/房间号` 或六位房间号。仅输入地址适用于独立单房间主机。仅输入房间号会先查附近房间，再查手动配置的服务器。需要自建公网服务时，在可选设置中选择「服务器」，填写地址、TLS、接入密钥和 CA 路径。详见[房间服务](https://github.com/CLICGGER-TYPES/piggy/tree/v0.1.4/services/piggy-room)。

### 版本更新

程序会在启动后异步读取 GitHub 稳定 Releases 列表，并每 6 小时复查一次。首页提醒和设置徽标按版本记已读；打开更新页可查看稳定版说明、官方完整包与平台下载入口。没有网络时启动不受影响，更新页保留内置的 v0.1.0、v0.1.2 历史列表。

Release 列表和浏览器下载不会被当作自动安装清单。当前完整包没有 `piggy.update.pub` 或签名 `latest.json`，因此发现新版时需下载完整包、退出程序并手动解压升级。已有 Ed25519 签名更新通道仍要求稳定通道、标签、签名、大小和 SHA-256 全部匹配，并保留原子安装与启动失败回滚；不会从 GitHub 版本列表、网盘或未知来源自动执行程序。

「设置 → 版本更新 → 历史版本」可选 v0.1.0 或 v0.1.2 并查看 Linux / Windows 完整包。打开旧版前需要二次确认；程序下载并核对固定的官方包大小和 SHA-256，在独立目录中解压，并从当前存档安全复制出独立副本。旧版的进度不会覆盖当前存档。返回当前版时关闭旧版窗口，再照常启动当前版本。v0.1.1 和其他未登记版本只提供官方页面，不提供切换执行入口。

- 在「配置镜像与网盘」保存镜像目录、清单网址或含 `{url}` 的代理模板。多个镜像用逗号分隔。可通过 `PIGGY_UPDATE_MIRRORS` 覆盖。网络代理在「系统网络」配置。
- 下载先尝试清单的 `url`，再试 `mirrors` 中的完整文件网址，最后试本机配置的镜像。发布清单可附 `pan_url` 和 `pan_label` 供手动下载。
- 默认夸克备用分享为[固定链接](https://pan.quark.cn/s/2c97245679ad)，原有自定义网盘地址可通过界面或 `PIGGY_FALLBACK_DOWNLOAD_URL` 保留设置。网盘文件需核对版本后手动使用。原有 `PIGGY_UPDATE_URL`、`PIGGY_UPDATE_MANIFEST` 和本地 `piggy.update.json` 仍优先于默认签名清单检查地址。

## 从 dsh-piggy 切换

**piggy 是新一代原生主力桌面端**，新功能、界面和玩法都在本仓库迭代。[dsh-piggy](https://github.com/CLICGGER-TYPES/dsh-piggy) 已冻结界面版本，继续维护 DeepSeek Harness 的事件转发和统一协议 [piggy-work-events v1](https://github.com/CLICGGER-TYPES/dsh-piggy/blob/main/runtime/work-events.js)，包括 [PR #155 的批量接口](https://github.com/CLICGGER-TYPES/dsh-piggy/pull/155)。

### 先选存档

- **直接开始**。按上面的方式启动，程序会使用可执行文件旁的 `save-data/`。安装目录或已有存档目录不可写，或没有 `libexec/` 和随包存档时，Windows 使用 `%LOCALAPPDATA%\Piggy`，Linux 使用 `${XDG_DATA_HOME:-~/.local/share}/piggy`。可用 `--save-dir` 或 `PIGGY_SAVE_DIR` 指定目录，命令行优先。
- **带着原来的小猪搬家**。先退出旧客户端，将旧版 v4–v15 的 `state.json` 复制到一个空目录，再用 `./target/release/piggy --save-dir /路径/新存档` 启动。首次导入会备份源文件并生成 `piggy.save.json`，保留原文件。已有原生存档时不会自动覆盖。原生存档包可通过「设置 → 存档同步」导入或导出。存档包可选附带猪屋布局文件 `room_layout.json`；导入旧版存档包时会清除当前布局文件，猪屋会按默认布局载入。支持从 0.1.0 起到当前版本的 0.x 存档包，存档格式版本须在当前客户端支持的范围内。
- **两边共存**。分别保留各自的存档目录，选择一个桌面端接收事件。联动只转发工作事件，内嵌猪可以暂存并切回，两个存档不会自动合并。

### 连接工作事件

打开「设置 → 🌐 系统网络 → 本机工作事件接口」，确认显示「正在监听」。接口默认开启，只监听本机回环地址。切换开关可停止或恢复接收，已接收条数会保留。

| 来源 | 接入方式 |
| --- | --- |
| `dsh-piggy` · DeepSeek Harness | 在 DSH 小猪的设置里选「一键联动本机 piggy」，或在「外部桌宠」中检测并连接。默认存档会在 `$DSH_HOME/dsh-piggy/desktop-app.json` 发布标记，未配置时 Windows 使用 `%USERPROFILE%\.dsh\dsh-piggy`，Linux 使用 `~/.dsh/dsh-piggy/`。 |
| `agy-piggy` · Antigravity CLI | 在运行桌宠的同一台电脑启用工作事件钩子，将发现目录指向当前存档的 `work-endpoint/`，按下方协议读取端口和令牌。 |
| `opencode-piggy` · OpenCode | 可把插件的 `gameDirectory` 指向 `work-endpoint/` 的绝对路径，或在启动 OpenCode 服务时设置 `PIGGY_USERDATA` 为该目录的父目录。 |

指定独立存档或使用临时目录时，程序只在档内发布接口。要让 DSH 主动发现这份存档，可在启动 piggy 时设置 `PIGGY_DSH_MARKER_DIR="$HOME/.dsh/dsh-piggy"`。这个变量指向放置标记的目录。

<details>
<summary>查看声音动效和系统网络的实拍</summary>

| 逐字配音 | 接口与已接收条数 |
| :---: | :---: |
| ![小猪说话声](docs/screenshots/settings-sound.png) | ![本机工作事件接口](docs/screenshots/settings-network.png) |

</details>

### 自定义钩子

从 `<存档目录>/work-endpoint/endpoint.json` 读取 `port` 与 `token`。请求发往 `http://127.0.0.1:<port>`，带上 `Authorization: Bearer <token>`。请勿分享发现文件、打印令牌或附加 `Origin`。进程重启或收到 401 后应重新读取发现文件。

| 请求 | 用途 |
| --- | --- |
| `GET /health` | 确认 `role` 为 `piggy-work-events`、`version` 为 1，读取 `eventTypes` 与 `batchLimit` |
| `POST /events` | 单条 JSON，限 16 KiB，返回 `accepted`、`duplicate` 和 `id` |
| `POST /events/batch` | `{"version":1,"events":[…]}`，每批 1–256 条，限 256 KiB，按输入顺序返回 `results` |

POST 使用 `Content-Type: application/json`。每条事件只含五个字段，以下示例用当前毫秒时间生成一条事件。

```js
const event = { version: 1, source: "opencode", id: "session-42/turn-7", type: "turn", at: Date.now() }
```

类型可选 `message`、`turn`、`tool`、`toolError`、`agentError`。不要发送对话正文、工具参数或输出。重试时保持原事件不变。桌宠按 `(source, id)` 去重，收据与累计进度落盘后才确认。接收窗口为过去 7 天至未来 5 分钟，最多保留 100,000 条收据、32 MiB。遇到 429 请遵守 `Retry-After: 60`。孵化且存活时，新的 `turn` 增加 3 点经验，`tool` 增加 1 点，其他事件不增加经验。每天最多通过工作事件获得 300 点经验，本地时间早上 6 点重置。旧收据不会重新计分。连续工作时小猪最多每 45 秒出声鼓励一次。

## 从源码构建

仓库固定 Rust 1.97.1。Windows 需要 Visual Studio C++ 构建工具、Windows SDK 和 `fxc.exe`。Linux 依赖见 [CI 工作流](https://github.com/CLICGGER-TYPES/piggy/blob/v0.1.4/.github/workflows/ci.yml)。在仓库根目录构建两个工作区。Windows 构建、测试和 Clippy 都要显式指定 `--target x86_64-pc-windows-msvc`，让目标程序静态链接 CRT，宿主过程宏保持动态链接。在 PowerShell 中也可先设置 `$env:CARGO_BUILD_TARGET = "x86_64-pc-windows-msvc"`，再运行以下命令。

```sh
cargo build --locked --release -p piggy-gpui --bin piggy -p piggy-room --bin piggy-room
cargo build --locked --release --manifest-path apps/piggy-scene/Cargo.toml --bin piggy-scene
```

运行 `target/release/piggy` 或 `target\x86_64-pc-windows-msvc\release\piggy.exe`。开发版会查找场景的 release 目录，也可用 `PIGGY_3D_RUNTIME` 指定文件。Linux 可用 `scripts/check-linux-deps.sh target/release/piggy` 检查运行依赖。

<details>
<summary>维护者发布说明</summary>

同步 `VERSION`、主工作区与场景 Cargo 清单及各自锁文件，执行 `scripts/check-version.sh` 与 `scripts/check-structure.sh`。夸克网盘入口是跨版本固定链接：最新正式版入口为 [piggy 最新正式版](https://pan.quark.cn/s/2c97245679ad)，总目录为[夸克总目录](https://pan.quark.cn/s/0ef88e5bda2d)。发布新版本时更新网盘内容并沿用这两个入口，避免更换旧帖中的链接。

只有在仓库已配置发布签名 Secret `PIGGY_RELEASE_KEY_HEX`（32 字节 Ed25519 私钥种子，十六进制）及变量 `PIGGY_RELEASE_PUBKEY_HEX`（对应公钥，十六进制）后，推送与 `VERSION` 一致的 `v*` 标签或手动运行 Release 工作流才会进行签名稳定发布。未配置签名时仅发布完整包供手动升级，不提供 `latest.json`、`piggy.update.pub` 或自动更新。

签名配置就绪后，Release 工作流会核对密钥、完整包和更新程序，并在 GitHub Releases 上传两个平台的完整包、主程序更新文件、`latest.json` 和 `SHA256SUMS.txt`。

</details>

## 许可

代码与文档采用 [MIT](LICENSE)。小猪立绘和表情素材的授权见 [LICENSE-ASSETS.md](LICENSE-ASSETS.md) 和 [Noto Emoji 许可](LICENSE-noto-emoji.txt)。
