<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="arte/mouser-animado-fondo-oscuro.svg">
  <img src="arte/mouser-animado.svg" width="360" alt="Mouser">
</picture>

**直线过去，直线出来。**

一款小巧的 Windows 工具，只专注一件事：让光标从一台显示器移到另一台时，**始终保持同样高度**。

[![Rust](https://img.shields.io/badge/Rust-2024-FF4F2E?style=flat-square&labelColor=343840&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Windows 10 or later](https://img.shields.io/badge/Windows-10%20%7C%2011-FF4F2E?style=flat-square&labelColor=343840)](https://github.com/NiButCrazy/mouser-zh/releases/latest)
[![Win32](https://img.shields.io/badge/API-Win32-FF4F2E?style=flat-square&labelColor=343840)](https://github.com/microsoft/windows-rs)
[![Direct2D](https://img.shields.io/badge/Graphics-Direct2D-FF4F2E?style=flat-square&labelColor=343840)](https://learn.microsoft.com/windows/win32/direct2d/direct2d-portal)
[![Latest release](https://img.shields.io/github/v/release/NiButCrazy/mouser-zh?style=flat-square&label=Release&color=FF4F2E&labelColor=343840)](https://github.com/NiButCrazy/mouser-zh/releases/latest)
[![License GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-FF4F2E?style=flat-square&labelColor=343840)](LICENSE)

本仓库是 [reiterstahl/mouser](https://github.com/reiterstahl/mouser) 的中文汉化增强版，基于上游 0.3.0 版本修改。

**[⬇ 下载 Mouser 中文汉化版 0.3.0 (.exe)](https://github.com/NiButCrazy/mouser-zh/releases/latest)**

[所有版本](https://github.com/NiButCrazy/mouser-zh/releases)

</div>

![左，Windows：光标从一台显示器跨到另一台，出来时低了 52 毫米。右，Mouser：保持直线跨屏](docs/img/cruce.svg)

<div align="center"><sub>按真实比例：27″ 竖屏与 31.5″ 横屏，均为 4K，在 Windows 里底部对齐排列。</sub></div>

## 相对上游的改动

- **简体中文界面**：新增中文语言，随 Windows 系统语言自动选择，也可在托盘右键菜单的「语言」里切换；配置文件写入 `idioma = zh`。西语、英语界面保持不变。
- **隐藏托盘图标**：在 `%APPDATA%\Mouser\mouser.ini` 中设置 `icono = no` 并重启 Mouser，即可隐藏时钟旁的托盘图标，程序继续在后台工作；改回 `icono = si` 再重启即恢复显示（默认显示）。该项仅由配置文件控制，不新增菜单项。
- **软件图标**：替换为 `recursos/icon.ico`（exe、窗口、启用状态的托盘图标）。
- **配置文件注释**：`mouser.ini` 头部注释改为西、英、中三语。
- **中文自述文件**：根目录 `README.md` 改为中文。

其余功能、算法与上游一致。

## 要解决的问题

你沿着显示器顶部移动鼠标，跨到旁边那台，光标却跑到了更低（或更高）的位置，然后就找不到它了。

原因在于 **Windows 按像素排列显示器，而每个显示器上像素的物理大小并不相同**。在 31.5″ 的 4K 显示器上，一个像素比 27″ 的大 17%。底部对齐，顶部就错位；顶部对齐，底部就错位。在 Windows 里怎么摆都无法让整条边对齐。

Mouser 改用毫米来排列显示器，按它们在桌面上的实际摆放来对齐。

![Mouser 在 Windows 上的窗口](docs/img/mouser-en.png)

<div align="center"><sub>Windows 上标称 27″ 和 32″ 的 ProArt 与 ROG 显示器。Mouser 按面板的真实尺寸计算。</sub></div>

## 原则

**对直线跨屏没有帮助的东西，一概不要。**

- 单个文件，无安装程序、无账号，除了屏幕本身无需任何设置。
- 常驻时钟旁，你不移动鼠标时它什么都不做。
- 永不联网。

## 使用方法

1. **打开 `mouser.exe`。** 它会识别你的显示器、分辨率和对角线尺寸。如果对角线不准，可以手动修正。
2. **拖动屏幕方块**，直到排列和你桌面上的摆放一致。
3. **点击「用引导线校准」。** 每块屏幕上会出现一条跟随鼠标高度的引导线。如果在两块屏幕之间断开了，用 <kbd>↑</kbd> 和 <kbd>↓</kbd> 调整到连成直线，按 <kbd>Enter</kbd> 保存。
4. **勾选「随 Windows 启动」**，之后就不用管它了。

## 功能

- **整条边等高**，而不只是某一个点，上下堆叠的显示器同样适用。
- **真实尺寸**：读取每台显示器上报的尺寸，也可以以 0.1 英寸为单位手动修正。
- **引导线**：不用尺子或卷尺，肉眼就能对齐；每 5 cm 的刻度还能顺便检验对角线是否填对。
- **Windows 跨不过去的地方也能跨**：只要桌面上那侧有显示器，即使 Windows 排列里该高度没有相接，也能过去。
- **旁边没有显示器的边**：光标会停住，即使更远处还有别的显示器，方便抓滚动条；如果愿意，也可以设置成跳到最近的显示器。
- **多套桌面**：每种显示器组合各记一套排列，旋转屏幕也会另记一套，插上后自动恢复。
- **不打扰游戏**：游戏锁定或隐藏光标时，Mouser 不会介入。
- **触摸、手写笔和远程桌面**照常工作。
- **支持中文、英语和西班牙语**，默认跟随 Windows；可在时钟旁图标的右键菜单里切换。
- 可以在图标右键菜单里**暂停**，也可以不碰鼠标直接用 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd> 暂停或恢复。
- 在 `%APPDATA%\Mouser\mouser.ini` 中写入 `icono = no` 并重启 Mouser 可**隐藏托盘图标**，后台继续工作；改回 `icono = si` 即恢复。

## 资源占用

在 Windows 11、GeForce RTX 4070 Ti SUPER、双 4K 显示器的电脑上实测：

| | 私有内存 | CPU |
|---|---:|---:|
| **后台常驻、鼠标静止** | **5.4 MB** | **0%** |
| 后台、鼠标持续移动 | 5.4 MB | 0.1% |
| 配置窗口打开时 | 66 MB | |

打开窗口时的占用几乎全部来自显卡驱动。关闭窗口后，Mouser 会由另一个不加载显卡驱动的新进程接手，内存回到 5.4 MB；旧进程要等新进程确认已经在工作后才退出。

## 当前状态

**版本 0.3.0**，适用于 64 位 Windows 10 及以上。已在双 4K（27″ 与 31.5″）的电脑上使用，也在 Wine 下测试过。

目前：

- **未做代码签名**，SmartScreen 可能弹出警告：点「更多信息」，再点「仍要运行」。
- **前景是管理员权限窗口时**（如任务管理器），光标会按 Windows 原生方式跨屏：Windows 不会把鼠标事件交给普通权限的程序。把 Mouser 也以管理员身份运行即可避免。

卸载：取消勾选「随 Windows 启动」，从托盘图标退出，然后删除 `mouser.exe` 和 `%APPDATA%\Mouser` 文件夹。

## 操作

| 操作 | 键盘 | 鼠标 |
|---|---|---|
| 选择另一台显示器 | <kbd>Tab</kbd> | 点击 |
| 移动选中的显示器 | <kbd>←</kbd> <kbd>→</kbd> <kbd>↑</kbd> <kbd>↓</kbd>，每次 1 毫米 | 拖动，或用方向按钮 |
| 每次移动 1 厘米 | <kbd>Shift</kbd>+方向键 | |
| 修改对角线尺寸 | 输入数字后按 <kbd>Enter</kbd> | <kbd>−</kbd> 和 <kbd>+</kbd> 按钮 |
| 隐藏窗口 | <kbd>Esc</kbd> | 关闭窗口 |
| 再次打开窗口 | | 点击时钟旁的图标 |
| 在任意程序中暂停或恢复 | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd> | 右键点击图标 |
| 随 Windows 启动、切换语言或退出 | | 右键点击图标 |

**引导线界面中：**

| 操作 | 键盘 | 鼠标 |
|---|---|---|
| 选择要查看的高度 | | 移动鼠标 |
| 将选中屏幕的引导线移动 1 毫米 | <kbd>↑</kbd> <kbd>↓</kbd> | 滚轮 |
| 移动 0.2 毫米 | <kbd>Shift</kbd>+<kbd>↑</kbd> <kbd>↓</kbd> | <kbd>Shift</kbd>+滚轮 |
| 选择另一台显示器 | <kbd>Tab</kbd> | |
| 保存 / 取消 | <kbd>Enter</kbd> / <kbd>Esc</kbd> | |

## 工作原理

1. **一切换算成毫米。** 由分辨率和对角线算出每台显示器上一个像素的物理大小，排列记录每台显示器在桌面上的位置。
2. **在 Windows 处理之前看到每一次移动。** 光标还在同一台显示器内时，什么都不做。
3. **即将跨屏时才计算落点。** 找到该侧该高度对应的屏幕，把光标放到匹配的位置，并保留移动的冲量。
4. **鼠标从不等待。** 钩子运行在独立线程中，与窗口分开，也不读磁盘。
5. **暂停时或只有一台显示器时停止监听**，钩子会被完全卸载。
6. **在解锁会话、唤醒电脑或显示器变化时重新挂上钩子**；每 10 秒还会检查一次 Windows 是否悄悄摘掉了钩子。如果无法工作，会给出提示并持续重试。

## 安全与隐私

- 它能看到鼠标移动，是因为需要据此修正；不会保存，也不会发送到任何地方。
- **不监听键盘**，只读取你在它自己窗口里按下的按键；暂停快捷键由 Windows 直接通知它。
- 不建立任何网络连接，连检查新版本也不做。
- 不请求管理员权限。
- 绘图用的系统库只从 Windows 目录加载，不会从 Mouser 所在目录加载。
- 只会写入 `%APPDATA%\Mouser\mouser.ini` 这个可读的文本文件，以及你勾选开机启动时写入的启动项。

## 测试方式

测试会设置两台虚拟 4K 显示器：27″ 竖屏和 31.5″ 横屏，在 25 个高度上双向移动鼠标，测量光标出来的位置：

| 50 次跨屏 | 高度发生偏移 | 最大偏差 |
|---|---:|---:|
| Mouser 暂停 | 42 | 85 mm |
| **Mouser 启用** | **0** | **0.08 mm** |

| 测试项 | 检查内容 | 结果 |
|---|---|---|
| 计算 | 四个方向跨屏、边角、快速移动、三台显示器、错误上报的尺寸、损坏的设置文件 | 通过 |
| 随机桌面 | 3000 种随机的 2 到 5 台不同尺寸显示器组合：始终直线跨屏、不跨越空隙、每台屏幕都可到达 | 通过 |
| 故意制造故障 | Windows 拒绝挂钩或无声摘钩、配置无法保存、接替进程起不来 | 能恢复，Wine 下通过 |
| 按住按键时 | 同样的 50 次跨屏，模拟拖动窗口 | Wine 下通过 |
| 锁定光标 | 程序像游戏一样把光标限制在一台显示器内，Mouser 会尊重该限制 | Wine 下通过；真实游戏待测 |
| 语言 | 菜单切换、记住选择、对角线接受句点或逗号 | Wine 下通过 |
| 会话 | 快速暂停/恢复，以及开着引导线解锁 | Wine 下通过 |
| 拔掉显示器 | 重新插上后恢复原来的排列 | Wine 下通过 |
| 模拟真人操作 | 输入对角线、拖动屏幕、使用引导线、保存与取消、隐藏并重新打开窗口 | Wine 下通过 |
| 关闭再打开窗口 | 后台只保留一个 Mouser，排列不变 | Wine 与 Windows 下通过 |
| 真实 Windows | 两台 4K（27″ 与 31.5″）之间 50 次跨屏 | 通过，最大偏差 0.09 mm |

## 技术栈

| 技术 | 在这里的用途 |
|---|---|
| [Rust](https://www.rust-lang.org) | 整个程序编译为原生代码，无运行时、无 UI 框架 |
| [windows-rs](https://github.com/microsoft/windows-rs) | 直接调用 Windows API |
| Win32 | 窗口、托盘图标和鼠标钩子 |
| Direct2D 与 DirectWrite | 绘制窗口和引导线 |
| EDID | 显示器上报型号与尺寸的数据表 |
| Docker、MinGW-w64、Wine 与 Xorg | 在 Linux 下交叉构建和测试 Windows 版本 |

## 项目结构

| 文件或目录 | 内容 |
|---|---|
| `src/geometria.rs` | 以毫米表示的桌面，以及跨屏时光标应该去的位置 |
| `src/gancho.rs` | 监听鼠标并修正跨屏 |
| `src/edid.rs`、`src/monitores.rs` | 有哪些显示器以及它们的尺寸 |
| `src/config.rs` | Mouser 记住的配置（含 `icono` 托盘图标开关） |
| `src/idioma.rs` | 所有界面文案：西班牙语、英语和中文 |
| `src/ventana.rs`、`src/vistas.rs`、`src/pintura.rs` | 窗口、引导线和托盘图标 |
| `src/marca.rs`、`arte` | 标志与动画 |
| `recursos/icon.ico` | 软件图标 |
| `examples/probar.rs` | 移动鼠标并测量落点 |
| `tools` | 构建、测试、图标以及上面的示意图 |

代码和注释以西班牙语书写。

## 构建

在 Windows 上只需要 Rust 工具链：

```powershell
cargo test
cargo build --release   # 产物为 mouser.exe
```

原项目也提供了 Linux + Docker 的交叉构建与测试脚本：

```bash
tools/compilar.sh          # 测试、lint 和构建；在 dist/ 生成 mouser.exe 及许可证
tools/probar.sh            # 在 Wine 下用两台虚拟显示器测试；截图保存到 .cache/humo
tools/probar.sh cruces     # 只跑其中一部分：cruces、ventana、sistema、aspecto、idiomas、sesion、relevo、fallas、rechazo、sordo 或 disco
```

## 许可证

Mouser 是基于 [GPL-3.0](LICENSE) 的自由软件：你可以使用、研究、分享和修改它。如果你分发自己的版本，必须以相同许可证共享源代码。

每个发布版本都附带 `LICENCIAS.txt`，列出所用库的许可证。