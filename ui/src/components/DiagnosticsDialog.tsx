import { Badge } from "@/components/ui/badge"
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { ScrollArea } from "@/components/ui/scroll-area"
import type { Workspace } from "@/data"

export function DiagnosticsDialog({
  workspace,
  open,
  onOpenChange,
  onDiagram,
}: {
  workspace: Workspace
  open: boolean
  onOpenChange: (open: boolean) => void
  onDiagram: (file: string) => void
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Diagnostics</DialogTitle>
          <DialogDescription>
            {workspace.valid
              ? "The workspace is valid."
              : "The workspace has errors. The graph shows only the parts that linked correctly."}{" "}
            Run <code>kh validate</code> after you fix them.
          </DialogDescription>
        </DialogHeader>
        <ScrollArea className="max-h-[60vh]">
          <ul className="space-y-2">
            {workspace.diagnostics.map((diagnostic, index) => (
              <li key={index}>
                <button
                  className="w-full rounded-md border p-3 text-left text-sm hover:bg-accent disabled:pointer-events-none"
                  disabled={!diagnostic.location}
                  onClick={() => {
                    onOpenChange(false)
                    onDiagram(diagnostic.location!.file)
                  }}
                >
                  <div className="flex items-center gap-2">
                    <Badge variant={diagnostic.severity === "error" ? "destructive" : "secondary"}>{diagnostic.severity}</Badge>
                    <span className="font-mono text-xs">{diagnostic.code}</span>
                    {diagnostic.location && (
                      <span className="ml-auto font-mono text-xs text-muted-foreground">
                        {diagnostic.location.file}:{diagnostic.location.line}
                      </span>
                    )}
                  </div>
                  <p className="mt-1.5">{diagnostic.message}</p>
                </button>
              </li>
            ))}
          </ul>
        </ScrollArea>
      </DialogContent>
    </Dialog>
  )
}
