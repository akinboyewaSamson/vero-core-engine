import { RpcClient } from "./rpc-client";
import { NonceManager } from "./nonce-manager";
import { EventPropagator } from "./event-propagator";

const rpc = new RpcClient((process.env.RPC_URLS || "").split(","));
const nm = new NonceManager(rpc);
const ep = new EventPropagator(rpc, process.env.CONTRACT_ID || "DEFAULT");
ep.start();
