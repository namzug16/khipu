// The result of `kh export`. See `kh schema export`.
export type SourceLocation = { file: string; line: number; column: number }

export type KhipuNode = {
  id: string
  label: string
  definition: SourceLocation
  references: SourceLocation[]
  expansions: string[]
}

export type KhipuEdge = { from: string; to: string; label: string | null; source: SourceLocation }

export type Diagnostic = {
  severity: "error" | "warning"
  code: string
  message: string
  location: SourceLocation | null
  related: SourceLocation[]
}

export type Diagram = { file: string; definitions: number; references: number; edges: number; expansions: number }

export type Workspace = {
  valid: boolean
  diagrams: Diagram[]
  nodes: KhipuNode[]
  edges: KhipuEdge[]
  diagnostics: Diagnostic[]
  documents: Record<string, string>
}

// `kh export --format html` puts the export in #khipu-data. In `bun run dev` the tag still holds the
// placeholder string, so the dev server's /khipu-data.json gives the data instead.
export async function loadWorkspace(): Promise<Workspace> {
  const embedded = JSON.parse(document.getElementById("khipu-data")?.textContent ?? "null")
  if (typeof embedded === "object" && embedded !== null) return embedded
  const response = await fetch("/khipu-data.json")
  if (!response.ok) throw new Error(await response.text())
  return response.json()
}

const DIAGRAM_HUES = [210, 150, 30, 280, 350, 60, 190, 320]

export function diagramColor(diagrams: Diagram[], file: string) {
  const index = diagrams.findIndex((diagram) => diagram.file === file)
  return `oklch(0.68 0.15 ${DIAGRAM_HUES[index % DIAGRAM_HUES.length]})`
}
