/**
 * ---
 * title: events
 * ---
 *
 * Use `Rsvim.events` to create an {@link EventEmitter} for your plugin.
 *
 * @example
 * ```javascript
 * const events = Rsvim.events;
 * const emitter = new events.EventEmitter();
 * ```
 *
 * @packageDocumentation
 */

/** @hidden */
type DefaultEventMap = [never];

/** @hidden */
type EventMap<T> = Record<keyof T, any[]> | DefaultEventMap;

declare const __InternalRsvimGlobalObject: {
  events_create(owner: object): object;
};

/**
 * The constructor takes no arguments. Each instance starts with its own
 * empty set of listeners.
 *
 * :::note
 * You can create and extend emitters. Methods for registering listeners and
 * emitting events are not yet available.
 * :::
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
 * ```
 */
export class EventEmitter<T extends EventMap<T> = DefaultEventMap> {
  /** @hidden */
  readonly #handle = __InternalRsvimGlobalObject.events_create(this);
}
