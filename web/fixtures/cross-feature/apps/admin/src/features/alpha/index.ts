// DR-W1 violation fixture: feature `alpha` imports feature `beta`.
import { beta } from '../beta/index.ts';

export const alpha = beta;
