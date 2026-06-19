import { RpcClient } from "./rpc-client";

export class EventPropagator {
  private currentCursor: string;
  constructor(private rpc: RpcClient, private contractId: string, cursorOverride?: string) {
    this.currentCursor = cursorOverride || "0";
  }
  onEvent(callback: (event: any) => Promise<void>): void {
    console.log(`Registered event listener for contract: ${this.contractId}`);
  }
  start(): void {
    console.log(`Streaming events starting from cursor: ${this.currentCursor}`);
  }
  getCursor(): string {
    return this.currentCursor;
  }
}
