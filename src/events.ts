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
const emitting = Symbol("emitting");
type ListenerList = WrappedListener[] & { [emitting]?: number };
type ListenerStore = Record<
  EventName,
  WrappedListener | ListenerList | undefined
>;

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

// A nested emit sees writes immediately. Active calls finish on the old list.
function writableList(
  events: ListenerStore,
  name: EventName,
  list: ListenerList,
) {
  if (!list[emitting]) return list;
  const copy = list.slice();
  events[name] = copy;
  return copy;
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

  /** @hidden */
  private _events: ListenerStore = Object.create(null);
  /** @hidden */
  private _eventsCount = 0;

  addListener<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ): this {
    return this.#add(name, listener, false);
  }

  prependListener<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ): this {
    return this.#add(name, listener, true);
  }

  #add(name: EventName, listener: WrappedListener, prepend: boolean): this {
    validateListener(listener);
    if (this._events.newListener !== undefined) {
      const emitter: EventEmitter<any> = this;
      emitter.emit("newListener", name, listener.listener ?? listener);
    }

    // A newListener hook can register or remove listeners for this name.
    const current = this._events[name];
    if (current === undefined) {
      this._events[name] = listener;
      this._eventsCount++;
    } else if (typeof current === "function") {
      this._events[name] = prepend ? [listener, current] : [current, listener];
    } else {
      const list = writableList(this._events, name, current);
      if (prepend) list.unshift(listener);
      else list.push(listener);
    }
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
    const current = this._events?.[name as EventName];
    if (current === undefined) {
      if (name === "error") throw unhandledError(args[0]);
      return false;
    }
    if (typeof current === "function") {
      Reflect.apply(current, this, args);
    } else {
      current[emitting] = (current[emitting] ?? 0) + 1;
      try {
        for (const listener of current) Reflect.apply(listener, this, args);
      } finally {
        current[emitting]--;
      }
    }
    return true;
  }

  removeListener<K extends EventName>(
    name: K,
    listener: Listener<this, Args<T, K>>,
  ): this {
    validateListener(listener);
    const current = this._events?.[name];
    if (current === undefined) return this;
    const matches = (fn: WrappedListener) =>
      fn === listener || fn.listener === listener;
    let removed: WrappedListener;
    if (typeof current === "function") {
      if (!matches(current)) return this;
      removed = current;
      delete this._events[name];
      this._eventsCount--;
    } else {
      const index = current.findLastIndex(matches);
      if (index < 0) return this;
      const list = writableList(this._events, name, current);
      [removed] = list.splice(index, 1);
      if (list.length === 1) this._events[name] = list[0];
    }
    if (this._events.removeListener !== undefined) {
      const emitter: EventEmitter<any> = this;
      emitter.emit("removeListener", name, removed.listener ?? removed);
    }
    return this;
  }

  removeAllListeners(...args: [] | [name: EventName]): this {
    if (!this._events) return this;
    if (args.length === 0) {
      if (this._events.removeListener !== undefined) {
        for (const key of this.eventNames()) {
          if (key !== "removeListener") this.removeAllListeners(key);
        }
        this.removeAllListeners("removeListener");
      }
      this._events = Object.create(null);
      this._eventsCount = 0;
      return this;
    }
    const [name] = args;
    if (this._events.removeListener !== undefined) {
      const emitter: EventEmitter<any> = this;
      for (const listener of this.rawListeners(name).reverse()) {
        emitter.removeListener(name, listener);
      }
    } else if (this._events[name] !== undefined) {
      delete this._events[name];
      this._eventsCount--;
    }
    return this;
  }

  eventNames(): EventName[] {
    return this._eventsCount ? Reflect.ownKeys(this._events) : [];
  }

  rawListeners(name: EventName): WrappedListener[] {
    const current = this._events?.[name];
    if (current === undefined) return [];
    return typeof current === "function" ? [current] : current.slice();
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

// Both async helpers own a group of listeners. A newListener hook may finish
// the operation or throw before the current registration reaches the store.
function subscriptions(emitter: EventEmitter<any>) {
  if (
    typeof emitter?.on !== "function" ||
    typeof emitter.removeListener !== "function"
  ) {
    throw invalidType("emitter", "an instance of EventEmitter", emitter);
  }
  const added: [EventName, Listener][] = [];
  let closed = false;

  function close() {
    if (closed) return;
    closed = true;
    let failure: { error: unknown } | undefined;
    while (added.length) {
      const [name, listener] = added.pop()!;
      try {
        emitter.removeListener(name, listener);
      } catch (error) {
        failure ??= { error };
      }
    }
    return failure;
  }

  function add(name: EventName, listener: Listener) {
    if (closed) return;
    // Detach error handlers first so removal hooks cannot lose an error.
    if (name === "error") added.push([name, listener]);
    else added.unshift([name, listener]);
    try {
      emitter.on(name, listener);
    } catch (error) {
      close();
      throw error;
    }
    if (closed) emitter.removeListener(name, listener);
  }

  return {
    add,
    close,
    get closed() {
      return closed;
    },
  };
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
    const group = subscriptions(emitter);
    function finish(settle: () => void) {
      if (group.closed) return;
      const failure = group.close();
      if (failure) reject(failure.error);
      else settle();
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

// Avoid shifting the entire backlog for each event or pending read.
class Queue<T> {
  private items: (T | undefined)[] = [];
  private head = 0;

  get length() {
    return this.items.length - this.head;
  }

  push(item: T) {
    this.items.push(item);
  }

  shift() {
    if (!this.length) return undefined;
    const item = this.items[this.head];
    this.items[this.head++] = undefined;
    if (this.head >= this.length) {
      this.items = this.items.slice(this.head);
      this.head = 0;
    }
    return item;
  }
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
  const buffered = new Queue<Args<T, K>>();
  const pending = new Queue<PromiseWithResolvers<Result>>();
  const group = subscriptions(emitter);
  let paused = false;
  let failure: { error: unknown } | undefined;

  function finish() {
    if (group.closed) return;
    let cleanup = group.close();
    while (pending.length) pending.shift()!.resolve(done);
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
    const read = pending.shift();
    if (read) read.reject(error);
    else failure = { error };
    finish();
  }

  group.add(name, (...args: Args<T, K>) => {
    if (group.closed) return;
    const read = pending.shift();
    if (read) {
      read.resolve({ done: false, value: args });
      return;
    }
    buffered.push(args);
    if (!paused && buffered.length > high) {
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
      const value = buffered.shift();
      if (value) {
        if (paused && buffered.length < low) {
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
      pending.push(read);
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
