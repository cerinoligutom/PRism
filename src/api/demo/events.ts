import type { BackendEvents } from "../backend";

function subscribe<T>(bucket: Set<(payload: T) => void>, handler: (payload: T) => void): () => void {
  bucket.add(handler);
  return () => {
    bucket.delete(handler);
  };
}

export class DemoEvents {
  private readonly inbox = new Set<(payload: BackendEvents["inbox-changed"]) => void>();
  private readonly sync = new Set<(payload: BackendEvents["sync-changed"]) => void>();
  private readonly history = new Set<(payload: BackendEvents["history-changed"]) => void>();
  private readonly open = new Set<(payload: BackendEvents["open-pull-request"]) => void>();
  private readonly update = new Set<(payload: BackendEvents["update-available"]) => void>();

  on<Name extends keyof BackendEvents>(
    name: Name,
    handler: (payload: BackendEvents[Name]) => void,
  ): () => void;
  on(name: keyof BackendEvents, handler: (payload: unknown) => void): () => void {
    switch (name) {
      case "inbox-changed":
        return subscribe(this.inbox, (payload) => handler(payload));
      case "sync-changed":
        return subscribe(this.sync, (payload) => handler(payload));
      case "history-changed":
        return subscribe(this.history, (payload) => handler(payload));
      case "open-pull-request":
        return subscribe(this.open, (payload) => handler(payload));
      case "update-available":
        return subscribe(this.update, (payload) => handler(payload));
    }
  }

  emitInbox(revision: number): void {
    for (const handler of this.inbox) handler({ revision });
  }

  emitSync(statuses: BackendEvents["sync-changed"]): void {
    for (const handler of this.sync) handler(statuses);
  }

  emitHistory(statuses: BackendEvents["history-changed"]): void {
    for (const handler of this.history) handler(statuses);
  }

  emitOpen(payload: BackendEvents["open-pull-request"]): void {
    for (const handler of this.open) handler(payload);
  }

  emitUpdate(payload: BackendEvents["update-available"]): void {
    for (const handler of this.update) handler(payload);
  }
}
