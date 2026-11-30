import type { AiBackend, BackendKind, Effort } from './types';

export interface BackendForm { kind: BackendKind; command: string; model: string; effort: Effort | ''; language: string }

/** Copilot's `auto` model picks the reasoning itself and takes no reasoning effort. */
export function effortApplies(kind: BackendKind, model: string): boolean {
  return kind !== 'none' && kind !== 'custom' && !(kind === 'copilot' && model.trim().toLowerCase() === 'auto');
}

export function toBackend(f: BackendForm): AiBackend {
  return {
    engine: f.kind === 'custom' ? { kind: 'custom', command: f.command } : { kind: f.kind },
    model: f.kind === 'custom' || f.kind === 'none' ? null : f.model.trim() || null,
    effort: effortApplies(f.kind, f.model) ? f.effort || null : null,
    language: f.language || 'English',
  };
}

export function fromBackend(b: AiBackend): BackendForm {
  return { kind: b.engine.kind, command: b.engine.kind === 'custom' ? b.engine.command : '', model: b.model ?? '', effort: b.effort ?? '', language: b.language };
}
