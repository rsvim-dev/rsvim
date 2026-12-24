type DefaultEventMap = [never];
type EventMap<T> = Record<keyof T, any[]> | DefaultEventMap;
export declare class EventEmitter<T extends EventMap<T> = DefaultEventMap> {
    #private;
}
export {};
