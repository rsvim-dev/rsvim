import * as RsvimBuf from "./buf.js";
import * as RsvimCmd from "./cmd.js";
import * as RsvimFs from "./fs.js";
import * as RsvimOpt from "./opt.js";
import * as RsvimPs from "./ps.js";
import * as RsvimSyn from "./syn.js";
export declare namespace Rsvim {
    export import buf = RsvimBuf;
    export import cmd = RsvimCmd;
    export import fs = RsvimFs;
    export import opt = RsvimOpt;
    export import ps = RsvimPs;
    export import syn = RsvimSyn;
}
type RsvimNamespaceType = typeof Rsvim;
declare global {
    var Rsvim: RsvimNamespaceType;
}
export {};
