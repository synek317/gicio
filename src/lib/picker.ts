/** One choice in a column of a PickerField panel. */
export interface PickerOption {
  value: string;
  label: string;
  /** A short remark after the label, e.g. "not installed". */
  badge?: string;
  /** Shown on hover. */
  hint?: string;
}
