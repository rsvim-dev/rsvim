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
export { EventEmitter } from "./_event_emitter.js";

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
export { once } from "./_event_emitter.js";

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
export { on } from "./_event_emitter.js";
