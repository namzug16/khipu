import { useEffect, useMemo, useRef, useState } from "react"
import {
  Background,
  BackgroundVariant,
  Controls,
  MarkerType,
  MiniMap,
  ReactFlow,
  useNodesState,
  useReactFlow,
  type Edge,
} from "@xyflow/react"

import { HighlightContext, NodeCard, type NodeCardType } from "@/components/NodeCard"
import { diagramColor, type Workspace } from "@/data"
import { layout, NODE_HEIGHT, NODE_WIDTH, type VisibleGraph } from "@/graph"

const nodeTypes = { card: NodeCard }

export function GraphCanvas({
  workspace,
  graph,
  selectedId,
  centerOn,
  onSelect,
  onOpen,
}: {
  workspace: Workspace
  graph: VisibleGraph
  selectedId: string | null
  /** Changes when the app asks to move the camera to the selected node. */
  centerOn: { id: string } | null
  onSelect: (id: string | null) => void
  onOpen: (id: string) => void
}) {
  const { fitView, setCenter, getZoom } = useReactFlow()
  const [nodes, setNodes, onNodesChange] = useNodesState<NodeCardType>([])
  const [hoveredId, setHoveredId] = useState<string | null>(null)
  const laidOutWorkspace = useRef<Workspace | null>(null)
  const centeredRequest = useRef<{ id: string } | null>(null)
  const centerOnRef = useRef(centerOn)
  // Declared before the layout effect, so the layout effect reads the current request.
  useEffect(() => {
    centerOnRef.current = centerOn
  }, [centerOn])
  const byId = useMemo(() => new Map(workspace.nodes.map((node) => [node.id, node])), [workspace])

  useEffect(() => {
    const positions = layout(graph)
    setNodes(
      [...graph.nodeIds].map((id) => {
        const node = byId.get(id)!
        const color = diagramColor(workspace.diagrams, node.definition.file)
        return { id, type: "card", position: positions.get(id)!, data: { node, color } }
      }),
    )
    // New data from a file edit keeps the camera where the user put it.
    const dataChanged = laidOutWorkspace.current !== null && laidOutWorkspace.current !== workspace
    laidOutWorkspace.current = workspace
    if (!dataChanged && centeredRequest.current === centerOnRef.current) requestAnimationFrame(() => fitView({ duration: 300, padding: 0.15, maxZoom: 1.1 }))
  }, [graph, byId, workspace, setNodes, fitView])

  // The node can arrive one render after the request, when the request also changed the visible graph.
  useEffect(() => {
    const node = centerOn && nodes.find((candidate) => candidate.id === centerOn.id)
    if (!node || centeredRequest.current === centerOn) return
    centeredRequest.current = centerOn
    setCenter(node.position.x + NODE_WIDTH / 2, node.position.y + NODE_HEIGHT / 2, {
      zoom: Math.max(getZoom(), 1),
      duration: 400,
    })
  }, [centerOn, nodes, setCenter, getZoom])

  const focusId = hoveredId ?? selectedId
  const litIds = useMemo(() => {
    if (!focusId || !graph.nodeIds.has(focusId)) return null
    const lit = new Set([focusId])
    graph.edges.forEach(({ edge }) => {
      if (edge.from === focusId) lit.add(edge.to)
      if (edge.to === focusId) lit.add(edge.from)
    })
    return lit
  }, [focusId, graph])

  const edges: Edge[] = useMemo(
    () =>
      graph.edges.map(({ index, edge }) => {
        const touched = focusId !== null && (edge.from === focusId || edge.to === focusId)
        const color = touched ? "var(--primary)" : "var(--muted-foreground)"
        return {
          id: String(index),
          source: edge.from,
          target: edge.to,
          label: edge.label ?? undefined,
          animated: touched,
          markerEnd: { type: MarkerType.ArrowClosed, color },
          style: { stroke: color, strokeWidth: touched ? 1.75 : 1, opacity: focusId && !touched ? 0.25 : 1 },
          labelStyle: { fill: "var(--foreground)", fontSize: 11 },
          labelBgStyle: { fill: "var(--background)" },
        }
      }),
    [graph, focusId],
  )

  return (
    <HighlightContext.Provider value={{ selectedId, litIds }}>
      <ReactFlow
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        onNodesChange={onNodesChange}
        onNodeClick={(_, node) => onSelect(node.id)}
        onNodeDoubleClick={(_, node) => onOpen(node.id)}
        onNodeMouseEnter={(_, node) => setHoveredId(node.id)}
        onNodeMouseLeave={() => setHoveredId(null)}
        onPaneClick={() => onSelect(null)}
        nodesConnectable={false}
        zoomOnDoubleClick={false}
        minZoom={0.1}
      >
        <Background variant={BackgroundVariant.Dots} gap={20} size={1} />
        <Controls showInteractive={false} />
        <MiniMap pannable zoomable nodeColor={(node) => (node as NodeCardType).data.color} />
      </ReactFlow>
    </HighlightContext.Provider>
  )
}
