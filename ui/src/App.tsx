import { useEffect, useMemo, useState } from "react"
import { ReactFlowProvider } from "@xyflow/react"
import { CircleAlert, CircleCheck, Moon, Search, Sun } from "lucide-react"

import { DiagnosticsDialog } from "@/components/DiagnosticsDialog"
import { GraphCanvas } from "@/components/GraphCanvas"
import { NodePanel } from "@/components/NodePanel"
import { SearchDialog } from "@/components/SearchDialog"
import { Sidebar } from "@/components/Sidebar"
import { Button } from "@/components/ui/button"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { embeddedWorkspace, fetchWorkspaceText, type Workspace } from "@/data"
import { visibleGraph, type View } from "@/graph"

export default function App() {
  const [workspace, setWorkspace] = useState<Workspace | null>(null)
  const [loadError, setLoadError] = useState<string | null>(null)
  useEffect(() => {
    const embedded = embeddedWorkspace()
    if (embedded) return setWorkspace(embedded)
    // Served data follows the files: ask again every 2 s and redraw only when the export changed.
    let lastText = ""
    const refresh = (first: boolean) =>
      fetchWorkspaceText().then(
        (text) => {
          if (text !== lastText) setWorkspace(JSON.parse((lastText = text)))
        },
        (error: Error) => first && setLoadError(error.message),
      )
    refresh(true)
    const timer = setInterval(() => refresh(false), 2000)
    return () => clearInterval(timer)
  }, [])

  if (loadError) return <p className="p-6 font-mono text-sm text-destructive">Cannot load the workspace: {loadError}</p>
  if (!workspace) return null
  return (
    <ReactFlowProvider>
      <Viewer workspace={workspace} />
    </ReactFlowProvider>
  )
}

function Viewer({ workspace }: { workspace: Workspace }) {
  const [mode, setMode] = useState<View["mode"]>("graph")
  const [diagram, setDiagram] = useState<string | null>(null)
  const [focusRoot, setFocusRoot] = useState<string | null>(null)
  const [depth, setDepth] = useState(1)
  const [opened, setOpened] = useState<string[]>([])
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [centerOn, setCenterOn] = useState<{ id: string } | null>(null)
  const [searchOpen, setSearchOpen] = useState(false)
  const [diagnosticsOpen, setDiagnosticsOpen] = useState(false)
  const [dark, setDark] = useState(() => matchMedia("(prefers-color-scheme: dark)").matches)

  // React Flow reads the light class too, so a light page stays light on a dark OS.
  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark)
    document.documentElement.classList.toggle("light", !dark)
  }, [dark])
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "k" && (event.metaKey || event.ctrlKey)) {
        event.preventDefault()
        setSearchOpen((open) => !open)
      }
    }
    addEventListener("keydown", onKey)
    return () => removeEventListener("keydown", onKey)
  }, [])

  const graph = useMemo(() => {
    const view: View =
      mode === "focus" && focusRoot ? { mode, root: focusRoot, depth, opened } : { mode: "graph", diagram }
    return visibleGraph(workspace, view)
  }, [workspace, mode, diagram, focusRoot, depth, opened])

  const focusOn = (id: string) => {
    setMode("focus")
    setFocusRoot(id)
    setOpened([])
  }
  const goTo = (id: string) => {
    setSelectedId(id)
    if (mode === "focus") focusOn(id)
    else if (!graph.nodeIds.has(id)) setDiagram(null)
    setCenterOn({ id })
  }
  const open = (id: string) => {
    setSelectedId(id)
    if (mode === "focus") setOpened((ids) => (ids.includes(id) ? ids.filter((other) => other !== id) : [...ids, id]))
    else focusOn(id)
  }
  const showDiagram = (file: string | null) => {
    setMode("graph")
    setDiagram(file)
  }

  const errors = workspace.diagnostics.filter((diagnostic) => diagnostic.severity === "error").length
  const warnings = workspace.diagnostics.length - errors
  const selected = workspace.nodes.find((node) => node.id === selectedId)

  return (
    <div className="flex h-screen flex-col bg-background text-foreground">
      <header className="flex h-14 shrink-0 items-center gap-3 border-b px-4">
        <span className="font-heading text-base font-semibold tracking-tight">◆ khipu</span>
        <span className="text-sm text-muted-foreground">
          {workspace.nodes.length} nodes · {workspace.edges.length} edges
        </span>
        <Button variant="outline" className="mx-auto w-72 justify-start text-muted-foreground" onClick={() => setSearchOpen(true)}>
          <Search />
          Search nodes…
          <kbd className="ml-auto font-mono text-xs">⌘K</kbd>
        </Button>
        <ToggleGroup
          type="single"
          variant="outline"
          size="sm"
          value={mode}
          onValueChange={(value) => {
            if (value === "graph") setMode("graph")
            if (value === "focus" && selectedId) focusOn(selectedId)
          }}
        >
          <ToggleGroupItem value="graph">Graph</ToggleGroupItem>
          <ToggleGroupItem value="focus" disabled={!selectedId} title="Select a node first">
            Focus
          </ToggleGroupItem>
        </ToggleGroup>
        {mode === "focus" && (
          <ToggleGroup
            type="single"
            variant="outline"
            size="sm"
            value={String(depth)}
            onValueChange={(value) => value && setDepth(Number(value))}
            aria-label="Focus depth"
          >
            {[1, 2, 3].map((level) => (
              <ToggleGroupItem key={level} value={String(level)} title={`Depth ${level}`}>
                {level}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        )}
        <Button variant="ghost" size="sm" onClick={() => setDiagnosticsOpen(true)}>
          {errors > 0 ? (
            <CircleAlert className="text-destructive" />
          ) : (
            <CircleCheck className="text-emerald-600 dark:text-emerald-400" />
          )}
          {errors > 0 ? `${errors} errors` : "valid"}
          {warnings > 0 && <span className="text-muted-foreground">· {warnings} warnings</span>}
        </Button>
        <Button variant="ghost" size="icon" onClick={() => setDark(!dark)} aria-label="Toggle theme">
          {dark ? <Sun /> : <Moon />}
        </Button>
      </header>
      <div className="flex min-h-0 flex-1">
        <Sidebar workspace={workspace} diagram={mode === "graph" ? diagram : null} onDiagram={showDiagram} />
        <main className="relative min-w-0 flex-1">
          <GraphCanvas
            workspace={workspace}
            graph={graph}
            selectedId={selectedId}
            centerOn={centerOn}
            onSelect={setSelectedId}
            onOpen={open}
          />
          <p className="pointer-events-none absolute bottom-3 left-1/2 -translate-x-1/2 text-xs text-muted-foreground">
            {mode === "focus" ? "Double-click a node to show or hide its children" : "Double-click a node to focus on it"}
          </p>
        </main>
        {selected && <NodePanel workspace={workspace} node={selected} onGoTo={goTo} onClose={() => setSelectedId(null)} />}
      </div>
      <SearchDialog workspace={workspace} open={searchOpen} onOpenChange={setSearchOpen} onGoTo={goTo} />
      <DiagnosticsDialog workspace={workspace} open={diagnosticsOpen} onOpenChange={setDiagnosticsOpen} onDiagram={showDiagram} />
    </div>
  )
}
