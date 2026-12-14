import { isBoolean } from "es-toolkit/predicate/isBoolean";
import { isNumber } from "es-toolkit/predicate/isNumber";
import { isString } from "es-toolkit/predicate/isString";
import { assert } from "es-toolkit/util";

/**
 * ---
 * title: opt API
 * sidebar_position: 6
 * ---
 *
 * The `Rsvim.opt` object for editor options.
 *
 * @packageDocumentation
 *
 * @categoryDescription Editor APIs
 * These APIs are specific for editor, such as buffers, windows, key mappings, etc.
 *
 * @categoryDescription General APIs
 * These APIs are general for common javascript-based runtime, similar to [Deno APIs](https://docs.deno.com/api/deno/).
 */

/**
 * The `Rsvim.opt` object for editor options. These options will change the editor's behavior
 * and suit user's personal habits.
 *
 * There are 3 kinds of editor option:
 * - Global options: Options that are global that you use one value for all Rsvim component instances such
 *   as buffer, window, statusline, etc. When you change the option, it will take effect immediately and
 *   affect all existing instances.
 * - Local options: Options that only apply to one component instance, each instance has its own copy of
 *   this option, thus each can have its own value. This allow you to set an option in one instance, without
 *   modifying other instances.
 * - Global local options: Options that are global, and will be copy to a newly created Rsvim component
 *   instance. A global-local-option always has its corresponding local-option. When you change the option,
 *   it only will apply to the newly created instances, but cannot modify existing instances.
 *
 * @example
 * ```javascript
 * const opt = Rsvim.opt;
 *
 * opt.setWrap(true);
 * ```
 *
 * @category Editor APIs
 */
export namespace opt {
  /**
   * @see {@link getFileEncoding}
   * @inline
   * */
  export type FileEncodingOption = "utf-8";

  /**
   * @see {@link getFileFormat}
   * @inline
   */
  export type FileFormatOption = "dos" | "unix" | "mac";

  /**
   * Get the _expand-tab_ option. Local to buffer.
   *
   * When in insert mode, inserts [spaces](https://en.wikipedia.org/wiki/Whitespace_character) (ASCII `32`)
   * instead of a [horizontal tab](https://en.wikipedia.org/wiki/Tab_key) (ASCII `9`).
   *
   * See {@link getShiftWidth} to get the number of spaces when inserting.
   *
   * @returns {boolean}
   *
   * @defaultValue `false`
   *
   * @example
   * ```javascript
   * // Get the 'expand-tab' option.
   * const value = opt.getExpandTab();
   * ```
   */
  export function getExpandTab(): boolean {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_expand_tab();
  }

  /**
   * Set the _expand-tab_ option.
   *
   * @param {boolean} value - The _expand-tab_ option.
   * @throws Throws {@link !Error} if value is not a boolean.
   *
   * @example
   * ```javascript
   * // Set the 'expand-tab' option.
   * opt.setExpandTab(true);
   * ```
   */
  export function setExpandTab(value: boolean): void {
    assert(
      isBoolean(value),
      `opt.setExpandTab: value must be a boolean, got ${typeof value}`,
    );
    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_expand_tab(value);
  }

  /**
   * Get the _file-encoding_ option. Local to buffer.
   *
   * Sets the [character encoding](https://en.wikipedia.org/wiki/Character_encoding) for the file of this buffer.
   * This will determine which character encoding is used when RSVIM read/write a file from file system.
   *
   * :::warning
   * For now, only **utf-8** encoding is supported.
   * :::
   *
   * @returns {opt.FileEncodingOption}
   *
   * @defaultValue `"utf-8"`
   *
   * @example
   * ```javascript
   * // Get the 'file-encoding' option.
   * const value = opt.getFileEncoding();
   * ```
   */
  export function getFileEncoding(): opt.FileEncodingOption {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_file_encoding();
  }

  /**
   * Set the _file-encoding_ option.
   *
   * @param {opt.FileEncodingOption} value - The _file-encoding_ option.
   * @throws Throws {@link !Error} if value is an invalid option.
   *
   * @example
   * ```javascript
   * // Set the 'file-encoding' option.
   * opt.setFileEncoding("utf-8");
   * ```
   */
  export function setFileEncoding(value: opt.FileEncodingOption): void {
    assert(
      value === "utf-8",
      `opt.setFileEncoding: value is invalid: ${value}`,
    );
    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_file_encoding(value);
  }

  /**
   * Get the _file-format_ option. Local to buffer.
   *
   * Sets the [line end](https://en.wikipedia.org/wiki/Newline) for the buffer. There are 3 kinds of line end:
   * - `CRLF`: used by [Windows](https://www.microsoft.com/windows).
   * - `LF`: used by [Linux](https://en.wikipedia.org/wiki/Linux) and [Unix](https://en.wikipedia.org/wiki/Unix) (include [MacOS](https://www.apple.com/macos/)).
   * - `CR`: used by [classic MacOS](https://en.wikipedia.org/wiki/Classic_Mac_OS).
   *
   * :::warning
   * Today's Mac also uses `LF` as line end, you should never use `CR` any more.
   * :::
   *
   * For this option, it has below choices:
   * - `"dos"`: equivalent to `CRLF` line end.
   * - `"unix"`: equivalent to `LF` line end.
   * - `"mac"`: equivalent to `CR` line end.
   *
   * @returns {opt.FileFormatOption}
   *
   * @defaultValue `"dos"` for Windows/MS-DOS, `"unix"` for Linux/Unix/MacOS.
   *
   * @example
   * ```javascript
   * // Get the 'file-format' option.
   * const value = opt.getFileFormat();
   * ```
   */
  export function getFileFormat(): opt.FileFormatOption {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_file_format();
  }

  /**
   * Set the _file-format_ option.
   *
   * @param {opt.FileFormatOption} value - The _file-format_ option.
   * @throws Throws {@link !Error} if value is an invalid option.
   *
   * @example
   * ```javascript
   * // Set the 'file-format' option.
   * opt.setFileFormat("unix");
   * ```
   */
  export function setFileFormat(value: opt.FileFormatOption): void {
    assert(
      ["dos", "unix", "mac"].includes(value),
      `opt.setFileFormat: value is invalid: ${value}`,
    );
    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_file_format(value);
  }

  /**
   * Get the _fix-end-of-line_ option. Local to buffer.
   *
   * WHen writing a file and this options is enabled, `EOL` (`LF`, `CR`, `CRLF`) at the end of file will be restored if missing. Disable this option if you want to preserve the situation from the original file.
   *
   * @see {@link getFileFormat}
   *
   * @returns {boolean}
   *
   * @defaultValue `true`
   *
   * @example
   * ```javascript
   * // Get the 'fix-end-of-line' option.
   * const value = opt.getFixEndOfLine();
   * ```
   */
  export function getFixEndOfLine(): boolean {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_fix_end_of_line();
  }

  /**
   * Set the _fix-end-of-line_ option.
   *
   * @param {boolean} value - The _fix-end-of-line_ option.
   * @throws Throws {@link !Error} if value is not a boolean.
   *
   * @example
   * ```javascript
   * // Set the 'fix-end-of-line' option.
   * opt.setFixEndOfLine(false);
   * ```
   */
  export function setFixEndOfLine(value: boolean): void {
    assert(
      isBoolean(value),
      `opt.setFixEndOfLine: value must be a boolean, got ${typeof value}`,
    );
    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_fix_end_of_line(value);
  }

  /**
   * Get the _line-break_ option. This options is also known as
   * [word wrap](https://en.wikipedia.org/wiki/Line_wrap_and_word_wrap). Local to window.
   *
   * If `true`, Vim will wrap long lines by a word boundary rather than at the last character that fits on the screen.
   * It only affects the way the file is displayed, not its contents.
   *
   * This option is not used when the {@link getWrap} option is `false`.
   *
   * @returns {boolean}
   *
   * @defaultValue `false`
   *
   * @example
   * ```javascript
   * // Get the 'lineBreak' option.
   * const value = opt.getLineBreak();
   * ```
   */
  export function getLineBreak(): boolean {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_line_break();
  }

  /**
   * Set the _line-break_ option.
   *
   * @param {boolean} value - The _line-break_ option.
   * @throws Throws {@link !Error} if value is not a boolean.
   *
   * @example
   * ```javascript
   * // Set the 'lineBreak' option.
   * opt.setLineBreak(true);
   * ```
   */
  export function setLineBreak(value: boolean): void {
    assert(
      isBoolean(value),
      `opt.setLineBreak: value must be a boolean, got ${typeof value}`,
    );
    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_line_break(value);
  }

  /**
   * Get the _shift-width_ option. Local to buffer.
   *
   * When {@link getExpandTab} is `true`, the number of spaces that is used when inserts a
   * [horizontal tab](https://en.wikipedia.org/wiki/Tab_key) (ASCII `9`).
   *
   * When {@link getExpandTab} is `false`, this option is not been used.
   *
   *
   * @returns {number}
   *
   * @defaultValue `8`
   *
   * @example
   * ```javascript
   * // Get the 'shift-width' option.
   * const value = opt.getShiftWidth();
   * ```
   */
  export function getShiftWidth(): number {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_shift_width();
  }

  /**
   * Set the _shift-width_ option. It only accepts an integer between `[1,255]`, if the value is out of range, it will be bound to this range.
   *
   *
   * @param {number} value - The _shift-width_ option.
   * @throws Throws {@link !Error} if value is not an integer.
   *
   * @example
   * ```javascript
   * // Set the 'shift-width' option.
   * opt.setShiftWidth(4);
   * ```
   */
  export function setShiftWidth(value: number): void {
    assert(
      isNumber(value),
      `opt.setShiftWidth: value must be a number, got ${typeof value}`,
    );
    assert(
      Number.isInteger(value),
      `opt.setShiftWidth: value must be an integer, got ${typeof value}`,
    );

    // Bound the value into the range of `[1, 255]`.
    if (value < 1) {
      value = 1;
    }
    if (value > 255) {
      value = 255;
    }

    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_shift_width(value);
  }

  /**
   * Get the _syntax-parser-lib-path_ option. Global option.
   *
   * By default the syntax parser libs are stored in `${RSVIM_CONFIG_HOME}/.tree-sitter-parsers` folder. `${RSVIM_CONFIG_HOME}` is the configuration home for rsvim.
   *
   * @see [Rsvim Configuration](https://rsvim.github.io/docs/manual/configuration)
   *
   * @returns {string}
   *
   * @defaultValue `${RSVIM_CONFIG_HOME}/.tree-sitter-parsers`
   *
   * @example
   * ```javascript
   * // Get the 'syntax-parser-lib-path' option.
   * const value = opt.getSyntaxParserLibPath();
   * ```
   */
  export function getSyntaxParserLibPath(): string {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_syntax_parser_lib_path();
  }

  /**
   * Set the _syntax-parser-lib-path_ option. It only accepts a string which represents the file path on your local machine, which is used to save all compiled tree-sitter parser dynamic libraries.
   *
   * @param {string} value - The _syntax-parser-lib-path_ option.
   * @throws Throws {@link !Error} if value is not a string.
   *
   * @example
   * ```javascript
   * // Set the 'syntax-parser-lib-path' option.
   * opt.setSyntaxParserLibPath(".");
   * ```
   */
  export function setSyntaxParserLibPath(value: string): void {
    assert(
      isString(value),
      `opt.setSyntaxParserLibPath: value must be a string, got ${typeof value}`,
    );
    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_syntax_parser_lib_path(value);
  }

  /**
   * Get the _tab-stop_ option. This option is also known as
   * [tab-size](https://developer.mozilla.org/en-US/docs/Web/CSS/tab-size).
   * Local to buffer.
   *
   * This option changes how text is displayed.
   *
   * Defines how many columns (on the terminal) used to display the
   * [horizontal tab](https://en.wikipedia.org/wiki/Tab_key) (ASCII `9`). This value should be between `[1,255]`.
   *
   *
   * @returns {number}
   *
   * @defaultValue `8`
   *
   * @example
   * ```javascript
   * // Get the 'tab-stop' option.
   * const value = opt.getTabStop();
   * ```
   */
  export function getTabStop(): number {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_tab_stop();
  }

  /**
   * Set the _tab-stop_ option. It only accepts an integer between `[1,255]`, if the value is out of range, it will be bound to this range.
   *
   * @param {number} value - The _tab-stop_ option.
   * @throws Throws {@link !Error} if value is not an integer.
   *
   * @example
   * ```javascript
   * // Set the 'tab-stop' option.
   * opt.setTabStop(4);
   * ```
   */
  export function setTabStop(value: number): void {
    assert(
      isNumber(value),
      `opt.setTabStop: value must be a number, got ${typeof value}`,
    );
    assert(
      Number.isInteger(value),
      `opt.setTabStop: value must be an integer, got ${typeof value}`,
    );

    // Bound the value into the range of `[1, 255]`.
    if (value < 1) {
      value = 1;
    }
    if (value > 255) {
      value = 255;
    }

    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_tab_stop(value);
  }

  /**
   * Get the _wrap_ option. This option is also known as
   * [line wrap](https://en.wikipedia.org/wiki/Line_wrap_and_word_wrap). Local to window.
   *
   * This option changes how text is displayed.
   *
   * When `true`, lines longer than the width of the window will wrap and
   * displaying continues on the next line. When `false` lines will not wrap
   * and only part of long lines will be displayed. When the cursor is
   * moved to a part that is not shown, the screen will scroll horizontally.
   *
   * The line will be broken in the middle of a word if necessary. See {@link getLineBreak}
   * to get the break at a word boundary.
   *
   * @returns {boolean}
   *
   * @defaultValue `true`
   *
   * @example
   * ```javascript
   * // Get the 'wrap' option.
   * const value = opt.getWrap();
   * ```
   */
  export function getWrap(): boolean {
    // @ts-ignore Ignore warning
    return __InternalRsvimGlobalObject.opt_get_wrap();
  }

  /**
   * Set the _wrap_ option.
   *
   * @param {boolean} value - The _wrap_ option.
   * @throws Throws {@link !Error} if value is not a boolean.
   *
   * @example
   * ```javascript
   * // Set the 'wrap' option.
   * opt.setWrap(true);
   * ```
   */
  export function setWrap(value: boolean): void {
    assert(
      isBoolean(value),
      `opt.setWrap: value must be a boolean, got ${typeof value}`,
    );
    // @ts-ignore Ignore warning
    __InternalRsvimGlobalObject.opt_set_wrap(value);
  }
}
