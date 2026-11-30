import { FileText } from "lucide-react"

import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command"
import type { Workspace } from "@/data"

export function SearchDialog({
  workspace,
  open,
  onOpenChange,
  onGoTo,
}: {
  workspace: Workspace
  open: boolean
  onOpenChange: (open: boolean) => void
  onGoTo: (id: string) => void
}) {
  return (
    <CommandDialog
      open={open}
      onOpenChange={onOpenChange}
      title="Search nodes"
      description="Search node IDs and labels"
    >
      <Command>
        <CommandInput placeholder="Search nodes…" />
        <CommandList>
          <CommandEmpty>No node found.</CommandEmpty>
          <CommandGroup heading="Nodes">
            {workspace.nodes.map((node) => (
              <CommandItem
                key={node.id}
                value={`${node.label} ${node.id}`}
                onSelect={() => {
                  onOpenChange(false)
                  onGoTo(node.id)
                }}
              >
                <span className="truncate">{node.label}</span>
                <span className="truncate font-mono text-xs text-muted-foreground">{node.id}</span>
                {node.expansions.length > 0 && <FileText className="ml-auto text-muted-foreground" />}
              </CommandItem>
            ))}
          </CommandGroup>
        </CommandList>
      </Command>
    </CommandDialog>
  )
}
