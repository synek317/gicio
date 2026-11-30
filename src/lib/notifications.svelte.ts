export type NoticeKind = 'info' | 'error';

/** A message for the user. It pops up in the corner for a few seconds (`popup`), then stays in the
 *  notification list behind the status bar icon until dismissed. A failed step that can run again
 *  carries `retry`. */
export interface Notice { id: number; text: string; kind: NoticeKind; popup: boolean; retry?: () => void }

const POPUP_MS: Record<NoticeKind, number> = { info: 4000, error: 8000 };

class Notifications {
  list = $state<Notice[]>([]);
  open = $state(false);

  push(text: string, kind: NoticeKind = 'info', ms?: number, retry?: () => void) {
    const id = Date.now() + Math.random();
    this.list = [...this.list, { id, text, kind, popup: true, retry }];
    setTimeout(() => this.hidePopup(id), ms ?? POPUP_MS[kind]);
  }

  hidePopup(id: number) {
    this.list = this.list.map((n) => (n.id === id ? { ...n, popup: false } : n));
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
