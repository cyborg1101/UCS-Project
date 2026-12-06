/**
 * @ums/api-client — typed request descriptors for the two allowed endpoint families.
 *
 * DR-W3 (SAD §10.5) means apps never call this package directly: they go through
 * `@ums/http`. This package therefore only builds descriptors; it performs no I/O and
 * imports no transport, so it cannot become a second way to reach the network.
 *
 * The full generated client is CON-04/SP-08 output; M6 ships the shape and the two
 * endpoint families DR-M3 allows.
 */

export interface RequestDescriptor {
  readonly path: string;
  readonly method: 'GET' | 'POST';
  readonly body?: unknown;
}

/** `/bff` — the backend-for-frontend surface. */
export function bff(path: string): string {
  return join('/bff', path);
}

/** `/sync` — the offline synchronisation surface. */
export function sync(path: string): string {
  return join('/sync', path);
}

function join(prefix: string, path: string): string {
  const trimmed = path.replace(/^\/+/, '');
  if (trimmed.length === 0) {
    return prefix;
  }
  return `${prefix}/${trimmed}`;
}

/** A GET against `/bff`. */
export function getBff(path: string): RequestDescriptor {
  return { path: bff(path), method: 'GET' };
}

/** A POST against `/bff`. */
export function postBff(path: string, body: unknown): RequestDescriptor {
  return { path: bff(path), method: 'POST', body };
}

/** A POST against `/sync`. */
export function postSync(path: string, body: unknown): RequestDescriptor {
  return { path: sync(path), method: 'POST', body };
}
