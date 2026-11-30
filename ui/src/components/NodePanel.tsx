import { ArrowDownRight, ArrowUpLeft, X } from "lucide-react"
import Markdown from "react-markdown"
import remarkGfm from "remark-gfm"

import { Button } from "@/components/ui/button"
import { ScrollArea } from "@/components/ui/scroll-area"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import type { KhipuEdge, KhipuNode, SourceLocation, Workspace } from "@/data"

const where = (location: SourceLocation) => `${location.file}:${location.line}:${location.column}`

export function NodePanel({
  workspace,
  node,
  onGoTo,
  onClose,
}: {
  workspace: Workspace
  node: KhipuNode
  onGoTo: (id: string) => void
  onClose: () => void
}) {
  const incoming = workspace.edges.filter((edge) => edge.to === node.id)
  const outgoing = workspace.edges.filter((edge) => edge.from === node.id)
  const labels = new Map(workspace.nodes.map((candidate) => [candidate.id, candidate.label]))

  const edgeList = (title: string, edges: KhipuEdge[], other: (edge: KhipuEdge) => string, Icon: typeof ArrowUpLeft) => (
    <section className="space-y-1">
      <h3 className="text-xs font-medium tracking-wide text-muted-foreground uppercase">
        {title} · {edges.length}
      </h3>
      {edges.length === 0 && <p className="text-sm text-muted-foreground">None</p>}
      {edges.map((edge) => (
        <button
          key={where(edge.source) + other(edge)}
          className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm hover:bg-accent"
          onClick={() => onGoTo(other(edge))}
          title={where(edge.source)}
        >
          <Icon className="size-3.5 shrink-0 text-muted-foreground" />
          <span className="min-w-0 flex-1 truncate">{labels.get(other(edge))}</span>
          {edge.label && <span className="truncate rounded bg-muted px-1.5 font-mono text-[11px]">{edge.label}</span>}
        </button>
      ))}
    </section>
  )

  return (
    <aside className="flex w-[420px] shrink-0 flex-col border-l">
      <header className="flex items-start gap-2 border-b p-4">
        <div className="min-w-0 flex-1">
          <h2 className="font-heading text-lg leading-tight font-semibold">{node.label}</h2>
          <p className="mt-1 font-mono text-xs text-muted-foreground">{node.id}</p>
          <p className="font-mono text-xs text-muted-foreground">{where(node.definition)}</p>
        </div>
        <Button variant="ghost" size="icon" onClick={onClose} aria-label="Close panel">
          <X />
        </Button>
      </header>
      <Tabs defaultValue={node.expansions.length > 0 ? "docs" : "details"} key={node.id} className="min-h-0 flex-1 gap-0">
        <TabsList className="mx-4 mt-3">
          <TabsTrigger value="details">Details</TabsTrigger>
          <TabsTrigger value="docs">Docs · {node.expansions.length}</TabsTrigger>
        </TabsList>
        <ScrollArea className="min-h-0 flex-1">
          <TabsContent value="details" className="space-y-5 p-4">
            {edgeList("Parents", incoming, (edge) => edge.from, ArrowUpLeft)}
            {edgeList("Children", outgoing, (edge) => edge.to, ArrowDownRight)}
            <section className="space-y-1">
              <h3 className="text-xs font-medium tracking-wide text-muted-foreground uppercase">
                References · {node.references.length}
              </h3>
              {node.references.map((reference) => (
                <p key={where(reference)} className="font-mono text-xs text-muted-foreground">
                  {where(reference)}
                </p>
              ))}
            </section>
          </TabsContent>
          <TabsContent value="docs" className="space-y-6 p-4">
            {node.expansions.length === 0 && <p className="text-sm text-muted-foreground">This node has no docs.</p>}
            {node.expansions.map((path) => (
              <article key={path}>
                <p className="mb-3 font-mono text-xs text-muted-foreground">{path}</p>
                {/* react-markdown does not render raw HTML, so untrusted Markdown cannot run scripts. */}
                <div className="markdown">
                  <Markdown remarkPlugins={[remarkGfm]}>{workspace.documents[path]}</Markdown>
                </div>
              </article>
            ))}
          </TabsContent>
        </ScrollArea>
      </Tabs>
    </aside>
  )
}
