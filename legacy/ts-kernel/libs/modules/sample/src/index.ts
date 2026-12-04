import { registerOutboxAdapter } from '@ucs/platform-messaging';
import { sampleOutboxAdapter } from './sample.public';

export {
  getSampleItem,
  SAMPLE_ROUTES,
  ROUTE_FOREIGN_ID_OUTCOMES,
  CROSS_TENANT_AUDIT_ACTION,
  sampleOutboxAdapter,
  type SampleDeps,
  type SampleRequestContext,
  type SampleItemView,
  type SampleRoute,
} from './sample.public';

// ISSUE-007: the module composition root registers its outbox adapter. Callers
// that only know the producer name keep working, and Messaging Platform keeps
// zero knowledge of the `sample` schema.
registerOutboxAdapter('sample', sampleOutboxAdapter);
