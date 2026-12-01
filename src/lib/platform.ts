/** The app runs on a Mac: ⌘ instead of Ctrl in shortcuts. */
export const isMac = typeof navigator !== 'undefined' && /Mac/.test(navigator.platform);

/** How the shortcut that sends the other way than ↵ (start a discussion or leave a comment, whichever
 *  is not on the send button) is written on this platform. */
export const otherSendKey = isMac ? '⌘↵' : 'Ctrl+↵';
