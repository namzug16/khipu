import { execFileSync } from "node:child_process"
import path from "node:path"
import tailwindcss from "@tailwindcss/vite"
import react from "@vitejs/plugin-react"
import { defineConfig, type Plugin } from "vite"
import { viteSingleFile } from "vite-plugin-singlefile"

// `bun run dev` serves a fresh `kh export` of KHIPU_DIR (default: examples/shop) on each page load.
const khipuDevData: Plugin = {
  name: "khipu-dev-data",
  apply: "serve",
  configureServer(server) {
    server.middlewares.use("/khipu-data.json", (_request, response) => {
      const workspace = path.resolve(process.env.KHIPU_DIR ?? path.join(__dirname, "../examples/shop"))
      const manifest = path.join(__dirname, "../Cargo.toml")
      response.setHeader("content-type", "application/json")
      response.end(execFileSync("cargo", ["run", "-q", "--manifest-path", manifest, "--", "--dir", workspace, "export"]))
    })
  },
}

// One self-contained index.html, so `kh export --format html` can embed it.
export default defineConfig({
  plugins: [react(), tailwindcss(), viteSingleFile(), khipuDevData],
  resolve: { alias: { "@": path.resolve(__dirname, "./src") } },
})
