import { RpcClient } from "./rpc-client";
import { NonceManager } from "./nonce-manager";
import { EventPropagator } from "./event-propagator";

const RPC_URLS = (process.env.RPC_URLS || "").split(",");
const CONTRACT_ID = process.env.CONTRACT_ID || "DEFAULT_CONTRACT_ID";

const rpc = new RpcClient(RPC_URLS);
const nm = new NonceManager(rpc);
const ep = new EventPropagator(rpc, CONTRACT_ID);

ep.onEvent(async (event) => {
  console.log("Processing EngineEvent payload pipeline...", event);
});

ep.start();
