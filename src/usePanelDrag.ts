import { useEffect, useRef, type PointerEvent } from "react"
import { dragPanel, hidePreview, useLayer, type DragKind } from "./layer"

type Drag = {
  kind: DragKind
  id: number
  x: number
  y: number
  dx: number
  dy: number
  frame?: number
}

// A single pointer owns the gesture, even when the cursor leaves the WebView.
// Always use screen deltas because moving a window changes client coordinates.
export function usePanelDrag() {
  const visible = useLayer("visible")
  const drag = useRef<Drag | null>(null)
  useEffect(() => {
    if (!visible && drag.current) {
      if (drag.current.frame != null) cancelAnimationFrame(drag.current.frame)
      drag.current = null
    }
  }, [visible])

  function end(e: PointerEvent) {
    const d = drag.current
    if (!d || d.id !== e.pointerId) return
    if (d.frame != null) cancelAnimationFrame(d.frame)
    drag.current = null
    if (e.type === "pointerup") {
      d.dx = e.screenX - d.x
      d.dy = e.screenY - d.y
    }
    void dragPanel(d.kind, d.dx, d.dy, true)
  }

  return {
    onPointerDown(e: PointerEvent<HTMLElement>) {
      if (!visible || drag.current || !e.isPrimary || e.button !== 0) return
      const target = e.target as Element
      if (target.closest("button,input,textarea")) return
      const handle = target.closest<HTMLElement>("[data-drag]")
      if (!handle) return
      e.preventDefault()
      if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur()
      hidePreview()
      handle.setPointerCapture(e.pointerId)
      drag.current = { kind: handle.dataset.drag as DragKind, id: e.pointerId,
        x: e.screenX, y: e.screenY, dx: 0, dy: 0 }
    },
    onPointerMove(e: PointerEvent) {
      const d = drag.current
      if (!d || d.id !== e.pointerId) return
      d.dx = e.screenX - d.x
      d.dy = e.screenY - d.y
      if (d.frame != null) return
      d.frame = requestAnimationFrame(() => {
        d.frame = undefined
        void dragPanel(d.kind, d.dx, d.dy, false)
      })
    },
    onPointerUp: end,
    onPointerCancel: end,
    onLostPointerCapture: end,
  }
}
