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

## 常用指令

输入指令后按 **Enter** 执行，按 **↑ / ↓** 翻看历史，按 **Esc** 清空输入。

| 试试输入 | 效果 |
| --- | --- |
| `math (12 + 3) × 4` | 算出 `60`，点击结果或按 Ctrl+C 复制 |
| `math sqrt(3^2 + 4^2)` | 算出 `5` |
| `note 明天复习高数` | 在便签末尾追加一行 |
| `clip 1` | 重新复制最新一条记录 |
| `lg P1032` | 打开洛谷题目 |
| `gh tauri` | 在 GitHub 搜索 tauri |
| `vol 50` | 把音量调到 50% |
| `pin` | 固定或取消固定侧栏 |

<details>
<summary>更多指令</summary>

| 用途 | 指令 |
| --- | --- |
| 清空便签 | `note clear`（需确认） |
| 剪贴板 | `clip 1` 到 `clip 5` 按序号复制，`clip pause` 暂停记录，`clip resume` 恢复记录，`clip clear` 清空历史 |
| 搜索 | `gg`、`arxiv`、`scholar` 后接关键词 |
| 打开网站 | `lg`、`gh`、`blog`、`gpt`、`claude` |
| 打开目录 | `explorer`、`downloads`、`desktop` |
| 系统工具 | `taskmgr`、`terminal`、`settings` |
| 声音与屏幕 | `volume 50` 调音量，`mute` 切换静音，`display off` 关闭屏幕 |
| 锁屏与电源 | `lock` 锁屏，`sleep` 睡眠，`shutdown` 关机和 `reboot` 重启需确认 |
| 侧栏 | `hide` 收起，`exit` 退出 |
| 作者本机的开发快捷方式 | `code`、`cpp`、`study`、`blog dev`、`blog src`、`layer dev`、`layer src` |

</details>
