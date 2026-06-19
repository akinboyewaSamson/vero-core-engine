export class RpcClient {
  constructor(private urls: string[]) {}
  async call<T>(fn: (rpc: any) => Promise<T>): Promise<T> { return {} as T; }
}
