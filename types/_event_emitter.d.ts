type DefaultEventMap = [never];
type EventMap<T> = Record<keyof T, any[]> | DefaultEventMap;
type EventName = string | symbol;
declare const eventMap: unique symbol;
type Args<T, K extends EventName> = T extends DefaultEventMap ? any[] : K extends keyof T ? T[K] extends any[] ? T[K] : never : any[];
type Listener<This = any, A extends any[] = any[]> = (this: This, ...args: A) => unknown;
type WrappedListener = Listener & {
    listener?: Listener;
};
export declare class EventEmitter<T extends EventMap<T> = DefaultEventMap> {
    #private;
    static once: typeof once;
    static on: typeof on;
    private _events;
    private _eventsCount;
    addListener<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
    prependListener<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
    once<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
    prependOnceListener<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
    emit<K extends EventName>(name: K, ...args: Args<T, K>): boolean;
    removeListener<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
    removeAllListeners(...args: [] | [name: EventName]): this;
    eventNames(): EventName[];
    rawListeners(name: EventName): WrappedListener[];
    listeners(name: EventName): Listener[];
}
export interface EventEmitter<T extends EventMap<T> = DefaultEventMap> {
    readonly [eventMap]?: T;
    on<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
    off<K extends EventName>(name: K, listener: Listener<this, Args<T, K>>): this;
}
export declare function once<T extends EventMap<T>, K extends EventName>(emitter: EventEmitter<T>, name: K): Promise<Args<T, K>>;
type OnOptions = {
    close?: EventName[];
    highWaterMark?: number;
    lowWaterMark?: number;
};
export declare function on<T extends EventMap<T>, K extends EventName>(emitter: EventEmitter<T> & {
    pause?(): void;
    resume?(): void;
}, name: K, options?: OnOptions): AsyncIterableIterator<Args<T, K>>;
export {};
