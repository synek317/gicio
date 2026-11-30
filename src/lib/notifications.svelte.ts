import type { AppError } from './app-error';

export type NoticeKind = 'info' | 'error';

/** A message for the user. It pops up in the corner for a few seconds (`popup`), then stays in the
 *  notification list behind the status bar icon until dismissed. A failed step that can run again
 *  carries `retry`; a failure carries its `error`, whose details the notice can show. A popup the
 *  user looks into (`pinned`) stays until dismissed. */
export interface Notice { id: number; text: string; kind: NoticeKind; popup: boolean; pinned?: boolean; retry?: () => void; error?: AppError }

const POPUP_MS: Record<NoticeKind, number> = { info: 4000, error: 8000 };

class Notifications {
  list = $state<Notice[]>([]);
  open = $state(false);

  push(text: string, kind: NoticeKind = 'info', ms?: number, retry?: () => void, error?: AppError) {
    const id = Date.now() + Math.random();
    this.list = [...this.list, { id, text, kind, popup: true, retry, error }];
    setTimeout(() => this.hidePopup(id), ms ?? POPUP_MS[kind]);
  }

  hidePopup(id: number) {
    this.list = this.list.map((n) => (n.id === id && !n.pinned ? { ...n, popup: false } : n));
  }

  /** Keeps a popup up while the user reads it. */
  pin(id: number) {
    this.list = this.list.map((n) => (n.id === id ? { ...n, pinned: true } : n));
  }

  dismiss(id: number) {
    this.list = this.list.filter((n) => n.id !== id);
    if (!this.list.length) this.open = false;
  }

  dismissAll() {
    this.list = [];
    this.open = false;
  }
}

export const notifications = new Notifications();
