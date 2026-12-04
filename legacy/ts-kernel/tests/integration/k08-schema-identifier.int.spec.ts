/**
 * ISSUE-011 — dynamic schema identifiers must be validated against an explicit
 * allowlist before they reach any SQL text.
 *
 * The Relay and Consumer interpolate their module schema into SQL because table
 * and schema names cannot be bound as parameters. These cases prove the
 * validator rejects malformed names, injection attempts and unknown schemas
 * before either class opens a connection.
 */
import { describe, expect, it } from 'vitest';
import {
  InvalidSchemaIdentifier,
  SchemaIdentifierValidator,
  schemaIdentifierValidator,
} from '../../libs/platform/messaging/src/schema-identifier';
import { Relay } from '../../libs/platform/messaging/src/relay';
import { Consumer } from '../../libs/platform/messaging/src/consumer';

/** A URL that would fail with ECONNREFUSED if any SQL/connection were attempted. */
const UNREACHABLE = 'postgres://app_relay@127.0.0.1:1/unreachable';

const INVALID_IDENTIFIERS: Array<[string, string]> = [
  ['space', 'sample outbox'],
  ['double quote', 'sample"outbox'],
  ['single quote', "sample'outbox"],
  ['semicolon', 'sample; DROP TABLE sample.outbox'],
  ['line comment', 'sample--comment'],
  ['block comment', 'sample/*comment*/'],
  ['mixed case', 'Sample'],
  ['leading digit', '1sample'],
  ['hyphen', 'sample-outbox'],
  ['over length', 'a'.repeat(64)],
  ['not allowlisted', 'not_approved_module'],
  ['empty', ''],
];

describe('[ISSUE-011] SchemaIdentifierValidator rejects unsafe/unknown identifiers', () => {
  it('accepts the approved module schemas', () => {
    expect(schemaIdentifierValidator.assertValid('sample')).toBe('sample');
    expect(schemaIdentifierValidator.assertValid('kernel')).toBe('kernel');
  });

  it.each(INVALID_IDENTIFIERS)('rejects %s', (_label, identifier) => {
    expect(() => schemaIdentifierValidator.assertValid(identifier)).toThrow(
      InvalidSchemaIdentifier,
    );
  });

  it('rejects non-string values', () => {
    expect(() => schemaIdentifierValidator.assertValid(undefined as unknown as string)).toThrow(
      InvalidSchemaIdentifier,
    );
    expect(() => schemaIdentifierValidator.assertValid(null as unknown as string)).toThrow(
      InvalidSchemaIdentifier,
    );
  });

  it('honours an explicit custom allowlist', () => {
    const validator = new SchemaIdentifierValidator({ allowlist: ['fixture'] });
    expect(validator.assertValid('fixture')).toBe('fixture');
    expect(() => validator.assertValid('sample')).toThrow(InvalidSchemaIdentifier);
  });
});

describe('[ISSUE-011] Relay rejects an invalid schema before any SQL runs', () => {
  it.each(INVALID_IDENTIFIERS)('rejects %s in its constructor', (_label, schema) => {
    expect(
      () =>
        new Relay({
          connectionString: UNREACHABLE,
          producers: [{ schema, producer: 'sample' }],
        }),
    ).toThrow(InvalidSchemaIdentifier);
  });

  it('accepts an allowlisted producer schema without connecting', async () => {
    const relay = new Relay({
      connectionString: UNREACHABLE,
      producers: [{ schema: 'sample', producer: 'sample' }],
    });
    await relay.close();
  });
});

describe('[ISSUE-011] Consumer rejects an invalid schema before any SQL runs', () => {
  it.each(INVALID_IDENTIFIERS)('rejects %s in its constructor', (_label, schema) => {
    expect(
      () =>
        new Consumer(
          {
            connectionString: UNREACHABLE,
            name: `schema-probe-${schema.length}`,
            schema,
            subscriptions: ['sample.item_created'],
          },
          async () => undefined,
        ),
    ).toThrow(InvalidSchemaIdentifier);
  });

  it('accepts an allowlisted schema without connecting', async () => {
    const consumer = new Consumer(
      {
        connectionString: UNREACHABLE,
        name: 'schema-probe-valid',
        schema: 'sample',
        subscriptions: ['sample.item_created'],
      },
      async () => undefined,
    );
    await consumer.close();
  });
});
