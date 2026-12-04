import type { Logger } from '@ucs/shared';

export interface PeriodicLoopOptions {
  /** Stable name used in log lines. */
  name: string;
  intervalMs: number;
  logger: Logger;
  tick: () => Promise<void>;
  /** Run one tick immediately instead of waiting for the first interval. */
  runImmediately?: boolean;
}

/**
 * Serial non-overlapping timer loop.
 *
 * A slow tick (or a database stall) must not pile up overlapping work: the
 * next scheduled tick is skipped and logged while the previous one is still in
 * flight. Errors are caught here so a single failed cycle cannot terminate the
 * worker process; the owning service decides what to log inside the tick.
 */
export class PeriodicLoop {
  readonly #options: PeriodicLoopOptions;
  #timer: NodeJS.Timeout | null = null;
  #inFlight: Promise<void> | null = null;
  #stopped = true;

  constructor(options: PeriodicLoopOptions) {
    this.#options = options;
  }

  get running(): boolean {
    return this.#timer !== null;
  }

  start(): void {
    if (this.#timer !== null) return;
    this.#stopped = false;
    this.#options.logger.info(
      { loop: this.#options.name, intervalMs: this.#options.intervalMs },
      'loop started',
    );
    if (this.#options.runImmediately !== false) {
      void this.#tick();
    }
    this.#timer = setInterval(() => {
      void this.#tick();
    }, this.#options.intervalMs);
  }

  async stop(): Promise<void> {
    this.#stopped = true;
    if (this.#timer !== null) {
      clearInterval(this.#timer);
      this.#timer = null;
    }
    if (this.#inFlight !== null) {
      await this.#inFlight;
    }
    this.#options.logger.info({ loop: this.#options.name }, 'loop stopped');
  }

  async #tick(): Promise<void> {
    if (this.#stopped) return;
    if (this.#inFlight !== null) {
      this.#options.logger.warn(
        { loop: this.#options.name },
        'loop tick skipped: previous tick still running',
      );
      return;
    }

    const run = (async () => {
      try {
        await this.#options.tick();
      } catch (err) {
        this.#options.logger.error({ loop: this.#options.name, err }, 'loop tick failed');
      }
    })();
    this.#inFlight = run;
    try {
      await run;
    } finally {
      this.#inFlight = null;
    }
  }
}
