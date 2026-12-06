/**
 * ESLint flat config for the web workspace.
 *
 * Enforces the three web dependency rules of SAD §10.5:
 *   DR-W1  no imports between web features, or between the two apps
 *   DR-W2  money does not pass through `number` (a port of legacy `no-number-money`)
 *   DR-W3  the API client is called through `@ums/http` only
 *
 * Each rule is implemented locally so the reason for every failure names the DR rule
 * directly, and so a violation fixture can assert on that rule id.
 */
import tseslint from 'typescript-eslint';
import { BOUNDARIES } from './packages/tooling/src/index.ts';

const MONEY_NAME =
  /(amount|money|price|balance|subtotal|fee|cost|salary|payment|refund|discount|vat)/i;
const ARITH = new Set(['+', '-', '*', '/', '%', '**']);
const COERCIONS = new Set(['Number', 'parseFloat', 'parseInt', 'toFixed']);

function isMoneyy(node) {
  if (!node) return false;
  if (node.type === 'Identifier') return MONEY_NAME.test(node.name);
  if (node.type === 'MemberExpression' && node.property.type === 'Identifier') {
    return MONEY_NAME.test(node.property.name);
  }
  return false;
}

/** Relative specifier -> { app, feature } for a path inside apps/<app>/src/features/<f>/. */
function featureOf(filename) {
  const normalised = filename.replace(/\\/g, '/');
  const match = /\/apps\/([^/]+)\/src\/features\/([^/]+)\//.exec(normalised);
  return match ? { app: match[1], feature: match[2] } : null;
}

function appOf(filename) {
  const match = /\/apps\/([^/]+)\/src\//.exec(filename.replace(/\\/g, '/'));
  return match ? match[1] : null;
}

function resolvesTo(file, specifier) {
  if (!specifier.startsWith('.')) return null;
  const base = file.slice(0, file.lastIndexOf('/'));
  const parts = base.split('/');
  for (const segment of specifier.split('/')) {
    if (segment === '..') parts.pop();
    else if (segment !== '.') parts.push(segment);
  }
  return parts.join('/');
}

const noCrossFeature = {
  meta: {
    type: 'problem',
    docs: { description: 'DR-W1: no imports between web features or between the two apps' },
    schema: [],
    messages: {
      crossFeature:
        'DR-W1: feature `{{from}}` imports feature `{{to}}` of app `{{app}}`. Features must not depend on each other.',
      crossApp: 'DR-W1: app `{{from}}` imports app `{{to}}`. The two apps must not import each other.',
    },
  },
  create(context) {
    const filename = context.filename ?? context.getFilename();
    const self = featureOf(filename);
    const selfApp = appOf(filename);
    return {
      ImportDeclaration(node) {
        const specifier = node.source.value;
        if (typeof specifier !== 'string') return;
        const target = resolvesTo(filename, specifier);
        if (target === null) return;
        if (self !== null) {
          const other = featureOf(target.endsWith('/') ? target : `${target}/x`);
          if (other !== null && other.app === self.app && other.feature !== self.feature) {
            context.report({
              node,
              messageId: 'crossFeature',
              data: { from: self.feature, to: other.feature, app: self.app },
            });
          }
        }
        const targetApp = appOf(target.endsWith('/') ? target : `${target}/x`);
        if (selfApp !== null && targetApp !== null && selfApp !== targetApp) {
          context.report({ node, messageId: 'crossApp', data: { from: selfApp, to: targetApp } });
        }
      },
    };
  },
};

const moneyNotNumber = {
  meta: {
    type: 'problem',
    docs: { description: 'DR-W2: money must not pass through Number' },
    schema: [],
    messages: {
      arithmetic:
        'DR-W2: money must not use `number` arithmetic (operator `{{op}}`). Use Money from @ums/money-time.',
      coercion:
        'DR-W2: money must not be coerced with {{fn}}(). Construct Money from a decimal string.',
    },
  },
  create(context) {
    return {
      BinaryExpression(node) {
        if (!ARITH.has(node.operator)) return;
        if (isMoneyy(node.left) || isMoneyy(node.right)) {
          context.report({ node, messageId: 'arithmetic', data: { op: node.operator } });
        }
      },
      CallExpression(node) {
        const callee = node.callee;
        let name = null;
        if (callee.type === 'Identifier') name = callee.name;
        else if (callee.type === 'MemberExpression' && callee.property.type === 'Identifier')
          name = callee.property.name;
        if (!name || !COERCIONS.has(name)) return;
        if (node.arguments.some(isMoneyy)) {
          context.report({ node, messageId: 'coercion', data: { fn: name } });
        }
      },
    };
  },
};

const httpOnly = {
  meta: {
    type: 'problem',
    docs: { description: 'DR-W3: the API client is called through @ums/http only' },
    schema: [],
    messages: {
      bypass:
        'DR-W3: `{{specifier}}` is imported directly. In an app, reach the API only through @ums/http.',
      rawFetch: 'DR-W3: use @ums/http instead of a bare `fetch()`.',
    },
  },
  create(context) {
    const filename = context.filename ?? context.getFilename();
    const inApp = appOf(filename) !== null;
    return {
      ImportDeclaration(node) {
        if (!inApp) return;
        const specifier = node.source.value;
        if (typeof specifier !== 'string') return;
        if (BOUNDARIES.transportPackages.includes(specifier)) {
          context.report({ node, messageId: 'bypass', data: { specifier } });
        }
      },
      CallExpression(node) {
        if (!inApp) return;
        if (node.callee.type === 'Identifier' && node.callee.name === 'fetch') {
          context.report({ node, messageId: 'rawFetch' });
        }
      },
    };
  },
};

const umsPlugin = {
  meta: { name: 'ums-boundaries', version: '0.0.0' },
  rules: {
    'no-cross-feature': noCrossFeature,
    'money-not-number': moneyNotNumber,
    'http-only': httpOnly,
  },
};

const RULES = {
  'ums/no-cross-feature': 'error',
  'ums/money-not-number': 'error',
  'ums/http-only': 'error',
};

export default [
  {
    files: ['apps/**/*.ts', 'packages/**/*.ts'],
    languageOptions: {
      ecmaVersion: 2022,
      sourceType: 'module',
      // TypeScript syntax (`interface`, `type`, annotations) is not valid ECMAScript, so
      // the TS parser is mandatory. Without it every .ts file is a parse error and the
      // DR rules would look "clean" for the wrong reason.
      parser: tseslint.parser,
    },
    plugins: { ums: umsPlugin },
    rules: RULES,
  },
  {
    // The violating fixtures exist to fail. They must still be linted, or the negative
    // proof is vacuous: a globally-ignored fixture "passes" by never being read.
    files: ['fixtures/**/*.ts'],
    languageOptions: {
      ecmaVersion: 2022,
      sourceType: 'module',
      parser: tseslint.parser,
    },
    plugins: { ums: umsPlugin },
    rules: RULES,
  },
  {
    ignores: ['dist/**', 'node_modules/**', '**/dist/**'],
  },
];
