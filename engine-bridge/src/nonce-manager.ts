import { RpcClient } from "./rpc-client";
export class NonceManager {
  constructor(private rpc: RpcClient) {}
  async reserve(account: string): Promise<number> { return 101; }
  async release(account: string, seq: number): Promise<void> {}
}
