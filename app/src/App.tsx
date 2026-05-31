import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom'
import ControllerView from './controller/ControllerView'
import EditorView from './editor/EditorView'
import ToolsView from './tools/ToolsView'

// PWA install prompt web component
import '@khmyznikov/pwa-install'


export default function App() {
  return (
    <BrowserRouter>
      <pwa-install
        manifest-url="/manifest.webmanifest"
        install-description="Install Phosphor VFD for fullscreen use on this device"
      />
      <Routes>
        <Route path="/"       element={<ControllerView />} />
        <Route path="/editor" element={<EditorView />} />
        <Route path="/tools"  element={<ToolsView />} />
        <Route path="*"       element={<Navigate to="/" replace />} />
      </Routes>
    </BrowserRouter>
  )
}
