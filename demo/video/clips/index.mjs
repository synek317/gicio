// The three README clips, 15-20 s each, one goal each. `prepare` reaches the starting state off camera;
// on camera an AI follows `goal` and `beats` (or, with `--driver script`, `shoot` does).
import { ask } from './ask.mjs';
import { review } from './review.mjs';
import { todo } from './todo.mjs';

export const clips = [review, ask, todo];
