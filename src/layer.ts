import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import { useSyncExternalStore } from "react"

export const labels = { notes: "便签", clipboard: "剪贴板", system: "系统监控" }
export type Module = keyof typeof labels
export const modules = Object.keys(labels) as Module[]
export interface Config {
  theme: "dark" | "light" | "system"
  opacity: number
  width: number
  side: "left" | "right"
  edge: boolean
  openDelay: number
  closeDelay: number
  hotkey: string
  autostart: boolean
  disabled: Module[]
  interval: number
  images: boolean
  sensitive: boolean
}
type Clipboard = { clips: Clip[]; paused: boolean }
export type Clip = { id: number; kind: "image" | "text"; preview: string; dimensions?: [number, number] }
export type Metrics = Record<"cpu" | "gpu" | "ram", number | null>
type Visibility = { visible: boolean; focus: boolean; settings?: boolean; transition?: number }
type State = Clipboard & {
  config: Config
  note: string
  pinned: boolean
  visible: boolean
  settings: boolean
  resizingWidth?: number
  closing?: number
  metrics: Metrics
  focusRequest: number
  error: string
}

// One subscription per native event for the lifetime of this WebView.
let state: State
const observers = new Set<() => void>()
const subscribe = (notify: () => void) => {
  observers.add(notify)
  return () => { observers.delete(notify) }
}
// Editing a note should not re-render image previews, nor should sampling
// the CPU disturb an active text selection or drag.
export function useLayer<K extends keyof State>(key: K): State[K] {
  return useSyncExternalStore(subscribe, () => state[key])
}
function update(data: Partial<State>) {
  state = { ...state, ...data }
  observers.forEach(notify => notify())
}

let timer: number
export function error(reason: unknown) {
  clearTimeout(timer)
  update({ error: String(reason) })
  if (reason) timer = window.setTimeout(() => update({ error: "" }), 3600)
}
export const openSettings = () => update({ settings: true })
export const closeSettings = () => update({ settings: false })
export const setBusy = (busy: boolean) => invoke("set_busy", { busy }).catch(error)
export const copyClip = (id: number) => invoke<void>("copy_clip", { id })
export const manageClipboard = (action: "pause" | "resume" | "clear") =>
  invoke<void>("manage_clipboard", { action }).catch(error)
export const togglePin = () => invoke<void>("toggle_pin").catch(error)
export type DragKind = "top" | "bottom" | "width" | "move"
export async function dragPanel(kind: DragKind, dx: number, dy: number, done: boolean) {
  try {
    const patch = await invoke<Partial<Pick<Config, "width" | "side">> | null>("drag_panel", { kind, dx, dy, done })
    if (kind === "width" && !done) update({ resizingWidth: patch?.width })
    if (done && patch) void configure(patch)
  } catch (reason) { error(reason) }
  finally {
    if (kind === "width" && done) update({ resizingWidth: undefined })
  }
}
export function showPreview(id: number, center: number) {
  const light = getComputedStyle(document.querySelector(".theme")!).colorScheme === "light"
  void invoke("preview_clip", { id, center, light }).catch(error)
}
export const hidePreview = () => void invoke("preview_clip", { id: null, center: 0, light: false }).catch(error)
export function finishHide(transition: number) {
  requestAnimationFrame(() => {
    if (state.closing === transition) void invoke("finish_hide", { transition }).catch(error)
  })
}

let saveTimeout: number
let dirty = false
let saving = Promise.resolve()
export function editNote(note: string) {
  update({ note })
  dirty = true
  clearTimeout(saveTimeout)
  saveTimeout = window.setTimeout(() => void flushNote().catch(error), 220)
}
export function flushNote() {
  clearTimeout(saveTimeout)
  if (!dirty) return saving
  const text = state.note
  dirty = false
  saving = saving.catch(() => {}).then(() => invoke<void>("save_note", { text })).catch(reason => {
    if (state.note === text) dirty = true
    throw reason
  })
  return saving
}
export async function execute(input: string) {
  await flushNote()
  return invoke<string | null>("execute", { input })
}

// Keep the control at its committed value while disk and native changes finish.
// Rebase later edits on the last successful save if a request fails.
let saved: Config
const edits: Partial<Config>[] = []
let pending = Promise.resolve()
export function configure(patch: Partial<Config>, dock = false) {
  edits.push(patch)
  update({ config: { ...state.config, ...patch } })
  pending = pending.then(async () => {
    const config = { ...saved, ...patch }
    try {
      await invoke("save_config", { config, dock })
      saved = config
    } catch (reason) {
      update({ config: Object.assign({}, saved, ...edits.slice(1)) })
      error(reason)
    } finally {
      edits.shift()
    }
  })
  return pending
}
export function toggle<T>(list: T[], value: T) {
  return list.includes(value) ? list.filter(item => item !== value) : [...list, value]
}

export async function connect() {
  const subscriptions = [
    listen("quit-request", async () => {
      try {
        if (document.activeElement instanceof HTMLElement) document.activeElement.blur()
        await pending
        await flushNote()
        await invoke("quit_ready")
      } catch (reason) { error(reason) }
    }),
    listen<boolean>("pinned", ({ payload: pinned }) => update({ pinned })),
    listen<Clipboard>("clipboard", ({ payload }) => update(payload)),
    listen<string>("clipboard-error", ({ payload }) => error(payload)),
    listen<Metrics>("metrics", ({ payload: metrics }) => update({ metrics })),
    listen<Visibility>("visibility", ({ payload: { visible, focus, settings, transition } }) => {
      if (!visible && document.activeElement instanceof HTMLElement) document.activeElement.blur()
      update({ visible, settings: visible && !!settings, closing: transition, resizingWidth: undefined,
        focusRequest: (state?.focusRequest ?? 0) + Number(focus && visible) })
      if (!visible) void flushNote().catch(error)
    }),
  ]
  await Promise.all(subscriptions)
  const snapshot = await invoke<Pick<State, "note" | "clips" | "paused" | "pinned" | "visible" | "config">>("get_state")
  // A native event may have arrived while get_state was in flight.
  const events: Partial<State> = state
  saved = snapshot.config
  state = {
    ...snapshot,
    settings: false,
    focusRequest: 0,
    metrics: { cpu: null, gpu: null, ram: null },
    error: "",
    ...events,
  }
}
