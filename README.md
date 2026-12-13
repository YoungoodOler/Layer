<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/mark-light.png">
    <source media="(prefers-color-scheme: light)" srcset="src-tauri/icons/mark-dark.png">
    <img src="src-tauri/icons/icon.png" width="76" height="76" alt="Layer 图标">
  </picture>
</p>
<h1 align="center">Layer</h1>
<p align="center">Windows 侧栏，随手记便签、翻看剪贴板、查看系统占用，也能用指令计算和搜索。</p>
<p align="center">
  <a href="https://github.com/YoungoodOler/Layer/releases/latest/download/Layer.exe"><strong>下载 Layer.exe · Windows 11 x64</strong></a>
  · <a href="CHANGELOG.md">更新日志</a>
</p>

运行 `Layer.exe` 后，把鼠标移到屏幕右边缘即可展开侧栏。按 **Ctrl + Alt + Space** 可以直接输入指令。

便签自动保存在本机。剪贴板保留最近 5 条记录，点击即可重新复制，悬停在图片上可查看大图。

## 全部指令

[计算](#计算) · [便签](#便签) · [剪贴板](#剪贴板) · [网站与搜索](#网站与搜索) · [文件夹与系统工具](#文件夹与系统工具) · [声音与屏幕](#声音与屏幕) · [锁屏与电源](#锁屏与电源) · [侧栏](#侧栏) · [开发快捷方式](#开发快捷方式)

指令名不区分大小写，用空格隔开指令和参数。按 **Enter** 执行，按 **↑ / ↓** 翻看历史，按 **Esc** 清空输入和结果。

下表中，`<参数>` 必填，`[参数]` 可省略。输入时去掉括号，例如 `gh` 打开 GitHub 首页，`gh tauri` 搜索 tauri。

### 计算

输入 `math <算式>`，按 **Enter** 查看结果。点击结果或在指令框按 **Ctrl + C** 复制数值，按 **↑** 调回算式继续修改。

| 运算 | 输入示例 | 结果 |
| --- | --- | --- |
| 四则运算与括号，乘除也可用 `*` 和 `/` | `math (12 + 3) × 4 ÷ 2` | `30` |
| 乘方 `^` 与平方根 `sqrt` | `math sqrt(3^2 + 4^2)` | `5` |
| 取余 `%` | `math 17 % 5` | `2` |
| 绝对值 `abs` | `math abs(-8)` | `8` |
| 三角函数 `sin`、`cos`、`tan`，角度用弧度表示 | `math sin(π / 2)` | `1` |
| 自然对数 `ln` 与常用对数 `log` | `math ln(e) + log(100)` | `3` |

支持常数 `pi`（或 `π`）、`e` 和科学计数法（如 `1e-3`）。乘号不能省略，例如写 `2 * pi`。

### 便签

| 指令 | 作用 |
| --- | --- |
| `note <内容>` | 在便签末尾追加一行，例如 `note 明天复习高数` |
| `note clear` | **确认后**清空整张便签，无法撤销 |

### 剪贴板

| 指令 | 作用 |
| --- | --- |
| `clip <编号>` | 将第 1～5 条记录复制到系统剪贴板，`clip 1` 是最新一条 |
| `clip pause` | 暂停记录新内容，保留已有记录 |
| `clip resume` | 恢复记录新内容 |
| `clip clear` | 立即清空 Layer 的剪贴板历史，系统剪贴板当前内容不变 |

### 网站与搜索

别名和原指令用法相同。搜索多个关键词时直接用空格分隔，无需加引号。

| 指令 | 别名 | 作用与示例 |
| --- | --- | --- |
| `lg [题号]` | `luogu` | 打开洛谷首页，`lg P1032` 直接打开题目 |
| `gh [关键词]` | `github` | 打开 GitHub 首页，`gh tauri` 搜索相关项目和内容 |
| `gg <关键词>` | `google` | 用 Google 搜索，例如 `gg C++ 排序` |
| `arxiv <关键词>` | — | 在 arXiv 搜索论文，例如 `arxiv graph theory` |
| `scholar <关键词>` | — | 在 Google 学术搜索文献，例如 `scholar attention mechanism` |
| `blog` | — | 打开作者博客 [youngkx.cn](https://youngkx.cn/) |
| `gpt` | `chatgpt` | 打开 ChatGPT |
| `claude` | — | 打开 Claude |

### 文件夹与系统工具

| 指令 | 作用 |
| --- | --- |
| `explorer` | 打开文件资源管理器 |
| `downloads` | 打开当前用户的「下载」文件夹 |
| `desktop` | 打开当前用户的「桌面」文件夹 |
| `taskmgr` | 打开任务管理器 |
| `terminal` | 打开 Windows Terminal，启动失败时改用命令提示符（cmd） |
| `settings` | 打开 Windows 设置。要调整 Layer，请点击指令框旁的齿轮 |

### 声音与屏幕

| 指令 | 作用 |
| --- | --- |
| `volume <数值>`（别名 `vol`） | 设置默认播放设备的音量，填 0～100 的整数。例如 `vol 50` 调至 50% |
| `mute` | 切换默认播放设备的静音状态 |
| `display off` | 立即关闭显示器，电脑继续运行 |

### 锁屏与电源

| 指令 | 作用 |
| --- | --- |
| `lock` | 立即锁定 Windows |
| `sleep` | 立即让电脑进入睡眠 |
| `shutdown` | **确认后**立即关机，请先保存文件 |
| `reboot` | **确认后**立即重启，请先保存文件 |

### 侧栏

| 指令 | 作用 |
| --- | --- |
| `pin` | 固定侧栏，鼠标移开后保持展开。再次执行取消固定 |
| `hide` | 收起侧栏，Layer 继续在后台运行 |
| `exit` | 退出 Layer，清空本次运行的剪贴板历史和指令历史 |

### 开发快捷方式

这些指令依赖作者本机的 VS Code 和项目路径。在其他电脑上使用前，请按本机环境修改 [projects.rs](src-tauri/src/commands/projects.rs) 并重新编译。Layer 项目路径在编译时确定。

| 指令 | 作用 |
| --- | --- |
| `code` | 新开一个 VS Code 窗口 |
| `cpp` | 用 VS Code 打开 C++ 代码目录 |
| `study` | 执行 `cpp` 并打开洛谷首页 |
| `blog src` | 用 VS Code 打开博客源码目录 |
| `blog dev` | 在博客目录运行 `npm run dev`，启动本地开发服务 |
| `layer src` | 用 VS Code 打开 Layer 源码目录 |
| `layer dev` | 启动 Layer 开发脚本并退出当前实例。已处于开发模式时不可重复启动 |
