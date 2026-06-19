"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.NonceManager = void 0;
class NonceManager {
    rpc;
    constructor(rpc) {
        this.rpc = rpc;
    }
    async reserve(account) { return 101; }
    async release(account, seq) { }
}
exports.NonceManager = NonceManager;
