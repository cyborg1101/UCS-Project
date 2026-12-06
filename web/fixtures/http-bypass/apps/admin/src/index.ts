// DR-W3 violation fixture: an app imports the client directly.
import { getBff } from '@ums/api-client';

export const descriptor = getBff('/x');
