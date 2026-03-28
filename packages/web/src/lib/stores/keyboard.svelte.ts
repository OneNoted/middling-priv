type ShortcutHandler = (e: KeyboardEvent) => boolean | void;

interface ShortcutEntry {
  key: string;
  handler: ShortcutHandler;
  priority: number;
}

class KeyboardManager {
  #handlers = new Map<string, ShortcutEntry[]>();

  register(key: string, handler: ShortcutHandler, priority: number = 10): () => void {
    const entry: ShortcutEntry = { key, handler, priority };
    const list = this.#handlers.get(key) ?? [];
    list.push(entry);
    list.sort((a, b) => b.priority - a.priority);
    this.#handlers.set(key, list);

    return () => {
      const list = this.#handlers.get(key);
      if (!list) return;
      const idx = list.indexOf(entry);
      if (idx >= 0) list.splice(idx, 1);
      if (list.length === 0) this.#handlers.delete(key);
    };
  }

  handle(e: KeyboardEvent): void {
    // Skip if user is typing in an input
    if (
      e.target instanceof HTMLInputElement ||
      e.target instanceof HTMLTextAreaElement ||
      (e.target instanceof HTMLElement && e.target.isContentEditable)
    ) {
      return;
    }

    // Skip if modifier keys are held (except Shift)
    if (e.ctrlKey || e.metaKey || e.altKey) return;

    const list = this.#handlers.get(e.key);
    if (!list || list.length === 0) return;

    for (const entry of list) {
      const result = entry.handler(e);
      if (result === true) {
        e.preventDefault();
        break;
      }
    }
  }
}

export const keyboard = new KeyboardManager();
