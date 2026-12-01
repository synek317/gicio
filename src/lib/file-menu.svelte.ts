/** The right-click menu of the file list and the dialog its rename and duplicate open. */
export interface FileMenuTarget { x: number; y: number; path: string; isFile: boolean }
export type FileDialog = { kind: 'rename' | 'duplicate'; path: string };

export const fileMenu = $state<{ open: FileMenuTarget | null; dialog: FileDialog | null }>({ open: null, dialog: null });

export function openFileMenu(e: MouseEvent, path: string, isFile: boolean) {
  e.preventDefault();
  e.stopPropagation();
  fileMenu.open = { x: e.clientX, y: e.clientY, path, isFile };
}
