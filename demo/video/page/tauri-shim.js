// Stands in for the Tauri runtime inside the browser, so gicio takes the same path as in the app:
// commands go through `invoke`, the backend pushes snapshots and job logs as events. The commands
// themselves are answered by `window.__demoBackend` (demo-backend.js).
(() => {
  const callbacks = new Map();
  /** event name → (listener id → callback id) */
  const listeners = new Map();
  let nextCallback = 1;
  let nextListener = 1;

  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main', label: 'main' } },
    transformCallback(callback, once = false) {
      const id = nextCallback++;
      callbacks.set(id, (payload) => {
        if (once) callbacks.delete(id);
        return callback(payload);
      });
      return id;
    },
    unregisterCallback(id) {
      callbacks.delete(id);
    },
    convertFileSrc: (path) => path,
    async invoke(cmd, args = {}) {
      if (cmd === 'plugin:event|listen') {
        const id = nextListener++;
        if (!listeners.has(args.event)) listeners.set(args.event, new Map());
        listeners.get(args.event).set(id, args.handler);
        return id;
      }
      if (cmd === 'plugin:event|unlisten') return null;
      // Confirmations are answered yes; file pickers are never needed by the scenario.
      if (cmd.startsWith('plugin:dialog|')) return /ask|confirm/.test(cmd) ? true : null;
      if (cmd.startsWith('plugin:')) return null;
      return window.__demoBackend.invoke(cmd, args);
    },
  };

  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = {
    unregisterListener(event, id) {
      listeners.get(event)?.delete(id);
    },
  };

  /** Delivers `payload` to everything listening to `event`, as the Tauri backend would. */
  window.__demoEmit = (event, payload) => {
    for (const [id, callback] of listeners.get(event) ?? []) callbacks.get(callback)?.({ event, id, payload });
  };
})();
