export declare function create(name: string, callback: CommandCallback, attributes?: CommandAttributes, options?: CommandOptions): CommandDefinition | undefined;
export declare function echo(message: any): void;
export declare function list(): string[];
export declare function get(name: string): CommandDefinition | undefined;
export declare function remove(name: string): CommandDefinition | undefined;
export type CommandAttributes = {
    bang?: boolean;
    nargs?: "0" | "1" | "*" | "+" | "?";
};
export type CommandOptions = {
    force?: boolean;
    alias?: string;
};
export type CommandCallback = (ctx: CommandContext) => void | Promise<void>;
export type CommandDefinition = {
    name: string;
    callback: CommandCallback;
    attributes: CommandAttributes;
    options: CommandOptions;
};
export type CommandContext = {
    bang: boolean;
    args: string[];
    currentBufferId: number;
    currentWindowId: number;
};
