import { Pool } from 'pg';
import { TIMEOUTS } from '@ucs/kernel';

/**
 * Apply the SAD §10.3 background profile to a libpq connection string.
 *
 * `Relay` owns its pool and only accepts a connection string, so the profile is
 * attached to the session via libpq `options` rather than by editing the
 * platform library. The same decorated string is used for the worker's own
 * pools so every background transaction shares one timeout policy.
 */
export function withBackgroundProfile(connectionString: string): string {
  const url = new URL(connectionString);
  const profile = TIMEOUTS.background;
  const options = [
    `-c statement_timeout=${profile.statementTimeoutMs}`,
    `-c lock_timeout=${profile.lockTimeoutMs}`,
    `-c idle_in_transaction_session_timeout=${profile.idleInTransactionMs}`,
  ].join(' ');
  const existing = url.searchParams.get('options');
  url.searchParams.set('options', existing ? `${existing} ${options}` : options);
  return url.toString();
}

/**
 * Max-one background pool (app_relay and app_audit_chainer both carry
 * CONNECTION LIMIT 1, SAD §10.4). Connecting is lazy: constructing the pool
 * does not touch the database.
 */
export function createBackgroundPool(connectionString: string, applicationName: string): Pool {
  return new Pool({
    connectionString: withBackgroundProfile(connectionString),
    max: 1,
    application_name: applicationName,
    connectionTimeoutMillis: 30_000,
    idleTimeoutMillis: 30_000,
  });
}
