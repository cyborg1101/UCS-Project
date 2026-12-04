/**
 * Public facade of the sample module.
 *
 * Other layers may import only from this file (or the module index that
 * re-exports it). The implementation in `items.ts` stays private to the module
 * so its internals can change without becoming an accidental contract.
 */
export {
  getSampleItem,
  SAMPLE_ROUTES,
  ROUTE_FOREIGN_ID_OUTCOMES,
  CROSS_TENANT_AUDIT_ACTION,
  type SampleDeps,
  type SampleRequestContext,
  type SampleItemView,
  type SampleRoute,
} from './items';

export { sampleOutboxAdapter } from './outbox-adapter';
