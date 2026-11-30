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

// `kh export --format html` puts the export in #khipu-data. Under `kh ui` and `bun run dev` the tag still
// holds the placeholder string, and the server gives fresh data at /khipu-data.json.
export function embeddedWorkspace(): Workspace | null {
  const embedded = JSON.parse(document.getElementById("khipu-data")?.textContent ?? "null")
  return typeof embedded === "object" ? embedded : null
}

export async function fetchWorkspaceText(): Promise<string> {
  const response = await fetch("/khipu-data.json", { cache: "no-store" })
  if (!response.ok) throw new Error(await response.text())
  return response.text()
}

const DIAGRAM_HUES = [210, 150, 30, 280, 350, 60, 190, 320]

export function diagramColor(diagrams: Diagram[], file: string) {
  const index = diagrams.findIndex((diagram) => diagram.file === file)
  return `oklch(0.68 0.15 ${DIAGRAM_HUES[index % DIAGRAM_HUES.length]})`
}
