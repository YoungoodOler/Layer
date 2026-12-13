import { useEffect, useRef, useState, type KeyboardEvent } from "react"
import { ArrowLeft } from "lucide-react"
import { useIsPresent } from "framer-motion"
import { useScrollFade } from "./useScrollFade"
import { closeSettings, configure, error, labels, modules, toggle, useLayer, type Config } from "./layer"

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
}
function Slider({ title, field, unit, min, max }: SliderProps) {
  const config = useLayer("config")
  const resizingWidth = useLayer("resizingWidth")
  const [draft, setDraft] = useState<string>()
  const value = draft ?? String(field === "width" ? resizingWidth ?? config.width : config[field])
  const bounded = Math.max(min, Math.min(max, Math.round(Number(value))))
  function commit() {
    if (draft && bounded !== config[field]) void configure({ [field]: bounded })
    setDraft(undefined)
  }
  return <div className="row slider-row">
    <label htmlFor={field}>{title}</label>
    <div className="slider flex items-center">
      <input type="range" aria-label={title} min={min} max={max} value={value ? bounded : config[field]}
        onChange={event => setDraft(event.target.value)}
        onPointerUp={commit} onLostPointerCapture={commit} onPointerCancel={commit}
        onBlur={commit} onKeyUp={commit} />
      <input id={field} type="number" inputMode="numeric" min={min} max={max} value={value}
        title={`${min} – ${max} ${unit}`}
        onFocus={e => e.target.select()} onChange={e => setDraft(e.target.value)}
        onBlur={commit} onKeyDown={e => {
          if (e.key === "Enter") e.currentTarget.blur()
          if (e.key === "Escape" && draft != null) {
            e.stopPropagation()
            setDraft(undefined)
          }
        }} />
      <span className="muted">{unit}</span>
    </div>
  </div>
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
    event.stopPropagation()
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
  const present = useIsPresent()
  const config = useLayer("config")
  const message = useLayer("error")
  const back = useRef<HTMLButtonElement>(null)
  const scrollArea = useScrollFade<HTMLDivElement>()
  useEffect(() => {
    if (!present) return
    back.current?.focus({ preventScroll: true })
    const escape = (e: globalThis.KeyboardEvent) => {
      if (e.key === "Escape" && !e.isComposing) closeSettings()
    }
    window.addEventListener("keydown", escape)
    return () => window.removeEventListener("keydown", escape)
  }, [present])
  const choose = <K extends keyof Config>(field: K) =>
    (value: Config[K]) => void configure({ [field]: value })
  return <div className="settings flex min-h-0 flex-1 flex-col" inert={!present}>
    <div className="settings-head flex shrink-0 items-center" data-drag="move">
      <button ref={back} className="icon" title="返回侧边栏 (Esc)" onClick={closeSettings}>
        <ArrowLeft size={17} />
      </button>
      设置
      <span className="layer-mark ml-auto mr-1.5" aria-hidden="true" />
    </div>
    <div ref={scrollArea} className="settings-body min-h-0 flex-1 overflow-y-auto">
    <section>
      <h2>外观</h2>
      <div className="row">主题
        <Choices choices={{ dark: "深色", light: "浅色", system: "跟随系统" }}
          selected={config.theme} choose={choose("theme")} />
      </div>
      <Slider title="不透明度" field="opacity" min={60} max={100} unit="%" />
      <Slider title="侧边栏宽度" field="width" min={280} max={600} unit="px" />
      <div className="row">位置
        <Choices choices={{ left: "左侧", right: "右侧" }} selected={config.side}
          choose={side => void configure({ side }, true)} />
      </div>
    </section>
    <section>
      <h2>交互与启动</h2>
      <Switch title="屏幕边缘触发" checked={config.edge} onChange={() => choose("edge")(!config.edge)} />
      {config.edge && <Slider title="展开延迟" field="openDelay" min={0} max={2000} unit="ms" />}
      <Slider title="收起延迟" field="closeDelay" min={0} max={5000} unit="ms" />
      <Shortcut hotkey={config.hotkey} />
      <Switch title="开机自启动" checked={config.autostart} onChange={() => choose("autostart")(!config.autostart)} />
    </section>
    <section>
      <h2>功能模块</h2>
      {modules.map(id =>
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
  </div>
}
