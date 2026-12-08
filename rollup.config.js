// Rollup configuration for bundling the JavaScript runtime.
//
// The `.js` files under `./build/` are compiled from `./src/*.ts` by `tsc`, see
// `tsconfig.json`. Rollup bundles them into `./build/*.bundle.js` and
// tree-shakes unused code. Keep the "es" format, since the js runtime loads
// them as modules.
//
// The js runtime has no module resolution for npm packages or for the runtime
// sources, it only evaluates the bundles embedded by
// `rsvim_core/src/js/binding.rs`. Every import must therefore be inlined into
// the bundle: `node-resolve` inlines the npm dependencies, and the relative
// imports (e.g. `01__rsvim` imports `./buf.js`) are inlined by rollup itself.
//
// Usage: npx rollup -c

import { nodeResolve } from "@rollup/plugin-node-resolve";

// Entry modules, each is evaluated once when the js runtime starts:
// - `00__web` installs the web platform APIs on `globalThis`.
// - `01__rsvim` installs the `Rsvim` global object.
const ENTRIES = ["00__web", "01__rsvim"];

/** @type {import("rollup").RollupOptions[]} */
export default ENTRIES.map((name) => ({
  input: `./build/${name}.js`,
  output: {
    file: `./build/${name}.bundle.js`,
    format: "es",
  },
  plugins: [nodeResolve()],
}));
