/**
 * The admin app's first feature root. It exists so DR-W1 has something to enforce: this
 * feature may not import from another feature, and the admin app may not import from
 * proctor. The feature is empty of business logic by design.
 */
import { getBff, type RequestDescriptor } from '@ums/http';

/** The descriptor the feature would use; M6 never dispatches it. */
export function rosterDescriptor(): RequestDescriptor {
  return getBff('/admin/roster');
}
