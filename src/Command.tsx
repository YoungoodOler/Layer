import { useEffect, useRef, useState, type KeyboardEvent } from "react"
import { ChevronRight, Pin, Settings } from "lucide-react"
import { error, execute, openSettings, useLayer } from "./layer"

export function Command({ onRun }: { onRun: (running: boolean) => void }) {
  const pinned = useLayer("pinned")
  const focusRequest = useLayer("focusRequest")
  const visible = useLayer("visible")
  const message = useLayer("error")
  const input = useRef<HTMLInputElement>(null)
  const history = useRef<string[]>([])
  const draft = useRef("")
  const index = useRef(-1)
  const [value, setValue] = useState("")
  const [running, setRunning] = useState(false)

  useEffect(() => {
    if (focusRequest > 0) input.current?.focus({ preventScroll: true })
  }, [focusRequest])
  useEffect(() => {
    if (!visible && document.activeElement instanceof HTMLElement) document.activeElement.blur()
  }, [visible])

  async function keyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.nativeEvent.isComposing || event.keyCode === 229 || running) return
    const { key } = event
    if (key === "Escape") {
      index.current = -1
      setValue("")
      error("")
    } else if (key === "ArrowUp" || key === "ArrowDown") {
      event.preventDefault()
      if (index.current === -1) draft.current = value
      index.current = Math.max(-1, Math.min(history.current.length - 1,
        index.current + (key === "ArrowUp" ? 1 : -1)))
      setValue(history.current[index.current] ?? draft.current)
      requestAnimationFrame(() => input.current?.setSelectionRange(1e6, 1e6))
    } else if (key === "Enter" && !event.repeat && value.trim()) {
      event.preventDefault()
      setRunning(true)
      onRun(true)
      error("")
      try {
        await execute(value)
        if (history.current[0] !== value) history.current.unshift(value)
        if (history.current.length > 100) history.current.pop()
        index.current = -1
        setValue("")
      } catch (reason) {
        error(reason)
      } finally {
        setRunning(false)
        onRun(false)
      }
    }
  }

  return (
    <footer className="command relative flex shrink-0 items-center gap-1">
      {message && <div className="alert" role="alert">{message}</div>}
      <ChevronRight size={18} strokeWidth={2} />
      <input ref={input} className="min-w-0 flex-1" type="text" autoComplete="off"
        aria-label="指令" placeholder="输入指令…" value={value} spellCheck={false}
        readOnly={running} onKeyDown={keyDown}
        onChange={e => { index.current = -1; setValue(e.target.value) }} />
      <button title={pinned ? "取消固定" : "固定侧边栏"} aria-pressed={pinned}
        className="icon" onClick={() => void execute("pin").catch(error)}>
        <Pin size={15} fill={pinned ? "currentColor" : "none"} />
      </button>
      <button className="icon" title="设置" onClick={openSettings}><Settings size={16} /></button>
    </footer>
  )
}
