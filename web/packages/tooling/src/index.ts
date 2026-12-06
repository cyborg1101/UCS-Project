/**
 * @ums/tooling — the shared boundary configuration the ESLint rules read.
 *
 * Keeping the app names, feature roots and endpoint prefixes in one place means the lint
 * rules and the apps cannot disagree about what a "feature" or an "app" is.
 */

export interface BoundaryConfig {
  /** The two applications (DR-W1 forbids imports between them). */
  readonly apps: readonly string[];
  /** Where features live, relative to an app root (DR-W1, DR-M2). */
  readonly featuresDir: string;
  /** The only packages an app may import the client through (DR-W3). */
  readonly httpPackage: string;
  /** Packages that must not be imported directly by an app (DR-W3). */
  readonly transportPackages: readonly string[];
  /** The allowed endpoint prefixes (DR-M3). */
  readonly allowedPrefixes: readonly string[];
}

export const BOUNDARIES: BoundaryConfig = {
  apps: ['admin', 'proctor'],
  featuresDir: 'features',
  httpPackage: '@ums/http',
  transportPackages: ['@ums/api-client'],
  allowedPrefixes: ['/bff', '/sync'],
};

/** The package name an app uses to import another app. Never allowed (DR-W1). */
export function appPackageName(app: string): string {
  return `@ums/app-${app}`;
}
