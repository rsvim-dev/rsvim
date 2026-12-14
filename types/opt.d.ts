export declare namespace opt {
    type FileEncodingOption = "utf-8";
    type FileFormatOption = "dos" | "unix" | "mac";
    function getExpandTab(): boolean;
    function setExpandTab(value: boolean): void;
    function getFileEncoding(): opt.FileEncodingOption;
    function setFileEncoding(value: opt.FileEncodingOption): void;
    function getFileFormat(): opt.FileFormatOption;
    function setFileFormat(value: opt.FileFormatOption): void;
    function getFixEndOfLine(): boolean;
    function setFixEndOfLine(value: boolean): void;
    function getLineBreak(): boolean;
    function setLineBreak(value: boolean): void;
    function getShiftWidth(): number;
    function setShiftWidth(value: number): void;
    function getSyntaxParserLibPath(): string;
    function setSyntaxParserLibPath(value: string): void;
    function getTabStop(): number;
    function setTabStop(value: number): void;
    function getWrap(): boolean;
    function setWrap(value: boolean): void;
}
