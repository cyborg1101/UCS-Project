// DR-W1 violation fixture: the admin app imports the proctor app.
// From apps/admin/src/ two levels up reaches apps/, so this resolves to
// apps/proctor/src/index.ts - a genuine cross-app import.
import { startPage } from '../../proctor/src/index.ts';

export const leaked = startPage;
