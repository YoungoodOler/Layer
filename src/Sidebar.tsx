import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from "react"
import { AnimatePresence, motion } from "framer-motion"
import { Check, FileText, Link2, Pause, Play, Trash2 } from "lucide-react"
import { copyClip, editNote, error, execute, finishHide, flushNote, hidePreview, modules, setBusy,
  showPreview, useLayer, type Clip, type Module } from "./layer"
import { Command } from "./Command"
import { Settings } from "./Settings"
import { usePanelDrag } from "./usePanelDrag"
import { useScrollFade } from "./useScrollFade"

function Notes() {
  const note = useLayer("note")
  const editor = useScrollFade<HTMLTextAreaElement>()
  return <textarea ref={editor} className="notes" aria-label="临时便签" value={note}
    placeholder="随手记点什么…" spellCheck={false}
    onChange={event => editNote(event.target.value)}
    onBlur={() => void flushNote().catch(error)} />
}

function ClipboardActions() {
  const clips = useLayer("clips")
  const paused = useLayer("paused")
  const visible = useLayer("visible")
  const settings = useLayer("settings")
  const newest = clips[0]
  const lastSeen = useRef(0)
  const [received, setReceived] = useState(false)
  useEffect(() => {
    if (!visible || settings || !newest || newest.id <= lastSeen.current) {
      setReceived(false)
      return
    }
    lastSeen.current = newest.id
    setReceived(newest.kind === "image")
    const timer = window.setTimeout(() => setReceived(false), 2000)
    return () => clearTimeout(timer)
  }, [visible, settings, newest?.id])
  return <>
    {received && <span className="muted image-status" role="status">已收录图片</span>}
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
  const image = clip.kind === "image"
  return <button className="clip-row flex w-full items-center gap-3" title={image ? undefined : "重新复制"}
    data-image={image ? clip.id : undefined} onClick={copy}>
    {image
      ? <>
        <img src={clip.preview} draggable={false} alt="剪贴板图片" />
        <span className="muted image-size">{clip.dimensions?.join(" × ")}</span>
      </>
      : <><Icon className="muted shrink-0" size={15} /><span className="truncate">{clip.preview}</span></>}
    {copied && <Check size={15} className="ml-auto shrink-0" aria-label="已复制" />}
  </button>
}

function Clipboard() {
  const paused = useLayer("paused")
  const clips = useLayer("clips")
  const visible = useLayer("visible")
  const settings = useLayer("settings")
  const list = useScrollFade<HTMLDivElement>()
  const active = useRef<HTMLElement | null>(null)

  function preview(row: HTMLElement | null) {
    if (active.current === row) return
    active.current = row
    if (!row) return hidePreview()
    const rect = row.getBoundingClientRect()
    const bounds = list.current!.getBoundingClientRect()
    const center = (Math.max(rect.top, bounds.top, 0) + Math.min(rect.bottom, bounds.bottom, innerHeight)) / 2
    showPreview(Number(row.dataset.image), center)
  }
  useLayoutEffect(() => { list.current!.scrollTop = 0 }, [clips[0]?.id])
  useLayoutEffect(() => {
    const dismiss = () => preview(null)
    window.addEventListener("resize", dismiss)
    window.addEventListener("scroll", dismiss, true)
    window.addEventListener("blur", dismiss)
    return () => {
      dismiss()
      window.removeEventListener("resize", dismiss)
      window.removeEventListener("scroll", dismiss, true)
      window.removeEventListener("blur", dismiss)
    }
  }, [clips, paused, visible, settings])

  return <div className="clips" ref={list}
    onMouseMove={e => preview((e.target as Element).closest<HTMLElement>("[data-image]"))}
    onMouseLeave={() => preview(null)}
    onFocus={e => { if (e.target.matches("[data-image]:focus-visible")) preview(e.target) }}
    onBlur={() => preview(null)} onClickCapture={() => preview(null)}>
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

function Section({ id }: { id: Module }) {
  const Body = sections[id]
  return <section className="section" data-module={id}>
    <div className="module-head flex items-center" data-drag="move">
      <h2 className="module-name flex-1">{id}</h2>
      {id === "clipboard" && <ClipboardActions />}
    </div>
    <div className="module-body"><Body /></div>
  </section>
}

export function Sidebar() {
  const config = useLayer("config")
  const visible = useLayer("visible")
  const closing = useLayer("closing")
  const settings = useLayer("settings")
  const [editing, setEditing] = useState(false)
  const [running, setRunning] = useState(false)
  const drag = usePanelDrag()
  const scrollArea = useScrollFade<HTMLDivElement>()
  const busy = visible && (editing || running || settings)
  const dir = config.side === "right" ? 1 : -1
  const slide = { duration: 0.22, ease: "easeInOut" } as const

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

  return <motion.main className="sidebar relative flex h-full flex-col" data-side={config.side} initial={false} {...drag}
    style={{ "--opacity": config.opacity / 100 } as CSSProperties}
    animate={{ x: visible ? 0 : dir * 18, opacity: visible ? 1 : 0 }}
    onAnimationComplete={() => { if (closing != null) finishHide(closing) }}
    transition={{ duration: visible ? 0.14 : 0.1, ease: "easeOut" }}>
    <motion.div className="home flex min-h-0 flex-1 flex-col" inert={settings} initial={false}
      animate={{ x: settings ? -dir * 44 : 0, opacity: settings ? 0 : 1 }} transition={slide}>
      <div ref={scrollArea} className="modules flex min-h-0 flex-1 flex-col overflow-y-auto">
        {modules.filter(id => !config.disabled.includes(id)).map(id => <Section id={id} key={id} />)}
      </div>
      <Command onRun={setRunning} />
    </motion.div>
    <AnimatePresence>
      {settings && <motion.div key="settings" className="absolute inset-0"
        initial={{ x: dir * 64, opacity: 0 }} animate={{ x: 0, opacity: 1 }}
        exit={{ x: dir * 64, opacity: 0 }} transition={slide}>
        <Settings />
      </motion.div>}
    </AnimatePresence>
    <div data-drag="move" className="move-panel" title="拖动移动侧边栏" />
    <div data-drag="top" className="resize-edge top-0" />
    <div data-drag="bottom" className="resize-edge bottom-0" />
    <div data-drag="width" className={`resize-width ${dir === 1 ? "left-0" : "right-0"}`} />
  </motion.main>
}
