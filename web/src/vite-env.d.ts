/// <reference types="vite/client" />

declare module "./pkg/ice_game.js" {
  export default function init(input?: RequestInfo | URL | Response | BufferSource | WebAssembly.Module): Promise<unknown>;

  export class JsGame {
    constructor();
    start(): string;
    command(input: string): string;
    ended(): boolean;
    free(): void;
  }
}
