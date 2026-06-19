import { RpcClient } from "./rpc-client";
export class EventPropagator {
  constructor(private rpc: RpcClient, private contractId: string, cursorOverride?: string) {}
  onEvent(callback: (event: any) => Promise<void>): void {}
  start(): void {}
}
