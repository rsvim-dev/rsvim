export declare function loadParser(options: LoadParserOptions): Promise<string[]>;
export declare function loadParserSync(options: LoadParserOptions): string[];
export declare function listParsers(): string[];
export declare function getParserMetadata(name: string): ParserMetadata | undefined;
export type LoadParserOptions = {
    grammarPath: string;
};
export type ParserMetadata = {
    name: string;
    camelcase: string;
    scope: string;
    path: string;
    fileTypes: string[];
    highlightsPath?: string;
    highlightsQuery?: string;
    tagsPath?: string;
    tagsQuery?: string;
    injectionsPath?: string;
    injectionsQuery?: string;
    injectionRegex?: string;
};
