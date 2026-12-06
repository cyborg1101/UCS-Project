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
export declare function bff(path: string): string;
/** `/sync` — the offline synchronisation surface. */
export declare function sync(path: string): string;
/** A GET against `/bff`. */
export declare function getBff(path: string): RequestDescriptor;
/** A POST against `/bff`. */
export declare function postBff(path: string, body: unknown): RequestDescriptor;
/** A POST against `/sync`. */
export declare function postSync(path: string, body: unknown): RequestDescriptor;
