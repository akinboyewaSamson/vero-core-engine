"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const rpc_client_1 = require("./rpc-client");
const nonce_manager_1 = require("./nonce-manager");
const event_propagator_1 = require("./event-propagator");
const rpc = new rpc_client_1.RpcClient((process.env.RPC_URLS || "").split(","));
const nm = new nonce_manager_1.NonceManager(rpc);
const ep = new event_propagator_1.EventPropagator(rpc, process.env.CONTRACT_ID || "DEFAULT");
ep.start();
