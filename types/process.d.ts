export declare class Command {
    #private;
    constructor(execPath: string, options?: CommandOptions);
    get execPath(): string;
    get options(): CommandOptions;
    spawn(): ChildProcess;
}
export declare class ChildProcess {
    #private;
    constructor(execPath: string, options: CommandOptions, rid: number, stdinRid: number | null | undefined, stdoutRid: number | null | undefined, stderrRid: number | null | undefined);
    get execPath(): string;
    get options(): CommandOptions;
    get stdout(): ChildProcessReadableStream | null | undefined;
    get stderr(): ChildProcessReadableStream | null | undefined;
    get isDisposed(): boolean;
    [Symbol.asyncDispose](): Promise<void>;
    wait(): Promise<ChildProcessExitStatus>;
    get exitStatus(): ChildProcessExitStatus | null | undefined;
}
export declare class ChildProcessReadableStream {
    #private;
    constructor(rid: number);
    text(): Promise<string>;
}
export type CommandOptions = {
    args?: string[];
    cwd?: string;
    clearEnv?: boolean;
    detached?: boolean;
    env?: Record<string, string | undefined | null>;
    stdin?: "piped" | "inherit" | "null";
    stdout?: "piped" | "inherit" | "null";
    stderr?: "piped" | "inherit" | "null";
};
export type ChildProcessExitStatus = {
    success: boolean;
    exit?: number;
    signal?: number;
};
export declare function exit(exitCode?: number): void;
