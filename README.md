# agentbar

tmux 顶部显示 session tab，底部在每个 window 旁显示 agent 状态。插件使用 tmux 的 `pane_program_state` 聚合 [OSC 7501](https://www.superlogical.com/rex/docs/build/program-status) 根状态，不读取 agent 日志。

使用会发送 OSC 7501 的 Claude Code、Codex 或 Pi 交互版本。未上报状态的 pane 不显示标记；同组优先级为等待 > 运行 > 空闲。

顶部 session tab 用整个背景颜色表示状态：

- 琥珀黄 `#E5C07B`：agent 在等你确认/输入
- 青蓝色 `#56B6C2`：agent 正在干活
- 默认灰色：agent 已完成/空闲，或该 session 没有 agent

当前选中的 session 保持绿色背景，不使用下划线；等待和运行状态色优先覆盖绿色。

底部 window 仍使用紧凑标记：

- 🔔 agent 在等你确认/输入
- ⚡ agent 正在干活
- 💤 agent 空闲、已完成或已因错误停止
- 无标记：该 window 没有上报状态的 pane

tmux 会自动把**当前活动 pane** 的根状态转发给声明支持 OSC 7501 的外层终端（如 Rex），无需启用 `allow-passthrough`。后台 pane 仍计入栏位，但不会转发给外层终端。是否展示状态或弹出通知由终端决定；插件不再发送系统通知或提供点击跳转。

## 安装（TPM）

```tmux
set -g @plugin 'fatpandac/agentbar'
```

然后 `prefix + I` 安装。首次加载自动从 GitHub Release 下载对应平台的预编译二进制（macOS arm64，Linux x86_64/arm64），无需 Rust 环境。

## 切换 session

- `prefix + Tab` / `prefix + Shift+Tab`：按顶栏顺序循环切换（repeat-time 内可连按）
- `Alt/Option + 1..9`：直接跳到顶栏第 N 个 session（插件绑在 root 表，无需 prefix）

### Cmd + 数字（需终端配合）

tmux 收不到 Cmd 键：终端只传字节流，`Ctrl`/`Alt` 有标准编码（`Alt+1` = `Esc 1`），而 macOS 的 Cmd 是应用层修饰键，没有编码，tmux 的 `bind` 也没有 `Super`/`Cmd` 修饰符。
所以要用 `Cmd + 数字`，得让终端把 `Cmd+N` 翻译成 `Esc N`（即 `Alt+N`），再由插件的 `M-1..M-9` 接住。

**Ghostty**（`~/.config/ghostty/config`）：

```
keybind = cmd+digit_1=text:\x1b1
keybind = cmd+digit_2=text:\x1b2
keybind = cmd+digit_3=text:\x1b3
# ... 以此类推到 cmd+digit_9
```

注意必须写 `digit_N`：`cmd+1` 不会覆盖 Ghostty 默认的 `super+digit_1=goto_tab:1`，配置看着生效实则被默认切标签页吃掉。
改完按 `Cmd+Shift+,` reload，用 `ghostty +list-keybinds | grep digit_1` 可确认。

**iTerm2**：Settings → Keys → Key Bindings，给 ⌘1..⌘9 选 “Send Escape Sequence”，内容填 `1`..`9`（需先关掉 Preferences → Keys 里自带的 ⌘数字切标签页）。

**其他终端**：只要能把 `Cmd+N` 发送成 `ESC` + 数字字符即可（WezTerm 用 `action=wezterm.action.SendString("\x1b1")`）。

代价：Cmd+1..9 被占用后不能再切终端自己的标签页。不想改终端配置就用 `Alt/Option + 1..9`（Ghostty 需 `macos-option-as-alt = true`）。

## 配置

```tmux
# 顶栏 tab 背景色（默认 #2e3b4e）
set -g @agentbar_bg '#2e3b4e'
```

## 要求

- agent 状态需要同时支持 OSC 7501 接收和转发的 tmux 构建（已在上游 `next-3.9` 验证；tmux 3.8 不支持 agent 状态）。
- 需保持较高刷新率：`set -g status-interval 1`
