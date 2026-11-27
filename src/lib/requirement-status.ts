import type { Requirement } from './types';

/** Partly done or missing, and nobody has decided or done anything about it yet. */
export const needsWork = (r: Requirement) => r.status === 'open' && (r.verdict === 'missing' || r.verdict === 'partial');
