import { buf as RsvimBuf } from "./buf.js";
import { cmd as RsvimCmd } from "./cmd.js";
import { fs as RsvimFs } from "./fs.js";
import { opt as RsvimOpt } from "./opt.js";
import { process as RsvimProcess } from "./process.js";
import { syn as RsvimSyn } from "./syn.js";
export declare namespace Rsvim {
    export import buf = RsvimBuf;
    export import cmd = RsvimCmd;
    export import fs = RsvimFs;
    export import opt = RsvimOpt;
    export import process = RsvimProcess;
    export import syn = RsvimSyn;
}
type RsvimNamespaceType = typeof Rsvim;
declare global {
    var Rsvim: RsvimNamespaceType;
}
export {};
