<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/mark-light.png">
    <source media="(prefers-color-scheme: light)" srcset="src-tauri/icons/mark-dark.png">
    <img src="src-tauri/icons/icon.png" width="76" height="76" alt="Layer 图标">
  </picture>
</p>
<h1 align="center">Layer</h1>
<p align="center">贴在 Windows 桌面边缘的便签、剪贴板、资源监控和指令框。</p>
<p align="center">
  <a href="https://github.com/YoungoodOler/Layer/releases/latest/download/Layer.exe"><strong>下载 Layer.exe · Windows x64</strong></a>
  · <a href="CHANGELOG.md">更新日志</a>
  · <a href="#自定义指令">指令速查</a>
  · <a href="#新增自定义指令">扩展指令</a>
</p>

## 快速上手

下载后直接运行 `Layer.exe`。Layer 默认隐藏在系统托盘中。把鼠标移到屏幕右边缘与侧栏高度对应的那一段即可展开。触发范围随侧栏的位置和高度调整，左侧同理。也可以按 <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Space</kbd> 直接开始输入指令。

试试输入 `note 明天复习高数`，按 <kbd>Enter</kbd>，便签里就会多出一行。再输入 `lg P1032`，默认浏览器会打开对应的洛谷题目。

- **鼠标呼出**不会抢走当前窗口的输入焦点。离开侧栏后会延迟收起，编辑便签、输入指令或固定侧栏时保持展开。
- **移动侧栏**时，拖动顶部短横条或模块标题。靠近屏幕左右边缘时自动吸附，跨过屏幕中线后切换唤出侧。也可以在设置中选择左侧或右侧重新贴边。
- **调整大小**时，拖动上沿或下沿改变高度。右侧栏拖左边界调宽，左侧栏拖右边界调宽，松手后同步到设置。位置和大小会自动保存。
- **布局**从上到下依次为便签、剪贴板和系统监控。改变高度时只有便签伸缩，达到最小高度后模块区可以滚动。主内容区、便签、剪贴板和设置页的底部渐隐表示下方还有内容，滚到底后渐隐消失。
- **侧栏设置**从底栏齿轮或托盘菜单进入，按 Esc 或点左上角箭头返回。不透明度、宽度、展开和收起延迟、采样间隔都能拖动滑条或直接输入，按回车或移开焦点保存。
- **托盘**图标支持单击切换显示。右键菜单可打开设置或完全退出。开机自启动默认关闭。
- **图标**使用透明背景。指令栏和设置页的图标跟随侧栏主题，托盘图标跟随 Windows 任务栏的明暗模式。

运行环境为 Windows 11 x64 和 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。直接使用发布版不需要安装 Node.js 或 Rust。

## 自定义指令

以下是当前版本注册的全部 **37 条指令**。`[参数]` 表示可选，`<参数>` 表示必填。实际输入时省略括号。

| 操作 | 行为 |
| --- | --- |
| <kbd>Enter</kbd> | 执行指令。成功后清空输入，失败时保留内容并提示原因 |
| <kbd>↑</kbd> / <kbd>↓</kbd> | 浏览本次运行中成功执行的指令，回到最新位置时恢复草稿 |
| <kbd>Esc</kbd> | 清空当前输入 |
| 指令名与别名 | 不区分英文大小写，优先匹配完整子指令。`BLOG DEV` 与 `blog dev` 等效 |
| 文本参数 | 保留大小写和内部空格。多词搜索可直接输入，无需引号 |

### 网页指令

默认浏览器负责打开网页。搜索关键词会进行 URL 编码。未固定时，执行成功后自动收起。

| 指令 | 别名 | 示例 | 功能 |
| --- | --- | --- | --- |
| `lg [题号]` | `luogu` | `lg`、`lg P1032` | 打开洛谷首页或指定题目 |
| `gh [关键词]` | `github` | `gh`、`gh transformer` | 打开 GitHub 首页或搜索关键词 |
| `arxiv <关键词>` | — | `arxiv graph neural network` | 在 arXiv 搜索论文 |
| `scholar <关键词>` | — | `scholar computer vision` | 在 Google Scholar 搜索论文 |
| `gg <关键词>` | `google` | `gg C++ 中文教程` | 使用 Google 搜索 |
| `blog` | — | `blog` | 打开 [youngkx.cn](https://youngkx.cn/) |
| `gpt` | `chatgpt` | `gpt` | 打开 ChatGPT |
| `claude` | — | `claude` | 打开 Claude |

### 系统指令

> [!WARNING]
> `shutdown` 和 `reboot` 会弹出确认框，确认后立即执行，请先保存文件。`lock`、`sleep` 和 `display off` 按回车后直接执行。

| 指令 | 功能 |
| --- | --- |
| `lock` | 锁定电脑 |
| `sleep` | 让电脑进入睡眠状态 |
| `shutdown` | 确认后关机 |
| `reboot` | 确认后重启 |
| `volume <音量>` | 设置默认输出设备的音量，范围为 0–100 的整数。例如 `volume 50` 或 `vol 50` |
| `mute` | 切换默认输出设备的静音状态 |
| `display off` | 关闭显示器 |
| `taskmgr` | 打开任务管理器 |
| `terminal` | 打开 Windows Terminal，无法启动时改用命令提示符 |
| `settings` | 打开 Windows 设置。Layer 自身的设置位于侧栏齿轮和托盘菜单中 |
| `explorer` | 打开文件资源管理器 |
| `downloads` | 打开当前用户的下载目录 |
| `desktop` | 打开当前用户的桌面目录 |

`volume` 和 `mute` 执行后保持展开。其他系统指令在未固定时会请求收起侧栏。

### 开发与学习指令

> [!IMPORTANT]
> 这些指令使用构建时的本地路径。发布版采用作者电脑上的配置，其他电脑可能无法直接使用。请先按自己的环境修改 [projects.rs](src-tauri/src/commands/projects.rs)，再[从源码构建](#从源码构建)。

| 指令 | 功能 |
| --- | --- |
| `code` | 打开新的 VS Code 窗口 |
| `cpp` | 用 VS Code 打开 C++ 练习工作区 |
| `blog dev` | 在博客目录打开命令提示符并运行 `npm.cmd run dev` |
| `blog src` | 用 VS Code 打开博客源码目录 |
| `layer dev` | 启动 Layer 开发脚本并退出发布版，让开发版接管单实例 |
| `layer src` | 用 VS Code 打开构建时的 Layer 源码目录 |
| `study` | 打开 C++ 练习工作区和洛谷首页 |

`CODE`、`CPP`、`BLOG` 分别对应编辑器程序、练习目录和博客目录。`LAYER` 由编译时的项目位置推导。开发服务器的输出保留在启动它的终端中。

### Layer 内部指令

| 指令 | 功能 |
| --- | --- |
| `note <内容>` | 在便签末尾另起一行追加文本，例如 `note 明天复习高数` |
| `note clear` | 确认后清空便签 |
| `clip <编号>` | 重新复制第 1–5 条记录，例如 `clip 1`。编号 1 代表最新记录 |
| `clip clear` | 清空 Layer 的历史记录，保留 Windows 剪贴板当前内容 |
| `clip pause` | 暂停监听，保留已有记录 |
| `clip resume` | 恢复监听后续复制事件 |
| `pin` | 切换固定状态 |
| `hide` | 立即收起侧栏，固定时也可使用 |
| `exit` | 完全退出 Layer，结束托盘驻留 |

## 数据与隐私

- **便签**是单个纯文本区，编辑后自动保存。`%LOCALAPPDATA%\cn.youngkx.layer\` 下的 `note.txt`、`config.json`、`window.json` 分别保存便签、设置和窗口位置，均为本地明文。
- **剪贴板**最多保留最近 5 条去重记录。文本、链接、代码或图片均可点击重新复制。剪贴板历史和指令历史只保存在内存中，退出后清空。
- **图片**在列表里直接显示缩略图和尺寸，悬停时会在侧栏外、靠屏幕中心的一侧显示放大预览。开启「记录图片」后，复制单张本地 PNG、JPEG、BMP、WebP 或 GIF 文件也会记录图片内容。点击时复制静态图像，动图取首帧。
- **敏感内容**默认依据剪贴板标记和文本特征过滤。过滤可能遗漏密码，也无法识别图片中的文字。处理私密信息前建议执行 `clip pause`。
- **大内容限制**包括 2 MiB 的 UTF-16 文本、64 MiB 的图像输入或解码分配，以及 32 MiB 的重新编码 PNG。超限内容会跳过。
- **系统监控**默认每秒刷新一次。CPU 取系统时间差，GPU 汇总同一引擎的进程占用后取最忙的硬件引擎，RAM 取物理内存使用率。采样不足时显示 `N/A`。隐藏窗口或在设置里关闭监控模块时暂停采样，不保存历史。
- Layer 不上传便签和剪贴板。主动执行网页搜索时，查询内容会通过默认浏览器发送给相应的网站。

## 从源码构建

前端使用 React、TypeScript、Tailwind CSS、Framer Motion 和 Lucide，桌面端使用 Tauri 2、Rust 和 Windows API。

准备好 Git、Node.js 与 npm、Rust stable 的 x64 MSVC 工具链、Visual Studio C++ Build Tools、Windows SDK 和 WebView2。使用标准开发环境即可，仓库不包含本地 `.tools` 目录。

```powershell
git clone https://github.com/YoungoodOler/Layer.git
Set-Location Layer
npm.cmd ci
.\scripts\layer.ps1 build
```

构建完成后运行 `out\Layer.exe`。使用 `.\scripts\layer.ps1 dev` 启动开发模式。调试前先退出正在运行的发布版，避免触发单实例限制。

构建后可用 `cargo clean --manifest-path src-tauri/Cargo.toml` 清除 Rust 编译产物，保留 `out\Layer.exe`。使用独立的便携工具链时，可在本机的 `.tools\toolchain.txt` 中写入工具根目录的绝对路径，目录结构见 [env.ps1](scripts/env.ps1)。

## 新增自定义指令

注册中心位于 [commands/mod.rs](src-tauri/src/commands/mod.rs)。在对应模块的 `LIST` 中注册一项即可沿用现有输入框、参数检查、确认框和错误提示。

| 文件 | 负责的指令 |
| --- | --- |
| [web.rs](src-tauri/src/commands/web.rs) | 网页和搜索 |
| [system.rs](src-tauri/src/commands/system.rs) | 系统操作与目录 |
| [dev.rs](src-tauri/src/commands/dev.rs) | 开发环境和学习流程 |
| [internal.rs](src-tauri/src/commands/internal.rs) | 便签、剪贴板和侧栏状态 |

例如，想用 `docs serde` 搜索 Rust 文档，可在 `web.rs` 的 `LIST` 数组中加入下面这一项。此示例未内置在发布版中。

```rust
cmd(&["docs", "rsdoc"], Need, true, |_, query| {
    search("https://docs.rs/releases/search", "query", query)
}),
```

1. 第一个名称是主指令，后续名称是别名。名称可包含空格，例如 `blog dev`。
2. `No` 禁止参数，`Opt` 允许省略，`Need` 要求至少一个非空参数。数值范围、题号等业务规则由处理函数校验。
3. 第三个参数为 `true` 时，执行成功且窗口未固定就会自动收起。设为 `false` 则保持当前状态。
4. 处理函数接收应用句柄和参数文本，返回 `Ok(())` 或简短的错误信息。危险操作在 `cmd(...)` 后链式调用 `.confirm("确认执行此操作？")`。
5. 将固定的可执行文件和启动参数写入代码配置。不要把输入框内容直接交给 Shell 执行。

修改后重新构建。只验证指令解析、URL 编码和参数边界时，可在项目根目录运行以下命令。

```powershell
. .\scripts\env.ps1
cargo test --manifest-path src-tauri/Cargo.toml --release --features custom-protocol --lib commands::
```
