/** The app runs on a Mac: ⌘ instead of Ctrl in shortcuts. */
export const isMac = typeof navigator !== 'undefined' && /Mac/.test(navigator.platform);

/** How the shortcut that leaves a comment (no AI answer now) is written on this platform. */
export const commentKey = isMac ? '⌘↵' : 'Ctrl+↵';
