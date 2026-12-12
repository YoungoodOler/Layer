import { invoke } from "@tauri-apps/api/core"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { MotionConfig } from "framer-motion"
import { createRoot } from "react-dom/client"
import { useEffect } from "react"
import { connect, error, useLayer } from "./layer"
import { Sidebar } from "./Sidebar"
import { Settings } from "./Settings"
import "./style.css"

const root = createRoot(document.getElementById("root")!)
const currentWindow = getCurrentWindow()
const main = currentWindow.label === "main"

function App() {
  const config = useLayer("config")
  useEffect(() => {
    void currentWindow.setTheme(config.theme === "system" ? null : config.theme).catch(error)
  }, [config.theme])
  useEffect(() => {
    if (main) void invoke("ready").catch(error)
  }, [])
  return (
    <MotionConfig reducedMotion="user">
      <div className="theme h-full" data-theme={config.theme}>
        {main ? <Sidebar /> : <Settings />}
      </div>
    </MotionConfig>
  )
}

connect(main).then(() => root.render(<App />)).catch(reason => {
  root.render(<p className="bg-neutral-900 p-5 text-white">无法连接 Layer，{String(reason)}</p>)
})
