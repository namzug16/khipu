import { createContext, useContext } from "react"
import { Handle, Position, type Node, type NodeProps } from "@xyflow/react"
import { FileText } from "lucide-react"

import type { KhipuNode } from "@/data"
import { NODE_HEIGHT, NODE_WIDTH } from "@/graph"
import { cn } from "@/lib/utils"

export type NodeCardData = { node: KhipuNode; color: string }
export type NodeCardType = Node<NodeCardData, "card">

/** Hover and selection state, kept out of the node list so dragged positions survive a hover. */
export const HighlightContext = createContext<{ selectedId: string | null; litIds: Set<string> | null }>({
  selectedId: null,
  litIds: null,
})

export function NodeCard({ data: { node, color } }: NodeProps<NodeCardType>) {
  const { selectedId, litIds } = useContext(HighlightContext)
  return (
    <div
      style={{ width: NODE_WIDTH, height: NODE_HEIGHT }}
      className={cn(
        "flex items-center gap-2.5 rounded-xl border bg-card px-3 shadow-xs transition-opacity",
        selectedId === node.id && "ring-2 ring-primary",
        litIds && !litIds.has(node.id) && "opacity-25",
      )}
    >
      <Handle type="target" position={Position.Top} className="opacity-0" />
      <span className="size-2 shrink-0 rounded-full" style={{ background: color }} />
      <div className="min-w-0 flex-1">
        <div className="truncate text-sm font-medium" title={node.label}>
          {node.label}
        </div>
        <div className="truncate font-mono text-[11px] text-muted-foreground">{node.id}</div>
      </div>
      {node.expansions.length > 0 && <FileText className="size-3.5 shrink-0 text-muted-foreground" />}
      <Handle type="source" position={Position.Bottom} className="opacity-0" />
    </div>
  )
}
