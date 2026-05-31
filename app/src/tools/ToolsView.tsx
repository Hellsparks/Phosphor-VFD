export default function ToolsView() {
  return (
    <div className="flex flex-col w-screen h-screen bg-[#0d0e14]">
      <div className="flex items-center justify-between px-4 py-2 bg-[#13141c] border-b border-slate-700">
        <span className="text-slate-200 text-sm font-semibold">Item Finder — Cornerstone</span>
        <div className="flex gap-3">
          <a
            href="https://finder.cstone.space"
            target="_blank"
            rel="noopener noreferrer"
            className="text-slate-400 hover:text-white text-xs"
          >
            Open in browser ↗
          </a>
          <a href="/" className="text-slate-400 hover:text-white text-xs">← Controller</a>
        </div>
      </div>
      <iframe
        src="https://finder.cstone.space"
        title="Cornerstone Universal Item Finder"
        className="flex-1 w-full border-0"
        sandbox="allow-scripts allow-same-origin allow-forms allow-popups"
        loading="lazy"
      />
    </div>
  )
}
