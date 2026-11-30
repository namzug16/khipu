import { expect, test } from "bun:test"

import type { KhipuEdge, KhipuNode, Workspace } from "@/data"
import { layout, visibleGraph } from "@/graph"

const at = (file: string) => ({ file, line: 1, column: 1 })
const node = (id: string, file: string, referencedIn: string[] = []): KhipuNode => ({
  id,
  label: id,
  definition: at(file),
  references: referencedIn.map(at),
  expansions: [],
})
const edge = (from: string, to: string, file: string): KhipuEdge => ({ from, to, label: null, source: at(file) })

// a -> b -> c -> d, and e -> b. app.mmd draws a -> b and references b; flow.mmd draws the rest.
const workspace: Workspace = {
  valid: true,
  diagrams: [],
  nodes: [node("a", "app.mmd"), node("b", "flow.mmd", ["app.mmd"]), node("c", "flow.mmd"), node("d", "flow.mmd"), node("e", "flow.mmd")],
  edges: [edge("a", "b", "app.mmd"), edge("b", "c", "flow.mmd"), edge("c", "d", "flow.mmd"), edge("e", "b", "flow.mmd")],
  diagnostics: [],
  documents: {},
}
const sorted = (ids: Set<string>) => [...ids].sort()

test("graph mode shows one diagram with its references", () => {
  const graph = visibleGraph(workspace, { mode: "graph", diagram: "app.mmd" })
  expect(sorted(graph.nodeIds)).toEqual(["a", "b"])
  expect(graph.edges.map(({ index }) => index)).toEqual([0])
})

test("focus mode follows both directions up to the depth", () => {
  const graph = visibleGraph(workspace, { mode: "focus", root: "b", depth: 1, opened: [] })
  expect(sorted(graph.nodeIds)).toEqual(["a", "b", "c", "e"])
  expect(graph.edges.map(({ index }) => index)).toEqual([0, 1, 3])
})

test("opening a node adds its children", () => {
  const graph = visibleGraph(workspace, { mode: "focus", root: "b", depth: 1, opened: ["c"] })
  expect(sorted(graph.nodeIds)).toEqual(["a", "b", "c", "d", "e"])
})

test("focus mode skips nodes that an edit removed", () => {
  const graph = visibleGraph(workspace, { mode: "focus", root: "gone", depth: 2, opened: ["also_gone"] })
  expect(graph.nodeIds.size).toBe(0)
})

test("layout places parents above children", () => {
  const positions = layout(visibleGraph(workspace, { mode: "graph", diagram: null }))
  expect(positions.get("a")!.y).toBeLessThan(positions.get("b")!.y)
  expect(positions.get("b")!.y).toBeLessThan(positions.get("d")!.y)
})
