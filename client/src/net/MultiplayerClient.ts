import type { ClientWsMessage, ServerWsMessage } from '@starfront/shared';

export class MultiplayerClient {
  private ws: WebSocket | null = null;
  private url = '';
  private joinMsg: ClientWsMessage | null = null;
  private onMessage: (msg: ServerWsMessage) => void;
  private onStatus: (connected: boolean, label: string) => void;
  private manualClose = false;
  private reconnectTimer: number | null = null;

  constructor(
    onMessage: (msg: ServerWsMessage) => void,
    onStatus: (connected: boolean, label: string) => void
  ) {
    this.onMessage = onMessage;
    this.onStatus = onStatus;
  }

  public get connected(): boolean {
    return this.ws?.readyState === WebSocket.OPEN;
  }

  public connect(wsUrl: string, joinMsg: Extract<ClientWsMessage, { type: 'join' }>): void {
    this.disconnect();
    this.manualClose = false;
    this.url = wsUrl;
    this.joinMsg = joinMsg;
    this.openSocket();
  }

  private openSocket(): void {
    if (this.manualClose || !this.url) return;
    try {
      const ws = new WebSocket(this.url);
      this.ws = ws;
      this.onStatus(false, 'Connecting...');

      ws.addEventListener('open', () => {
        this.onStatus(true, 'Online');
        if (this.joinMsg) ws.send(JSON.stringify(this.joinMsg));
      });

      ws.addEventListener('message', (ev) => {
        try {
          const msg = JSON.parse(String(ev.data)) as ServerWsMessage;
          this.onMessage(msg);
        } catch {
          // ignore malformed frame
        }
      });

      ws.addEventListener('close', () => {
        this.onStatus(false, this.manualClose ? 'Offline' : 'Reconnecting...');
        if (!this.manualClose) {
          this.reconnectTimer = window.setTimeout(() => this.openSocket(), 4000);
        }
      });

      ws.addEventListener('error', () => {
        this.onStatus(false, 'Offline');
      });
    } catch {
      this.onStatus(false, 'Offline');
    }
  }

  public send(msg: ClientWsMessage): void {
    if (this.ws?.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify(msg));
    }
  }

  public disconnect(): void {
    this.manualClose = true;
    if (this.reconnectTimer !== null) {
      clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.onStatus(false, 'Offline');
  }
}
