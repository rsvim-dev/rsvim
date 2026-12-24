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
 * - `Rsvim.events`: Event handling, see {@link events}.
 * - `Rsvim.fs`: File system and file IO, see {@link fs}.
 * - `Rsvim.opt`: Editor options, see {@link opt}.
 * - `Rsvim.process`: Editor process control, see {@link process}.
 * - `Rsvim.syn`: Tree-sitter syntax highlighting, see {@link syn}.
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
 * @packageDocumentation
 */

// Rollup inlines these modules into this file's bundle (see `rollup.config.js`),
// they are only reachable through the `Rsvim` global object at runtime.
import * as RsvimBuf from "./buf.js";
import * as RsvimCmd from "./cmd.js";
import * as RsvimEvents from "./events.js";
import * as RsvimFs from "./fs.js";
import * as RsvimOpt from "./opt.js";
import * as RsvimProcess from "./process.js";
import * as RsvimSyn from "./syn.js";

/**
 * The `Rsvim` global object.
 *
 * @mergeModuleWith 01__rsvim
 */
export namespace Rsvim {
  export import buf = RsvimBuf;
  export import cmd = RsvimCmd;
  export import events = RsvimEvents;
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
