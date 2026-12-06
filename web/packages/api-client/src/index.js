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
/** `/bff` — the backend-for-frontend surface. */
export function bff(path) {
    return join('/bff', path);
}
/** `/sync` — the offline synchronisation surface. */
export function sync(path) {
    return join('/sync', path);
}
function join(prefix, path) {
    const trimmed = path.replace(/^\/+/, '');
    if (trimmed.length === 0) {
        return prefix;
    }
    return `${prefix}/${trimmed}`;
}
/** A GET against `/bff`. */
export function getBff(path) {
    return { path: bff(path), method: 'GET' };
}
/** A POST against `/bff`. */
export function postBff(path, body) {
    return { path: bff(path), method: 'POST', body };
}
/** A POST against `/sync`. */
export function postSync(path, body) {
    return { path: sync(path), method: 'POST', body };
}
//# sourceMappingURL=index.js.map