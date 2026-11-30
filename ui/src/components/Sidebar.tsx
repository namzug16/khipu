import { Layers } from "lucide-react"

import { ScrollArea } from "@/components/ui/scroll-area"
import { diagramColor, type Workspace } from "@/data"
import { cn } from "@/lib/utils"

export function Sidebar({
  workspace,
  diagram,
  onDiagram,
}: {
  workspace: Workspace
  diagram: string | null
  onDiagram: (file: string | null) => void
}) {
  const item = (active: boolean) =>
    cn(
      "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm hover:bg-accent",
      active && "bg-accent font-medium",
    )
  return (
    <aside className="flex w-60 shrink-0 flex-col border-r">
      <div className="px-4 pt-4 pb-2 text-xs font-medium tracking-wide text-muted-foreground uppercase">Diagrams</div>
      <ScrollArea className="min-h-0 flex-1 px-2 pb-2">
        <button className={item(diagram === null)} onClick={() => onDiagram(null)}>
          <Layers className="size-3.5 text-muted-foreground" />
          <span className="flex-1">All diagrams</span>
          <span className="text-xs text-muted-foreground">{workspace.nodes.length}</span>
        </button>
        {workspace.diagrams.map(({ file, definitions }) => {
          const slash = file.lastIndexOf("/")
          return (
            <button key={file} className={item(diagram === file)} onClick={() => onDiagram(file)} title={file}>
              <span className="size-2 shrink-0 rounded-full" style={{ background: diagramColor(workspace.diagrams, file) }} />
              <span className="min-w-0 flex-1 truncate">
                <span className="text-muted-foreground">{file.slice(0, slash + 1)}</span>
                {file.slice(slash + 1)}
              </span>
              <span className="text-xs text-muted-foreground">{definitions}</span>
            </button>
          )
        })}
      </ScrollArea>
    </aside>
  )
}
