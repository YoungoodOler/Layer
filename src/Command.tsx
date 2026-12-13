import { useEffect, useRef, useState, type KeyboardEvent } from "react"
import { Check, Copy, Pin, Settings } from "lucide-react"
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
  const [result, setResult] = useState<{ command: string; text: string } | null>(null)
  const [copied, setCopied] = useState(false)

  useEffect(() => {
    if (focusRequest > 0) input.current?.focus({ preventScroll: true })
  }, [focusRequest])
  useEffect(() => {
    if (!visible && document.activeElement instanceof HTMLElement) document.activeElement.blur()
  }, [visible])

  async function copyResult() {
    if (result == null) return
    input.current?.focus({ preventScroll: true })
    try {
      await navigator.clipboard.writeText(result.text)
      setCopied(true)
    } catch { error("复制结果失败") }
  }

  async function keyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.nativeEvent.isComposing || event.keyCode === 229 || running) return
    const { key } = event
    if (key === "Escape") {
      index.current = -1
      setValue("")
      setResult(null)
      error("")
    } else if (key === "ArrowUp" || key === "ArrowDown") {
      event.preventDefault()
      setResult(null)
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
        const output = await execute(value)
        if (history.current[0] !== value) history.current.unshift(value)
        if (history.current.length > 100) history.current.pop()
        index.current = -1
        setValue("")
        setCopied(false)
        setResult(output == null ? null : { command: value, text: output })
      } catch (reason) {
        error(reason)
      } finally {
        setRunning(false)
        onRun(false)
      }
    }
  }

  return <>
    {result != null && <button className="command-result flex shrink-0 items-center gap-2"
      title="复制结果 (Ctrl+C)" onClick={copyResult}>
      <span className="muted truncate">{result.command}</span>
      <span className="muted">=</span>
      <output className="shrink-0">{result.text}</output>
      {copied ? <Check size={15} className="shrink-0" aria-label="已复制" />
        : <Copy size={15} className="muted shrink-0" aria-label="复制结果" />}
    </button>}
    <footer className="command relative flex shrink-0 items-center gap-1">
      {message && <div className="alert" role="alert">{message}</div>}
      <span className="layer-mark" aria-hidden="true" />
      <input ref={input} className="min-w-0 flex-1" type="text" autoComplete="off"
        aria-label="指令" placeholder="输入指令…" value={value} spellCheck={false}
        readOnly={running} onKeyDown={keyDown}
        onCopy={e => {
          if (result == null) return
          e.preventDefault()
          e.clipboardData.setData("text/plain", result.text)
          setCopied(true)
        }}
        onChange={e => { index.current = -1; setResult(null); setValue(e.target.value) }} />
      <button title={pinned ? "取消固定" : "固定侧边栏"} aria-pressed={pinned}
        className="icon" onClick={() => void execute("pin").catch(error)}>
        <Pin size={15} fill={pinned ? "currentColor" : "none"} />
      </button>
      <button className="icon" title="设置" onClick={openSettings}><Settings size={16} /></button>
    </footer>
  </>
}
