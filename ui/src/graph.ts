import dagre from "@dagrejs/dagre"

import type { KhipuEdge, Workspace } from "@/data"

export type View =
  | { mode: "graph"; diagram: string | null }
  | { mode: "focus"; root: string; depth: number; opened: string[] }

export type VisibleGraph = { nodeIds: Set<string>; edges: { index: number; edge: KhipuEdge }[] }

export const NODE_WIDTH = 200
export const NODE_HEIGHT = 56

/** Graph mode shows one diagram as it is drawn, or everything. Focus mode shows the
 * neighborhood of the root plus the children of each opened node. */
export function visibleGraph(workspace: Workspace, view: View): VisibleGraph {
  const indexed = workspace.edges.map((edge, index) => ({ index, edge }))
  if (view.mode === "graph") {
    if (view.diagram === null) return { nodeIds: new Set(workspace.nodes.map((node) => node.id)), edges: indexed }
    const inDiagram = (file: string) => file === view.diagram
    const nodeIds = new Set(
      workspace.nodes
        .filter((node) => inDiagram(node.definition.file) || node.references.some((reference) => inDiagram(reference.file)))
        .map((node) => node.id),
    )
    return { nodeIds, edges: indexed.filter(({ edge }) => inDiagram(edge.source.file)) }
  }

  // After an edit the root or an opened node can be gone; show only nodes that still exist.
  const known = new Set(workspace.nodes.map((node) => node.id))
  const nodeIds = new Set(known.has(view.root) ? [view.root] : [])
  let frontier = [...nodeIds]
  for (let step = 0; step < view.depth; step++) {
    frontier = workspace.edges
      .flatMap((edge) => (frontier.includes(edge.from) ? [edge.to] : frontier.includes(edge.to) ? [edge.from] : []))
      .filter((id) => !nodeIds.has(id))
    frontier.forEach((id) => nodeIds.add(id))
  }
  for (const opened of view.opened.filter((id) => known.has(id))) {
    nodeIds.add(opened)
    workspace.edges.filter((edge) => edge.from === opened).forEach((edge) => nodeIds.add(edge.to))
  }
  return { nodeIds, edges: indexed.filter(({ edge }) => nodeIds.has(edge.from) && nodeIds.has(edge.to)) }
}

/** Top-left positions for React Flow, top to bottom like the Mermaid sources. */
export function layout(graph: VisibleGraph): Map<string, { x: number; y: number }> {
  const layoutGraph = new dagre.graphlib.Graph({ multigraph: true })
  layoutGraph.setGraph({ rankdir: "TB", nodesep: 40, ranksep: 70 })
  layoutGraph.setDefaultEdgeLabel(() => ({}))
  graph.nodeIds.forEach((id) => layoutGraph.setNode(id, { width: NODE_WIDTH, height: NODE_HEIGHT }))
  graph.edges.forEach(({ index, edge }) => layoutGraph.setEdge(edge.from, edge.to, {}, String(index)))
  dagre.layout(layoutGraph)
  const positions = new Map<string, { x: number; y: number }>()
  graph.nodeIds.forEach((id) => {
    const { x, y } = layoutGraph.node(id)
    positions.set(id, { x: x - NODE_WIDTH / 2, y: y - NODE_HEIGHT / 2 })
  })
  return positions
}
