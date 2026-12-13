/**
 * ---
 * title: Rsvim API
 * sidebar_position: 2
 * ---
 *
 * The `Rsvim` global object, it contains all the editor APIs:
 *
 * - `Rsvim.buf`: Vim buffers, see {@link buf}.
 * - `Rsvim.cmd`: Ex commands, see {@link cmd}.
 * - `Rsvim.fs`: File system and file IO, see {@link fs}.
 * - `Rsvim.opt`: Editor options, see {@link opt}.
 * - `Rsvim.process`: Child process and editor process control, see {@link process}.
 * - `Rsvim.syn`: Tree-sitter syntax highlighting, see {@link syn}.
 *
 * @packageDocumentation
 *
 * @categoryDescription Global Object
 * The global object.
 */

// Rollup inlines these modules into this file's bundle (see `rollup.config.js`),
// at runtime they are reachable through the `Rsvim` global object, and the
// `rsvim:*` modules re-export them (see
// `rsvim_core/src/js/module/core_loader.rs`).
import { buf as RsvimBuf } from "./buf.js";
import { cmd as RsvimCmd } from "./cmd.js";
import { fs as RsvimFs } from "./fs.js";
import { opt as RsvimOpt } from "./opt.js";
import { process as RsvimProcess } from "./process.js";
import { syn as RsvimSyn } from "./syn.js";

/**
 * The `Rsvim` global object.
 *
 * @example
 * ```javascript
 * const bufId = Rsvim.buf.current();
 *
 * // Or create an alias to 'Rsvim.buf'.
 * const buf = Rsvim.buf;
 * const bufId = buf.current();
 * ```
 *
 * @category Global Object
 */
export namespace Rsvim {
  export import buf = RsvimBuf;
  export import cmd = RsvimCmd;
  export import fs = RsvimFs;
  export import opt = RsvimOpt;
  export import process = RsvimProcess;
  export import syn = RsvimSyn;
}

// Capture the type of the "Rsvim" namespace BEFORE the global object "Rsvim"
// declared below shadows it.
type RsvimNamespaceType = typeof Rsvim;

((globalThis: { Rsvim: RsvimNamespaceType }) => {
  globalThis.Rsvim = Rsvim;
})(globalThis as unknown as { Rsvim: RsvimNamespaceType });

/// Declarations for .d.ts
declare global {
  // @ts-ignore Ignore warning
  var Rsvim: RsvimNamespaceType;
}
