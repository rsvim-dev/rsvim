/**
 * ---
 * title: process
 * ---
 *
 * Use `Rsvim.process.exit()` to quit the editor.
 *
 * @packageDocumentation
 */

import { isNumber } from "es-toolkit/predicate/isNumber";
import { assert } from "es-toolkit/util";

declare const __InternalRsvimGlobalObject: {
  process_exit(exitCode: number): void;
};

/**
 * Exit editor.
 *
 * :::tip
 * To ensure file system data safety, editor will wait for all the ongoing file write operations
 * to complete before actually exiting, however any new write requests will be rejected.
 * :::
 *
 * @param {number} exitCode - (Optional) The editor process exit with this exit code, by default with code `0`.
 *
 * @throws Throws {@link !Error} if `exitCode` is neither an integer nor `undefined`.
 *
 * @example
 * ```javascript
 * const process = Rsvim.process;
 *
 * // Exit with default exit code `0`.
 * process.exit();
 *
 * // Exit with error exit code `-1`.
 * process.exit(-1);
 * ```
 */
export function exit(exitCode?: number): void {
  exitCode = exitCode ?? 0;
  assert(
    isNumber(exitCode),
    `process.exit: code must be a number, got ${typeof exitCode}`,
  );
  assert(
    Number.isInteger(exitCode),
    `process.exit: code must be an integer, got ${typeof exitCode}`,
  );
  __InternalRsvimGlobalObject.process_exit(exitCode);
}
