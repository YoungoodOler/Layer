import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import { useSyncExternalStore } from "react"

export const labels = { notes: "便签", clipboard: "剪贴板", system: "系统监控" }
export type Module = keyof typeof labels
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
  order: Module[]
  disabled: Module[]
  collapsed: Module[]
  interval: number
  images: boolean
  sensitive: boolean
}
type Clipboard = { clips: Clip[]; paused: boolean }
export type Clip = { id: number; kind: "image" | "text"; preview: string }
export type Metrics = Record<"cpu" | "gpu" | "ram", number | null>
type Visibility = { visible: boolean; focus: boolean; transition?: number }
type State = Clipboard & {
  config: Config
  note: string
  pinned: boolean
  visible: boolean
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
export const openSettings = () => invoke("open_settings").catch(error)
export const setBusy = (busy: boolean) => invoke("set_busy", { busy }).catch(error)
export const copyClip = (id: number) => invoke<void>("copy_clip", { id })
export const resizePanel = (top: boolean, delta: number, done: boolean) =>
  invoke<void>("resize_panel", { top, delta, done }).catch(error)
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
  await invoke("execute", { input })
}

// Serialize changes and merge each one with the most recent native configuration.
let pending = Promise.resolve()
export function configure(patch: Partial<Config>) {
  pending = pending.then(async () => {
    const config = { ...state.config, ...patch }
    await invoke("save_config", { config })
  }).catch(error)
  return pending
}
export function toggle<T>(list: T[], value: T) {
  return list.includes(value) ? list.filter(item => item !== value) : [...list, value]
}

export async function connect(main: boolean) {
  const subscriptions = [
    listen<Config>("config", ({ payload: config }) => update({ config })),
  ]
  if (main) subscriptions.push(
    listen("quit-request", async () => {
      try {
        await flushNote()
        await invoke("quit_ready")
      } catch (reason) { error(reason) }
    }),
    listen<string>("note", ({ payload: note }) => update({ note })),
    listen<boolean>("pinned", ({ payload: pinned }) => update({ pinned })),
    listen<Clipboard>("clipboard", ({ payload }) => update(payload)),
    listen<Metrics>("metrics", ({ payload: metrics }) => update({ metrics })),
    listen<Visibility>("visibility", ({ payload: { visible, focus, transition } }) => {
      update({ visible, closing: transition, focusRequest: (state?.focusRequest ?? 0) + Number(focus && visible) })
      if (!visible) void flushNote().catch(error)
    }),
  )
  await Promise.all(subscriptions)
  const snapshot = await invoke<Pick<State, "note" | "clips" | "paused" | "pinned" | "visible" | "config">>("get_state")
  // A native event may have arrived while get_state was in flight.
  const events: Partial<State> = state
  state = {
    ...snapshot,
    focusRequest: 0,
    metrics: { cpu: null, gpu: null, ram: null },
    error: "",
    ...events,
  }
}
