"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.EventPropagator = void 0;
class EventPropagator {
    rpc;
    contractId;
    constructor(rpc, contractId, cursorOverride) {
        this.rpc = rpc;
        this.contractId = contractId;
    }
    onEvent(callback) { }
    start() { }
}
exports.EventPropagator = EventPropagator;
