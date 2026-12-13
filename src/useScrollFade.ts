import { useLayoutEffect, useRef } from "react"

function updateFade(el: HTMLElement) {
  // scrollTop can be fractional at non-integer display scale factors.
  el.classList.toggle("has-more", el.scrollHeight - el.clientHeight - el.scrollTop > 1)
}

export function useScrollFade<T extends HTMLElement>() {
  const ref = useRef<T>(null)

  // Text edits and list updates can change scrollHeight without resizing the box.
  useLayoutEffect(() => { updateFade(ref.current!) })
  useLayoutEffect(() => {
    const el = ref.current!
    const update = () => updateFade(el)
    const observer = new ResizeObserver(update)
    observer.observe(el)
    el.addEventListener("scroll", update, { passive: true })
    return () => {
      observer.disconnect()
      el.removeEventListener("scroll", update)
    }
  }, [])

  return ref
}
