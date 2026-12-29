/**
 * ---
 * title: events
 * ---
 *
 * Use an {@link EventEmitter} to notify listeners. Use {@link once} to wait
 * for the next event or {@link on} to iterate over events asynchronously.
 *
 * @example
 * ```javascript
 * const events = Rsvim.events;
 * const emitter = new events.EventEmitter();
 * emitter.on("tick", (n) => Rsvim.cmd.echo(n));
 * emitter.once("tick", () => Rsvim.cmd.echo("First tick"));
 * emitter.emit("tick", 1);
 * emitter.emit("tick", 2);
 * ```
 *
 * @packageDocumentation
 */

type DefaultEventMap = [never];
type EventMap<T> = Record<keyof T, any[]> | DefaultEventMap;
/** @inline */
type EventName = string | symbol;
declare const eventMap: unique symbol;
type Args<T, K extends EventName> = T extends DefaultEventMap
  ? any[]
  : K extends keyof T
    ? T[K] extends any[]
      ? T[K]
      : never
    : any[];
type Listener<This = any, A extends any[] = any[]> = (
  this: This,
  ...args: A
) => unknown;
/** @inline */
type WrappedListener = Listener & { listener?: Listener };

interface Subscription<A extends any[]> {
  readonly closed: boolean;
  add(name: EventName, listener: Listener): void;
  close(): void;
  readonly length: number;
  receive(
    args: A,
  ): PromiseWithResolvers<IteratorResult<A>> | number | undefined;
  shift(): A | undefined;
  wait(read: PromiseWithResolvers<IteratorResult<A>>): void;
  reader(): PromiseWithResolvers<IteratorResult<A>> | undefined;
}

declare const __InternalRsvimGlobalObject: {
  events_create(owner: object): object;
  events_add(
    handle: object,
    name: EventName,
    listener: Listener,
    prepend: boolean,
  ): void;
  events_emit(handle: object, name: EventName, args: any[]): boolean;
  events_remove(handle: object, name: EventName, listener: Listener): void;
  events_has_removal_hook(handle: object): boolean;
  events_clear(handle: object, name?: EventName): void;
  events_list(handle: object, name: EventName): WrappedListener[];
  events_names(handle: object): EventName[];
  events_subscribe<A extends any[]>(emitter: object): Subscription<A>;
};

function invalidType(name: string, expected: string, actual: unknown) {
  const received = actual == null ? String(actual) : "type " + typeof actual;
  const kind = name.includes(".") ? "property" : "argument";
  return Object.assign(
    new TypeError(
      `The "${name}" ${kind} must be ${expected}. Received ${received}`,
    ),
    { code: "ERR_INVALID_ARG_TYPE" },
  );
}

function validateListener(listener: Listener) {
  if (typeof listener !== "function") {
    throw invalidType("listener", "of type function", listener);
  }
}

function unhandledError(value: unknown) {
  if (value instanceof Error) return value;
  let message = "Unhandled error.";
  if (value !== undefined) {
    try {
      const description =
        typeof value === "string" ? `'${value}'` : String(value);
      message += ` (${description})`;
    } catch {
      // A payload can have no prototype or a throwing toString().
    }
  }
  return Object.assign(new Error(message), {
    code: "ERR_UNHANDLED_ERROR",
    context: value,
  });
}

/**
 * The constructor takes no arguments. Each instance starts with its own
 * empty set of listeners.
 *
 * `emitter.on(name, listener)` registers a callback for every occurrence.
 * `emitter.once(name, listener)` removes the callback before its first call.
 * Both methods return the emitter. Use `emitter.off(name, listener)` to
 * remove the most recent registration of a callback.
 *
 * `emitter.emit(name, ...args)` calls listeners synchronously in registration
 * order. Ordinary functions receive the emitter as `this`. Emitting `"error"`
 * without a listener throws the error.
 *
 * @typeParam T - An optional map from event names to tuples of argument types.
 * Use `[]` for an event that takes no arguments. Omit `T` to create an emitter
 * without declaring event types.
 *
 * @example
 * Define a TypeScript subclass with two events. `match` takes a line number
 * and the matching text. `done` takes no arguments.
 *
 * ```typescript
 * type SearchEvents = {
 *   match: [line: number, text: string];
 *   done: [];
 * };
 *
 * class Search extends Rsvim.events.EventEmitter<SearchEvents> {}
 * const search = new Search();
 * search.on("match", (line, text) => Rsvim.cmd.echo(line + " " + text));
 * search.once("done", () => Rsvim.cmd.echo("Search complete"));
 * search.emit("match", 1, "example");
 * search.emit("done");
 * ```
 */
export class EventEmitter<T extends EventMap<T> = DefaultEventMap> {
  static once = once;
  static on = on;

  readonly #handle = __InternalRsvimGlobalObject.events_create(this);

  addListener<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ): this {
    validateListener(listener);
    __InternalRsvimGlobalObject.events_add(this.#handle, name, listener, false);
    return this;
  }

  prependListener<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ): this {
    validateListener(listener);
    __InternalRsvimGlobalObject.events_add(this.#handle, name, listener, true);
    return this;
  }

  once<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ): this {
    this.on(name, this.#wrapOnce(name, listener));
    return this;
  }

  prependOnceListener<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ): this {
    this.prependListener(name, this.#wrapOnce(name, listener));
    return this;
  }

  #wrapOnce<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ) {
    validateListener(listener);
    let fired = false;
    const wrapper = (...args: Args<T, K>) => {
      if (fired) return;
      fired = true;
      this.removeListener(name, wrapper);
      return Reflect.apply(listener, this, args);
    };
    wrapper.listener = listener;
    return wrapper;
  }

  emit<K extends EventName>(name: K, ...args: Args<T, K>): boolean {
    const handled = __InternalRsvimGlobalObject.events_emit(
      this.#handle,
      name,
      args,
    );
    if (!handled && name === "error") throw unhandledError(args[0]);
    return handled;
  }

  removeListener<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ): this {
    validateListener(listener);
    __InternalRsvimGlobalObject.events_remove(this.#handle, name, listener);
    return this;
  }

  removeAllListeners(...args: [] | [name: EventName]): this {
    const observed = __InternalRsvimGlobalObject.events_has_removal_hook(
      this.#handle,
    );
    if (args.length === 0) {
      if (observed) {
        for (const key of this.eventNames()) {
          if (key !== "removeListener") this.removeAllListeners(key);
        }
        this.removeAllListeners("removeListener");
      }
      // Discard any listeners registered during removal notifications.
      __InternalRsvimGlobalObject.events_clear(this.#handle);
      return this;
    }
    const [name] = args;
    if (observed) {
      const emitter: EventEmitter<any> = this;
      for (const listener of this.rawListeners(name).reverse()) {
        emitter.removeListener(name, listener);
      }
    } else {
      __InternalRsvimGlobalObject.events_clear(this.#handle, name);
    }
    return this;
  }

  eventNames(): EventName[] {
    return __InternalRsvimGlobalObject.events_names(this.#handle);
  }

  rawListeners(name: EventName): WrappedListener[] {
    return __InternalRsvimGlobalObject.events_list(this.#handle, name);
  }

  listeners(name: EventName): Listener[] {
    return this.rawListeners(name).map((fn) => fn.listener ?? fn);
  }
}

export interface EventEmitter<T extends EventMap<T> = DefaultEventMap> {
  // Keep the map inferable from subclasses passed to the async helpers.
  /** @hidden */
  readonly [eventMap]?: T;
  on<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
  off<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
}
EventEmitter.prototype.on = EventEmitter.prototype.addListener;
EventEmitter.prototype.off = EventEmitter.prototype.removeListener;

function subscribe<A extends any[]>(emitter: EventEmitter<any>) {
  if (
    typeof emitter?.on !== "function" ||
    typeof emitter.removeListener !== "function"
  ) {
    throw invalidType("emitter", "an instance of EventEmitter", emitter);
  }
  return __InternalRsvimGlobalObject.events_subscribe<A>(emitter);
}

/**
 * Wait for the next event and resolve with its arguments as an array.
 * When waiting for any other event, an earlier `"error"` rejects the promise.
 * Also available as `EventEmitter.once`.
 *
 * @example
 * ```javascript
 * const bus = new Rsvim.events.EventEmitter();
 * const ready = Rsvim.events.once(bus, "ready");
 * bus.emit("ready", "loaded");
 * const [message] = await ready;
 * ```
 */
export function once<T extends EventMap<T>, K extends EventName>(
  emitter: EventEmitter<T>,
  name: K,
): Promise<Args<T, K>> {
  return new Promise((resolve, reject) => {
    const group = subscribe<Args<T, K>>(emitter);
    function finish(settle: () => void) {
      if (group.closed) return;
      try {
        group.close();
      } catch (error) {
        reject(error);
        return;
      }
      settle();
    }
    group.add(name, (...args: Args<T, K>) => finish(() => resolve(args)));
    if (name !== "error") {
      group.add("error", (error) => finish(() => reject(error)));
    }
  });
}

/** @inline */
type OnOptions = {
  close?: EventName[];
  highWaterMark?: number;
  lowWaterMark?: number;
};

function watermark(name: string, value: number) {
  if (typeof value !== "number")
    throw invalidType(name, "of type number", value);
  if (!Number.isSafeInteger(value) || value < 1) {
    throw Object.assign(
      new RangeError(name + " must be a positive safe integer"),
      {
        code: "ERR_OUT_OF_RANGE",
      },
    );
  }
  return value;
}

/**
 * Iterate over event argument arrays in emission order. Breaking out of the
 * loop removes the iterator's listeners. An `"error"` event ends iteration
 * with an error unless it is the event being read.
 * Also available as `EventEmitter.on`.
 *
 * @param options - `close` lists events that end iteration. A source with
 * `pause()` and `resume()` pauses when the backlog exceeds `highWaterMark`
 * and resumes when it falls below `lowWaterMark`.
 *
 * @example
 * ```javascript
 * const bus = new Rsvim.events.EventEmitter();
 * const ticks = Rsvim.events.on(bus, "tick", { close: ["end"] });
 * bus.emit("tick", 1);
 * bus.emit("end");
 * for await (const [n] of ticks) Rsvim.cmd.echo(n);
 * ```
 */
export function on<T extends EventMap<T>, K extends EventName>(
  emitter: EventEmitter<T> & { pause?(): void; resume?(): void },
  name: K,
  options: OnOptions = {},
): AsyncIterableIterator<Args<T, K>> {
  if (!options || typeof options !== "object" || Array.isArray(options)) {
    throw invalidType("options", "of type object", options);
  }
  const legacy = options as { highWatermark?: number; lowWatermark?: number };
  const high = watermark(
    "options.highWaterMark",
    options.highWaterMark ?? legacy.highWatermark ?? Number.MAX_SAFE_INTEGER,
  );
  const low = watermark(
    "options.lowWaterMark",
    options.lowWaterMark ?? legacy.lowWatermark ?? 1,
  );
  const closeEvents = options.close ?? [];
  if (!Array.isArray(closeEvents)) {
    throw invalidType("options.close", "an array of event names", closeEvents);
  }
  const close = [...closeEvents];
  for (const key of close) {
    if (typeof key !== "string" && typeof key !== "symbol") {
      throw invalidType("options.close", "an array of event names", close);
    }
  }
  if (
    high < Number.MAX_SAFE_INTEGER &&
    (typeof emitter?.pause !== "function" ||
      typeof emitter.resume !== "function")
  ) {
    throw invalidType(
      "emitter",
      "an emitter with pause() and resume()",
      emitter,
    );
  }

  type Result = IteratorResult<Args<T, K>>;
  const done: Result = { done: true, value: undefined };
  const group = subscribe<Args<T, K>>(emitter);
  let paused = false;
  let failure: { error: unknown } | undefined;

  function finish() {
    if (group.closed) return;
    let cleanup: { error: unknown } | undefined;
    try {
      group.close();
    } catch (error) {
      cleanup = { error };
    }
    let read;
    while ((read = group.reader())) read.resolve(done);
    if (paused) {
      paused = false;
      try {
        emitter.resume!();
      } catch (error) {
        cleanup ??= { error };
      }
    }
    if (cleanup && !failure) throw cleanup.error;
  }

  function fail(error: unknown) {
    if (group.closed) return;
    const read = group.reader();
    if (read) read.reject(error);
    else failure = { error };
    finish();
  }

  group.add(name, (...args: Args<T, K>) => {
    const result = group.receive(args);
    if (result === undefined) return;
    if (typeof result !== "number") {
      result.resolve({ done: false, value: args });
      return;
    }
    if (!paused && result > high) {
      paused = true;
      try {
        emitter.pause!();
      } catch (error) {
        fail(error);
      }
    }
  });
  if (name !== "error") group.add("error", fail);
  for (const key of close) group.add(key, finish);

  return {
    async next(): Promise<Result> {
      const value = group.shift();
      if (value) {
        if (paused && group.length < low) {
          paused = false;
          try {
            emitter.resume!();
          } catch (error) {
            // Deliver the item already read before reporting a producer error.
            paused = true;
            fail(error);
          }
        }
        return { done: false, value };
      }
      if (failure) {
        const { error } = failure;
        failure = undefined;
        throw error;
      }
      if (group.closed) return done;
      const read = Promise.withResolvers<Result>();
      group.wait(read);
      return read.promise;
    },
    async return() {
      finish();
      return done;
    },
    throw(error: unknown) {
      if (!(error instanceof Error)) {
        throw invalidType(
          "EventEmitter.AsyncIterator",
          "an instance of Error",
          error,
        );
      }
      fail(error);
      return Promise.resolve(done);
    },
    [Symbol.asyncIterator]() {
      return this;
    },
  };
}
