import { useState, type KeyboardEvent } from "react"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { X } from "lucide-react"
import { configure, error, labels, toggle, useLayer, type Config } from "./layer"

interface SwitchProps {
  title: string
  checked: boolean
  onChange: () => void
}
function Switch({ title, checked, onChange }: SwitchProps) {
  return <button type="button" className="row" role="switch" aria-checked={checked} onClick={onChange}>
    {title}<span className="switch" />
  </button>
}

type NumericField = "opacity" | "width" | "openDelay" | "closeDelay" | "interval"
interface SliderProps {
  title: string
  field: NumericField
  unit: string
  min: number
  max: number
  step?: number
}
function Slider({ title, field, unit, min, max, step = 1 }: SliderProps) {
  const config = useLayer("config")
  const [draft, setDraft] = useState<number>()
  const value = draft ?? config[field]
  function commit() {
    if (draft != null && draft !== config[field]) {
      void configure({ [field]: draft })
    }
    setDraft(undefined)
  }
  return <label className="row">
    {title}
    <div className="slider flex items-center">
      <input type="range" min={min} max={max} step={step} value={value}
        onChange={event => setDraft(event.target.valueAsNumber)}
        onPointerUp={commit} onPointerCancel={commit} onBlur={commit} onKeyUp={commit} />
      <span className="muted tabular-nums">{value} {unit}</span>
    </div>
  </label>
}

function Choices<T extends string>({ choices, selected, choose }: {
  choices: Record<T, string>
  selected: T
  choose: (v: T) => void
}) {
  return <div className="choices flex">
    {(Object.keys(choices) as T[]).map(key => <button key={key} aria-pressed={key === selected}
      onClick={() => choose(key)}>{choices[key]}</button>)}
  </div>
}

function Shortcut({ hotkey }: { hotkey: string }) {
  const [record, setRecord] = useState(false)
  function onKeyDown(event: KeyboardEvent<HTMLButtonElement>) {
    if (!record || event.key === "Tab") return
    event.preventDefault()
    if (event.repeat || ["Alt", "Shift", "Control", "Meta"].includes(event.key)) return
    if (event.key !== "Escape") {
      const modifiers = [event.ctrlKey && "Ctrl", event.altKey && "Alt",
        event.shiftKey && "Shift", event.metaKey && "Super"].filter(Boolean)
      if (!modifiers.length) {
        error("请同时按下 Ctrl、Alt、Shift 或 Win")
        return
      }
      const key = event.code.replace(/^(Key|Digit)/, "")
      void configure({ hotkey: [...modifiers, key].join("+") })
    }
    setRecord(false)
    event.currentTarget.blur()
  }
  return <div className="row">
    全局快捷键
    <button className="shortcut" title="点击录制快捷键，按 Esc 取消"
      onClick={() => setRecord(!record)} onKeyDown={onKeyDown} onBlur={() => setRecord(false)}>
      {record ? "请按组合键…" : hotkey ? hotkey.replace("Super", "Win").split("+").join(" + ") : "点击设置"}
    </button>
  </div>
}

export function Settings() {
  const config = useLayer("config")
  const message = useLayer("error")
  const choose = <K extends keyof Config>(field: K) =>
    (value: Config[K]) => void configure({ [field]: value })
  return <main className="settings flex h-full flex-col">
    <div className="settings-head flex shrink-0 items-center">
      <div className="grow" onMouseDown={e => {
        if (e.button === 0) void getCurrentWindow().startDragging().catch(error)
      }}>设置</div>
      <button className="icon" title="关闭" onClick={() => void getCurrentWindow().close().catch(error)}>
        <X size={16} />
      </button>
    </div>
    <div className="settings-body min-h-0 flex-1 overflow-y-auto">
    <section>
      <h2>外观</h2>
      <div className="row">主题
        <Choices choices={{ dark: "深色", light: "浅色", system: "跟随系统" }}
          selected={config.theme} choose={choose("theme")} />
      </div>
      <Slider title="不透明度" field="opacity" min={60} max={100} unit="%" />
      <Slider title="侧边栏宽度" field="width" min={280} max={600} unit="px" />
      <div className="row">位置
        <Choices choices={{ left: "左侧", right: "右侧" }} selected={config.side} choose={choose("side")} />
      </div>
    </section>
    <section>
      <h2>交互与启动</h2>
      <Switch title="屏幕边缘触发" checked={config.edge} onChange={() => choose("edge")(!config.edge)} />
      {config.edge && <Slider title="展开延迟" field="openDelay" min={0} max={2000} step={10} unit="ms" />}
      <Slider title="收起延迟" field="closeDelay" min={0} max={5000} step={10} unit="ms" />
      <Shortcut hotkey={config.hotkey} />
      <Switch title="开机自启动" checked={config.autostart} onChange={() => choose("autostart")(!config.autostart)} />
    </section>
    <section>
      <h2>功能模块</h2>
      {config.order.map(id =>
        <Switch key={id} title={labels[id]} checked={!config.disabled.includes(id)}
          onChange={() => choose("disabled")(toggle(config.disabled, id))} />)}
      <Slider title="资源采样间隔" field="interval" min={1} max={10} unit="秒" />
    </section>
    <section>
      <h2>剪贴板隐私</h2>
      <Switch title="记录图片" checked={config.images} onChange={() => choose("images")(!config.images)} />
      <Switch title="过滤疑似敏感内容" checked={config.sensitive}
        onChange={() => choose("sensitive")(!config.sensitive)} />
      <p className="muted">过滤可能有遗漏，复制密码等私密内容前请暂停监听。</p>
    </section>
    </div>
    {message && <div role="alert" className="alert">{message}</div>}
  </main>
}
