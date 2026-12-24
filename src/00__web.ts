/**
 * ---
 * title: Web API
 * sidebar_position: 3
 * ---
 *
 * The [globalThis](https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/globalThis) global object, compatible with [WinterTC](https://min-common-api.proposal.wintertc.org/) web platform APIs.
 *
 * @see [MDN - Web APIs](https://developer.mozilla.org/docs/Web/API).
 *
 * @packageDocumentation
 */

/// <reference lib="esnext.float16" preserve="true" />

import { isFunction } from "es-toolkit/predicate/isFunction";
import { isNumber } from "es-toolkit/predicate/isNumber";
import { isString } from "es-toolkit/predicate/isString";
import { assert } from "es-toolkit/util";

declare const __InternalRsvimGlobalObject: {
  global_encoding_encode(input: string): Uint8Array<ArrayBuffer>;
  global_encoding_encode_into(
    src: string,
    dest: Uint8Array,
  ): TextEncoder.EncodeIntoResult;
  global_encoding_name_from_label(label: string): string | undefined;
  global_encoding_decode_single(
    bytes: Uint8Array,
    encoding: string,
    fatal: boolean,
    ignoreBOM: boolean,
  ): string;
  global_encoding_create_stream_decoder(
    encoding: string,
    ignoreBOM: boolean,
  ): object;
  global_encoding_decode_stream(
    bytes: Uint8Array,
    decoder: object,
    fatal: boolean,
    stream: boolean,
  ): string;
  global_create_timer(
    callback: () => void,
    delay: number,
    repeated: boolean,
  ): number;
  global_clear_timer(timerId: number): void;
  global_queue_microtask(callback: () => void): void;
  global_report_error(error: unknown): void;
};

/**
 * Encode string text into bytes, it only supports "utf-8" encoding.
 *
 * @see {@link !TextEncoder}
 */
export class TextEncoder {
  /**
   * @example
   * ```javascript
   * const encoder = new TextEncoder();
   * ```
   */
  constructor() {}

  /**
   * Encode string text to {@link !Uint8Array}.
   *
   * @example
   * ```javascript
   * const encodedBytes = new TextEncoder().encode("Hello, World!");
   * ```
   *
   * @param input - Value to encode as text. Defaults to an empty string when omitted or `undefined`.
   * @returns {Uint8Array} Encoded uint8 bytes array.
   * @throws {@link !TypeError} if the input cannot be converted to a string.
   */
  encode(input: unknown = ""): Uint8Array<ArrayBuffer> {
    return __InternalRsvimGlobalObject.global_encoding_encode(`${input}`);
  }

  /**
   * Encode string text into {@link !Uint8Array}.
   *
   * @param {string} src - Text that need encode.
   * @param {Uint8Array} dest - Destination that receives the encoded uint8 bytes array.
   * @returns {TextEncoder.EncodeIntoResult} Encode result, it contains two numbers: the "read" Unicode code units from src string, and the "written" UTF-8 bytes into the dest buffer.
   * @throws {@link !TypeError} with code `ERR_INVALID_ARG_TYPE` if src is not a string or dest is not a {@link !Uint8Array}.
   */
  encodeInto(src: string, dest: Uint8Array): TextEncoder.EncodeIntoResult {
    assert(
      isString(src),
      Object.assign(
        new TypeError("TextEncoder.encodeInto: src must be a string"),
        {
          code: "ERR_INVALID_ARG_TYPE",
        },
      ),
    );
    assert(
      dest instanceof Uint8Array && ArrayBuffer.isView(dest),
      Object.assign(
        new TypeError("TextEncoder.encodeInto: dest must be a Uint8Array"),
        {
          code: "ERR_INVALID_ARG_TYPE",
        },
      ),
    );

    // Pass the view itself, not `dest.buffer`: rust writes into the view's
    // own `byteOffset` / `byteLength` window and leaves the rest of the buffer
    // untouched.
    return __InternalRsvimGlobalObject.global_encoding_encode_into(src, dest);
  }

  /**
   * The encoding used by encoder, this always returns "utf-8".
   */
  get encoding(): string {
    return "utf-8";
  }
}

export namespace TextEncoder {
  /**
   * @see {@link TextEncoder}
   * @inline
   */
  export type EncodeIntoResult = { read: number; written: number };
}

// `Object.prototype.toString.call(new TextEncoder())` reports
// `[object TextEncoder]`. Like Node.js and the web IDL, the tag is a
// non-writable, non-enumerable, configurable data property on the prototype.
Object.defineProperty(TextEncoder.prototype, Symbol.toStringTag, {
  configurable: true,
  value: "TextEncoder",
});

/**
 * Decode bytes array into string text.
 *
 * @see {@link !TextDecoder}
 */
export class TextDecoder {
  /** @hidden */
  #streamDecoder: object | null = null;
  /** @hidden */
  #encoding: string;
  /** @hidden */
  #fatal: boolean;
  /** @hidden */
  #ignoreBOM: boolean;

  /**
   * Create a TextDecoder instance with specified encoding.
   *
   * Per the [WHATWG Encoding Standard](https://encoding.spec.whatwg.org/), the encodings supported by the TextDecoder API are outlined in the tables below. For each encoding, one or more aliases may be used.
   *
   * | Encoding | Aliases |
   * |----------|---------|
   * |'ibm866'  | '866', 'cp866', 'csibm866' |
   * |'iso-8859-2' | 'csisolatin2', 'iso-ir-101', 'iso8859-2', 'iso88592', 'iso_8859-2', 'iso_8859-2:1987', 'l2', 'latin2' |
   * |'iso-8859-3' | 'csisolatin3', 'iso-ir-109', 'iso8859-3', 'iso88593', 'iso_8859-3', 'iso_8859-3:1988', 'l3', 'latin3' |
   * | 'iso-8859-4' | 'csisolatin4', 'iso-ir-110', 'iso8859-4', 'iso88594', 'iso_8859-4', 'iso_8859-4:1988', 'l4', 'latin4' |
   * | 'iso-8859-5' | 'csisolatincyrillic', 'cyrillic', 'iso-ir-144', 'iso8859-5', 'iso88595', 'iso_8859-5', 'iso_8859-5:1988' |
   * | 'iso-8859-6' | 'arabic', 'asmo-708', 'csiso88596e', 'csiso88596i', 'csisolatinarabic', 'ecma-114', 'iso-8859-6-e', 'iso-8859-6-i', 'iso-ir-127', 'iso8859-6', 'iso88596', 'iso_8859-6', 'iso_8859-6:1987' |
   * | 'iso-8859-7' | 'csisolatingreek', 'ecma-118', 'elot_928', 'greek', 'greek8', 'iso-ir-126', 'iso8859-7', 'iso88597', 'iso_8859-7', 'iso_8859-7:1987', 'sun_eu_greek' |
   * | 'iso-8859-8' | 'csiso88598e', 'csisolatinhebrew', 'hebrew', 'iso-8859-8-e', 'iso-ir-138', 'iso8859-8', 'iso88598', 'iso_8859-8', 'iso_8859-8:1988', 'visual' |
   * | 'iso-8859-8-i' | 'csiso88598i', 'logical' |
   * | 'iso-8859-10' | 'csisolatin6', 'iso-ir-157', 'iso8859-10', 'iso885910', 'l6', 'latin6' |
   * | 'iso-8859-13' | 'iso8859-13', 'iso885913' |
   * | 'iso-8859-14' | 'iso8859-14', 'iso885914' |
   * | 'iso-8859-15' | 'csisolatin9', 'iso8859-15', 'iso885915', 'iso_8859-15', 'l9' |
   * | 'koi8-r' | 'cskoi8r', 'koi', 'koi8', 'koi8_r' |
   * | 'koi8-u' | 'koi8-ru' |
   * | 'macintosh' | 'csmacintosh', 'mac', 'x-mac-roman' |
   * | 'windows-874' | 'dos-874', 'iso-8859-11', 'iso8859-11', 'iso885911', 'tis-620' |
   * | 'windows-1250' | 'cp1250', 'x-cp1250' |
   * | 'windows-1251' | 'cp1251', 'x-cp1251' |
   * | 'windows-1252' | 'ansi_x3.4-1968', 'ascii', 'cp1252', 'cp819', 'csisolatin1', 'ibm819', 'iso-8859-1', 'iso-ir-100', 'iso8859-1', 'iso88591', 'iso_8859-1', 'iso_8859-1:1987', 'l1', 'latin1', 'us-ascii', 'x-cp1252' |
   * | 'windows-1253' | 'cp1253', 'x-cp1253' |
   * | 'windows-1254' | 'cp1254', 'csisolatin5', 'iso-8859-9', 'iso-ir-148', 'iso8859-9', 'iso88599', 'iso_8859-9', 'iso_8859-9:1989', 'l5', 'latin5', 'x-cp1254' |
   * | 'windows-1255' | 'cp1255', 'x-cp1255' |
   * | 'windows-1256' | 'cp1256', 'x-cp1256' |
   * | 'windows-1257' | 'cp1257', 'x-cp1257' |
   * | 'windows-1258' | 'cp1258', 'x-cp1258' |
   * | 'x-mac-cyrillic' | 'x-mac-ukrainian' |
   * | 'gbk' | 'chinese', 'csgb2312', 'csiso58gb231280', 'gb2312', 'gb_2312', 'gb_2312-80', 'iso-ir-58', 'x-gbk'
   * | 'gb18030' | |
   * | 'big5' | 'big5-hkscs', 'cn-big5', 'csbig5', 'x-x-big5' |
   * | 'euc-jp' | 'cseucpkdfmtjapanese', 'x-euc-jp' |
   * | 'iso-2022-jp' | 'csiso2022jp' |
   * | 'shift_jis' | 'csshiftjis', 'ms932', 'ms_kanji', 'shift-jis', 'sjis', 'windows-31j', 'x-sjis' |
   * | 'euc-kr' | 'cseuckr', 'csksc56011987', 'iso-ir-149', 'korean', 'ks_c_5601-1987', 'ks_c_5601-1989', 'ksc5601', 'ksc_5601', 'windows-949' |
   *
   * @example
   * ```javascript
   * const cmd = Rsvim.cmd;
   *
   * const bytes = new Uint8Array([
   *   0xf0, 0x9d, 0x93, 0xbd,
   *   0xf0, 0x9d, 0x93, 0xae,
   *   0xf0, 0x9d, 0x94, 0x81,
   *   0xf0, 0x9d, 0x93, 0xbd
   * ]);
   * if (new TextDecoder().decode(bytes) !== "𝓽𝓮𝔁𝓽") {
   *   cmd.echo("Failed to decode");
   * }
   * ```
   *
   * @see [Node.js - WHATWG supported encodings](https://nodejs.org/api/util.html#whatwg-supported-encodings)
   * @see [encoding_rs - Relationship with Windows Code Pages](https://docs.rs/encoding_rs/latest/encoding_rs/#relationship-with-windows-code-pages)
   * @see [encoding_rs - Supported Encodings](https://docs.rs/encoding_rs/latest/encoding_rs/#statics)
   *
   * @param encoding - Encoding label, converted to a string. Defaults to "utf-8" when omitted or `undefined`.
   * @param {TextDecoder.Options} options - Decode options. The `fatal` and `ignoreBOM` flags are converted to booleans and default to `false`.
   * @throws {@link !TypeError} if the encoding cannot be converted to a string, or with code `ERR_INVALID_ARG_TYPE` if options is not an object.
   * @throws {@link !RangeError} with code `ERR_ENCODING_NOT_SUPPORTED` for an unsupported encoding label.
   */
  constructor(encoding: unknown = "utf-8", options?: TextDecoder.Options) {
    const label = `${encoding}`;
    assert(
      options === undefined ||
        typeof options === "object" ||
        typeof options === "function",
      Object.assign(
        new TypeError(
          `TextDecoder: options must be an object, got ${typeof options}`,
        ),
        {
          code: "ERR_INVALID_ARG_TYPE",
        },
      ),
    );

    // The standard reports the encoding's canonical name, not the label the
    // caller passed: `gb2312` is `gbk` and `utf-16` is `utf-16le`. The name is
    // also a label, so the decoder can be created from it later.
    const encodingName =
      __InternalRsvimGlobalObject.global_encoding_name_from_label(label);
    if (encodingName === undefined) {
      throw Object.assign(
        new RangeError(`TextDecoder: unknown encoding ${label}`),
        {
          code: "ERR_ENCODING_NOT_SUPPORTED",
        },
      );
    }

    this.#encoding = encodingName;
    this.#fatal = Boolean(options?.fatal);
    this.#ignoreBOM = Boolean(options?.ignoreBOM);
  }

  /**
   * Decode a bytes array to string text. The bytes array can be an {@link !ArrayBuffer}, {@link !SharedArrayBuffer}, {@link !TypedArray} or {@link !DataView}.
   *
   * @example
   * ```javascript
   * // Single pass, non-stream
   * const str1 = new TextDecoder().decode(new Uint8Array([1,2,3,4]));
   *
   * // Stream
   * const decoder = new TextDecoder();
   * let str2 = "";
   * str2 += decoder.decode(new Uint8Array([1]), {stream: true});
   * str2 += decoder.decode(new Uint8Array([2,3]), {stream: true});
   * str2 += decoder.decode(new Uint8Array([4]), {stream: true});
   * str2 += decoder.decode(undefined, {stream: false}); // Flush buffer and finish decoding.
   * ```
   *
   * @see {@link !TextDecoder}
   *
   * @param {(ArrayBuffer | SharedArrayBuffer | TypedArray | DataView)} input - (Optional) Bytes array, by default is `new Uint8Array()`.
   * @param {TextDecoder.DecodeOptions} options - Decode options. The `stream` flag is converted to a boolean and defaults to `false`. Set it to `true` when more bytes are expected.
   * @returns {string} Decoded string text.
   * @throws {@link !TypeError} with code `ERR_INVALID_ARG_TYPE` if input is not an {@link !ArrayBuffer}, {@link !SharedArrayBuffer}, {@link !TypedArray} or {@link !DataView}, or options is not an object.
   * @throws {@link !TypeError} with code `ERR_ENCODING_INVALID_ENCODED_DATA` if the data is malformed and `fatal` is set.
   */
  decode(
    input:
      | ArrayBuffer
      | SharedArrayBuffer
      | TypedArray
      | DataView = new Uint8Array(),
    options?: TextDecoder.DecodeOptions,
  ): string {
    assert(
      options === undefined ||
        typeof options === "object" ||
        typeof options === "function",
      Object.assign(
        new TypeError(
          `TextDecoder.decode: options must be an object, got ${typeof options}`,
        ),
        {
          code: "ERR_INVALID_ARG_TYPE",
        },
      ),
    );
    const isView = ArrayBuffer.isView(input);
    // The standard takes `[AllowShared] BufferSource`, so a bare
    // `SharedArrayBuffer` is accepted like an `ArrayBuffer`. Views over either
    // kind of buffer already pass `isView`.
    assert(
      isView ||
        input instanceof ArrayBuffer ||
        input instanceof SharedArrayBuffer,
      Object.assign(
        new TypeError(
          "TextDecoder.decode: input must be ArrayBuffer, SharedArrayBuffer or view",
        ),
        {
          code: "ERR_INVALID_ARG_TYPE",
        },
      ),
    );

    // Both `DataView` and all the typed arrays are views over an `ArrayBuffer`
    // or a `SharedArrayBuffer`.
    // Rust must see the window the view covers, not the whole buffer: build a
    // `Uint8Array` over exactly `[byteOffset, byteOffset + byteLength)`, which
    // shares the memory instead of copying it.
    const bytes = isView
      ? new Uint8Array(input.buffer, input.byteOffset, input.byteLength)
      : new Uint8Array(input);

    const stream = Boolean(options?.stream);

    if (!stream && this.#streamDecoder === null) {
      return __InternalRsvimGlobalObject.global_encoding_decode_single(
        bytes,
        this.#encoding,
        this.#fatal,
        this.#ignoreBOM,
      );
    }

    this.#streamDecoder ??=
      __InternalRsvimGlobalObject.global_encoding_create_stream_decoder(
        this.#encoding,
        this.#ignoreBOM,
      );

    try {
      return __InternalRsvimGlobalObject.global_encoding_decode_stream(
        bytes,
        this.#streamDecoder,
        this.#fatal,
        stream,
      );
    } finally {
      if (!stream) {
        this.#streamDecoder = null;
      }
    }
  }

  /**
   * The canonical name of the encoding used by decoder, e.g. `"utf-8"` or
   * `"gbk"`.
   */
  get encoding(): string {
    return this.#encoding;
  }

  /**
   * Whether throw {@link !TypeError} when decoding error because the data is malformed.
   */
  get fatal(): boolean {
    return this.#fatal;
  }

  /**
   * Whether ignore unicode "Byte-Order-Mark" (BOM) when decoding the data.
   */
  get ignoreBOM(): boolean {
    return this.#ignoreBOM;
  }
}

export namespace TextDecoder {
  /**
   * @see {@link TextDecoder}
   * @inline
   */
  export type Options = { fatal?: boolean; ignoreBOM?: boolean };

  /**
   * @see {@link TextDecoder}
   * @inline
   */
  export type DecodeOptions = { stream?: boolean };
}

// Same as `TextEncoder`: `Object.prototype.toString.call(new TextDecoder())`
// reports `[object TextDecoder]`.
Object.defineProperty(TextDecoder.prototype, Symbol.toStringTag, {
  configurable: true,
  value: "TextDecoder",
});

/**
 * {@link !TypedArray}
 */
export type TypedArray =
  | Int8Array
  | Uint8Array
  | Uint8ClampedArray
  | Int16Array
  | Uint16Array
  | Int32Array
  | Uint32Array
  | Float16Array
  | Float32Array
  | Float64Array
  | BigInt64Array
  | BigUint64Array;

// Timer API {

const TIMEOUT_MAX = Math.pow(2, 31) - 1;

/**
 * Normalize the `delay` argument of {@link setInterval} and {@link setTimeout}.
 *
 * The delay is optional and defaults to `1`. It is truncated to an integer and
 * bounded to `[1, TIMEOUT_MAX]`, because the rust side requires an integer
 * within that range. A `NaN` delay falls back to the lower bound, which matches
 * the web standard behavior: a `NaN` delay is treated as `0`, then clamped up to
 * the minimum.
 *
 * @param {string} api - Name of the caller, used in the error message.
 * @param {number} delay - The delay in milliseconds, or `undefined`.
 * @returns {number} The normalized integer delay.
 * @throws Throws {@link !Error} if delay is neither a number nor undefined.
 */
function _normalizeDelay(api: string, delay?: number): number {
  delay = delay ?? 1;
  assert(isNumber(delay), `${api}: delay must be a number`);

  if (Number.isNaN(delay)) {
    return 1;
  }

  const integer = Math.trunc(delay);
  if (integer < 1) {
    return 1;
  }
  if (integer > TIMEOUT_MAX) {
    return TIMEOUT_MAX;
  }
  return integer;
}

// In javascript side, `nextTimerId` and `activeTimers` maps to the internal
// timeout ID returned from rust `global_create_timer` api. This is mostly for
// being compatible with web api standard, as the standard requires the returned
// value need to be within the range of 1 to 2,147,483,647.
// See: <https://developer.mozilla.org/en-US/docs/Web/API/Window/setTimeout>.
let nextTimerId = 1;
const activeTimers = new Map<number, number>();

/**
 * Cancel a repeated timer previously established by calling {@link setInterval}.
 *
 * @param {number} id - The ID (integer) which identifies the schedule.
 * @throws Throws {@link !Error} if ID is not an integer.
 */
export function clearInterval(id: number): void {
  // Check parameter's type.
  assert(Number.isInteger(id), `clearInterval: ID must be an integer`);

  if (activeTimers.has(id)) {
    __InternalRsvimGlobalObject.global_clear_timer(activeTimers.get(id)!);
    activeTimers.delete(id);
  }
}

/**
 * Set a repeated timer that calls a function, with a fixed time delay between each call.
 *
 * @param {function} callback - A function to be executed every `delay` milliseconds.
 * @param {number} delay - (Optional) The milliseconds that the timer should delay in between execution of the function, by default is `1`. It is truncated to an integer and bounded to the range of `[1, 2147483647]`.
 * @param {...any} args - (Optional) Additional arguments which are passed through to the function.
 * @returns {number} The ID (integer) which identifies the timer created.
 * @throws Throws {@link !Error} if callback is not a function, or delay is neither a number or undefined.
 */
export function setInterval(
  callback: (...args: any[]) => void,
  delay?: number,
  ...args: any[]
): number {
  delay = _normalizeDelay("setInterval", delay);

  // Check if callback is a valid function.
  assert(isFunction(callback), `setInterval: callback must be a function`);

  // Pin down the correct ID value.
  const id = nextTimerId++;

  const timer = __InternalRsvimGlobalObject.global_create_timer(
    () => {
      callback(...args);
    },
    delay,
    true,
  );

  // Update `activeTimers` map.
  activeTimers.set(id, timer);

  return id;
}

/**
 * Cancel a timeout previously established by calling {@link setTimeout}.
 *
 * @param {number} id - The ID (integer) which identifies the timer.
 * @throws Throws {@link !Error} if ID is not an integer.
 */
export function clearTimeout(id: number): void {
  // Check parameter's type.
  assert(Number.isInteger(id), `clearTimeout: ID must be an integer`);

  if (activeTimers.has(id)) {
    __InternalRsvimGlobalObject.global_clear_timer(activeTimers.get(id)!);
    activeTimers.delete(id);
  }
}

/**
 * Set a timer which executes a function or specified piece of code once the timer expires.
 *
 * @param {function} callback - A function to be executed after the timer expires.
 * @param {number} delay - (Optional) The milliseconds that the timer should wait before the function is executed, by default is `1`. It is truncated to an integer and bounded to the range of `[1, 2147483647]`.
 * @param {...any} args - (Optional) Additional arguments which are passed through to the function.
 * @returns {number} The ID (integer) which identifies the timer created.
 * @throws Throws {@link !Error} if callback is not a function, or delay is neither a number or undefined.
 */
export function setTimeout(
  callback: (...args: any[]) => void,
  delay?: number,
  ...args: any[]
): number {
  delay = _normalizeDelay("setTimeout", delay);

  // Check if callback is a valid function.
  assert(isFunction(callback), `setTimeout: callback must be a function`);

  // Pin down the correct ID value.
  const id = nextTimerId++;

  const timer = __InternalRsvimGlobalObject.global_create_timer(
    () => {
      callback(...args);
      activeTimers.delete(id);
    },
    delay,
    false,
  );

  // Update `activeTimers` map.
  activeTimers.set(id, timer);

  return id;
}

// Timer API }

// Misc API {

/**
 * A microtask is a short function which is executed after the function or module which created it exits and
 * only if the JavaScript execution stack is empty, but before returning control to the event loop being used
 * to drive the script's execution environment.
 *
 * @param {function} callback - A function to be executed.
 * @throws Throws {@link !Error} if callback is not a function.
 */
export function queueMicrotask(callback: () => void): void {
  // Note: We wrap `queueMicrotask` and manually emit the exception because
  // v8 doesn't provide any mechanism to handle callback exceptions during
  // the microtask_checkpoint phase.

  // Check if the callback argument is a valid type.
  assert(isFunction(callback), `queueMicrotask: callback must be a function`);

  __InternalRsvimGlobalObject.global_queue_microtask(() => {
    try {
      callback();
    } catch (err) {
      reportError(err);
    }
  });
}

/**
 * Dispatch an uncaught exception. Similar to synchronous version of `setTimeout(() => {throw error;}, 0);`.
 *
 * @param {any} error - Anything to be thrown.
 */
export function reportError(error: any): void {
  __InternalRsvimGlobalObject.global_report_error(error);
}

// Misc API }

((globalThis: any) => {
  globalThis.clearTimeout = clearTimeout;
  globalThis.setTimeout = setTimeout;
  globalThis.clearInterval = clearInterval;
  globalThis.setInterval = setInterval;
  globalThis.queueMicrotask = queueMicrotask;
  globalThis.reportError = reportError;

  globalThis.TextEncoder = TextEncoder;
  globalThis.TextDecoder = TextDecoder;
})(globalThis as unknown as any);

/// Declarations for .d.ts
declare global {
  interface TextEncoder {
    readonly encoding: string;
    encode(input?: string): Uint8Array<ArrayBuffer>;
    encodeInto(src: string, dest: Uint8Array): TextEncoder.EncodeIntoResult;
  }
  var TextEncoder: {
    prototype: TextEncoder;
    new (): TextEncoder;
  };
  interface TextDecoder {
    readonly encoding: string;
    readonly fatal: boolean;
    readonly ignoreBOM: boolean;
    decode(
      input?: ArrayBufferLike | DataView | TypedArray,
      options?: TextDecoder.DecodeOptions,
    ): string;
  }
  var TextDecoder: {
    prototype: TextDecoder;
    new (label?: string, options?: TextDecoder.Options): TextDecoder;
  };
  function clearInterval(id: number): void;
  function setInterval(
    callback: (...args: any[]) => void,
    delay?: number,
    ...args: any[]
  ): number;
  function clearTimeout(id: number): void;
  function setTimeout(
    callback: (...args: any[]) => void,
    delay?: number,
    ...args: any[]
  ): number;
  function queueMicrotask(callback: () => void): void;
  function reportError(error: any): void;
}
