import { useEffect, useRef, useState, type CSSProperties } from "react"
import { motion, Reorder, useDragControls } from "framer-motion"
import { Check, ChevronDown, FileText, GripVertical, Link2, Pause, Play, Trash2 } from "lucide-react"
import { configure, copyClip, editNote, error, execute, finishHide, flushNote, resizePanel, setBusy, toggle, useLayer,
  type Clip, type Module } from "./layer"
import { Command } from "./Command"

function Notes() {
  const note = useLayer("note")
  return <textarea className="notes" aria-label="临时便签" value={note}
    placeholder="随手记点什么…" spellCheck={false}
    onChange={event => editNote(event.target.value)}
    onBlur={() => void flushNote().catch(error)} />
}

function ClipboardActions() {
  const clips = useLayer("clips")
  const paused = useLayer("paused")
  return <>
    <button className="icon" title={paused ? "恢复监听" : "暂停监听"} aria-pressed={paused}
      onClick={() => void execute(paused ? "clip resume" : "clip pause").catch(error)}>
      {paused ? <Play size={14} /> : <Pause size={14} />}
    </button>
    <button className="icon" title="清空剪贴板历史" disabled={!clips.length}
      onClick={() => void execute("clip clear").catch(error)}><Trash2 size={14} /></button>
  </>
}

function ClipRow({ clip }: { clip: Clip }) {
  const [copied, setCopied] = useState(false)
  const timeout = useRef<number>(undefined)
  useEffect(() => () => clearTimeout(timeout.current), [])
  async function copy() {
    try {
      await copyClip(clip.id)
      setCopied(true)
      clearTimeout(timeout.current)
      timeout.current = window.setTimeout(() => setCopied(false), 1050)
    } catch (reason) { error(reason) }
  }
  const Icon = /^https?:\/\//i.test(clip.preview) ? Link2 : FileText
  return <button className="clip-row flex w-full items-center gap-3" title="重新复制" onClick={copy}>
    {clip.kind === "image"
      ? <img src={clip.preview} draggable={false} alt="剪贴板图片" />
      : <><Icon className="muted shrink-0" size={15} /><span className="truncate">{clip.preview}</span></>}
    {copied && <Check size={15} className="ml-auto shrink-0" aria-label="已复制" />}
  </button>
}

function Clipboard() {
  const paused = useLayer("paused")
  const clips = useLayer("clips")
  return <div className="clips">
    {paused && <p className="muted status">已暂停监听</p>}
    {clips.length === 0 && !paused && <p className="muted status">暂无复制记录</p>}
    {clips.map(clip => <ClipRow key={clip.id} clip={clip} />)}
  </div>
}

function System() {
  const metrics = useLayer("metrics")
  return <dl className="metrics grid grid-cols-3">
    {(["cpu", "gpu", "ram"] as const).map(name =>
      <div key={name}>
        <dt className="muted uppercase">{name}</dt>
        <dd>{metrics[name] == null ? "N/A" : <>{Math.round(metrics[name])}<small>%</small></>}</dd>
      </div>)}
  </dl>
}

const sections = { notes: Notes, clipboard: Clipboard, system: System }
type SectionProps = {
  id: Module
  onDrag: (active: boolean) => void
  move: (delta: number) => void
}
function Section({ id, onDrag, move }: SectionProps) {
  const config = useLayer("config")
  const expanded = !config.collapsed.includes(id)
  const controls = useDragControls()
  const Body = sections[id]
  return <Reorder.Item value={id} dragListener={false} dragControls={controls}
    onDragStart={() => onDrag(true)} onDragEnd={() => onDrag(false)}
    className={id === "notes" && expanded ? "section flex-1" : "section"}>
    <div className="module-head flex items-center">
      <button className="module-name flex min-w-0 flex-1 items-center" aria-expanded={expanded}
        onClick={() => void configure({ collapsed: toggle(config.collapsed, id) })}>
        {id}<ChevronDown className="chevron" size={14} />
      </button>
      {id === "clipboard" && <ClipboardActions />}
      {config.disabled.length < 2 &&
        <button className="grip icon touch-none" title="拖动排序，或按 ↑ ↓ 调整位置"
          onPointerDown={event => controls.start(event)} onKeyDown={event => {
            if (event.key === "ArrowUp" || event.key === "ArrowDown") {
              event.preventDefault()
              move(event.key === "ArrowUp" ? -1 : 1)
            }
          }}><GripVertical size={15} /></button>}
    </div>
    <motion.div className="module-body" initial={false} inert={!expanded}
      animate={{ gridTemplateRows: expanded ? "1fr" : "0fr", opacity: expanded ? 1 : 0 }}
      transition={{ duration: 0.14, ease: "easeOut" }}>
      <div className="min-h-0 overflow-hidden"><Body /></div>
    </motion.div>
  </Reorder.Item>
}

function ResizeEdge({ top }: { top: boolean }) {
  const drag = useRef<{ id: number; start: number; delta: number; frame?: number } | null>(null)
  const visible = useLayer("visible")
  useEffect(() => {
    if (!visible && drag.current) {
      if (drag.current.frame != null) cancelAnimationFrame(drag.current.frame)
      drag.current = null
    }
  }, [visible])

  function end(id: number, y?: number) {
    const active = drag.current
    if (!active || active.id !== id) return
    if (active.frame != null) cancelAnimationFrame(active.frame)
    drag.current = null
    void resizePanel(top, y == null ? active.delta : y - active.start, true)
  }

  return <div className={`resize-edge ${top ? "top-0" : "bottom-0"}`}
    onPointerDown={e => {
      if (!e.isPrimary || e.button !== 0 || !visible) return
      e.preventDefault()
      e.currentTarget.setPointerCapture(e.pointerId)
      drag.current = { id: e.pointerId, start: e.screenY, delta: 0 }
    }}
    onPointerMove={e => {
      const active = drag.current
      if (!active || active.id !== e.pointerId) return
      // The top edge moves the entire WebView. Client coordinates would jump.
      active.delta = e.screenY - active.start
      if (active.frame != null) return
      active.frame = requestAnimationFrame(() => {
        active.frame = undefined
        void resizePanel(top, active.delta, false)
      })
    }}
    onPointerUp={e => end(e.pointerId, e.screenY)}
    onPointerCancel={e => end(e.pointerId)}
    onLostPointerCapture={e => end(e.pointerId)} />
}

export function Sidebar() {
  const config = useLayer("config")
  const visible = useLayer("visible")
  const closing = useLayer("closing")
  const [drag, setDrag] = useState<Module[] | null>(null)
  const [dragging, setDragging] = useState(false)
  const [editing, setEditing] = useState(false)
  const [running, setRunning] = useState(false)
  const modules = drag ?? config.order.filter(id => !config.disabled.includes(id))
  const busy = visible && (dragging || editing || running)

  useEffect(() => { void setBusy(busy) }, [busy])
  useEffect(() => {
    const check = () => setEditing(document.hasFocus() && !!document.activeElement?.matches("input,textarea"))
    window.addEventListener("blur", check)
    window.addEventListener("focus", check)
    document.addEventListener("focusin", check)
    document.addEventListener("focusout", check)
    return () => {
      window.removeEventListener("blur", check)
      window.removeEventListener("focus", check)
      document.removeEventListener("focusin", check)
      document.removeEventListener("focusout", check)
    }
  }, [])

  function saveOrder(sorted: Module[]) {
    let index = 0
    const order = config.order.map(id => config.disabled.includes(id) ? id : sorted[index++])
    void configure({ order }).then(() => setDrag(null))
  }
  function move(id: Module, delta: number) {
    const next = [...modules]
    const index = next.indexOf(id)
    if (!next[index + delta]) return
    next.splice(index, 1)
    next.splice(index + delta, 0, id)
    saveOrder(next)
  }

  return <motion.main className="sidebar relative flex h-full flex-col" initial={false}
    style={{ "--opacity": config.opacity / 100 } as CSSProperties}
    animate={{ x: visible ? 0 : (config.side === "right" ? 18 : -18), opacity: visible ? 1 : 0 }}
    onAnimationComplete={() => { if (closing != null) finishHide(closing) }}
    transition={{ duration: visible ? 0.14 : 0.1, ease: "easeOut" }}>
    <ResizeEdge top />
    <Reorder.Group className="modules flex min-h-0 flex-1 flex-col overflow-y-auto" axis="y"
      layoutScroll values={modules} onReorder={setDrag}>
      {modules.map(id => <Section id={id} key={id} move={delta => move(id, delta)}
        onDrag={active => {
          setDragging(active)
          if (!active && drag) saveOrder(drag)
        }} />)}
    </Reorder.Group>
    <Command onRun={setRunning} />
    <ResizeEdge top={false} />
  </motion.main>
}
