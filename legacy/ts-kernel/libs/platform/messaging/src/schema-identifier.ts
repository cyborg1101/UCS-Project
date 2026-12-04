/**
 * Schema identifier validation (ISSUE-011).
 *
 * PostgreSQL cannot bind a schema name as a statement parameter, so Relay and
 * Consumer must interpolate it into SQL text. A schema name is therefore a
 * security boundary, not ordinary configuration: it must be syntactically safe
 * AND an explicitly approved module schema. Unknown-but-well-formed names are
 * rejected too, so a typo or an injected value can never select another schema.
 */
export const APPROVED_MODULE_SCHEMAS = Object.freeze(['kernel', 'sample'] as const);

/** PostgreSQL limits identifiers to NAMEDATALEN - 1 = 63 bytes. */
const MAX_IDENTIFIER_BYTES = 63;

/**
 * Unquoted PostgreSQL identifier that is safe to interpolate without quoting.
 * Deliberately lowercase-only: mixed case would fold under PostgreSQL's rules,
 * so accepting it would make the allowlist comparison ambiguous.
 */
const SAFE_IDENTIFIER = /^[a-z_][a-z0-9_]*$/;

export interface SchemaIdentifierValidatorOptions {
  /** Module schemas approved for SQL interpolation. Defaults to the Phase 0 set. */
  allowlist?: readonly string[];
}

export class InvalidSchemaIdentifier extends Error {
  constructor(
    readonly identifier: unknown,
    readonly reason: string,
  ) {
    super(`invalid schema identifier ${JSON.stringify(identifier)}: ${reason}`);
    this.name = 'InvalidSchemaIdentifier';
  }
}

export class SchemaIdentifierValidator {
  readonly #allowlist: ReadonlySet<string>;

  constructor(options: SchemaIdentifierValidatorOptions = {}) {
    const allowlist = options.allowlist ?? APPROVED_MODULE_SCHEMAS;
    for (const identifier of allowlist) {
      if (!SchemaIdentifierValidator.#isSafeSyntax(identifier)) {
        throw new InvalidSchemaIdentifier(identifier, 'invalid allowlist entry');
      }
    }
    this.#allowlist = new Set(allowlist);
  }

  get allowlist(): readonly string[] {
    return [...this.#allowlist];
  }

  /**
   * Return the identifier when it is both a safe PostgreSQL identifier and in
   * the allowlist; otherwise throw before any SQL can be built.
   */
  assertValid(identifier: unknown): string {
    if (typeof identifier !== 'string') {
      throw new InvalidSchemaIdentifier(identifier, 'must be a string');
    }
    if (identifier.length === 0) {
      throw new InvalidSchemaIdentifier(identifier, 'must not be empty');
    }
    if (!SchemaIdentifierValidator.#isSafeSyntax(identifier)) {
      throw new InvalidSchemaIdentifier(identifier, 'not a safe PostgreSQL identifier');
    }
    if (!this.#allowlist.has(identifier)) {
      throw new InvalidSchemaIdentifier(identifier, 'not an approved module schema');
    }
    return identifier;
  }

  isValid(identifier: unknown): boolean {
    try {
      this.assertValid(identifier);
      return true;
    } catch {
      return false;
    }
  }

  static #isSafeSyntax(identifier: unknown): boolean {
    return (
      typeof identifier === 'string' &&
      identifier.length > 0 &&
      Buffer.byteLength(identifier, 'utf8') <= MAX_IDENTIFIER_BYTES &&
      SAFE_IDENTIFIER.test(identifier)
    );
  }
}

/** Shared default validator for the approved Phase 0 module schemas. */
export const schemaIdentifierValidator = new SchemaIdentifierValidator();
