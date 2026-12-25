const HIDE_DELAY_MS = 180;

/** State and timers of a popover that opens after a hover dwell on its trigger. */
export class HoverDetail {
  open = $state(false);
  top = $state(8);
  readonly #dwellMs: number;
  #showTimer: ReturnType<typeof setTimeout> | undefined;
  #hideTimer: ReturnType<typeof setTimeout> | undefined;

  constructor(dwellMs: number) {
    this.#dwellMs = dwellMs;
  }

  show(trigger: EventTarget | null, estimatedHeight: number) {
    // Before the early return: coming back to the trigger must cancel a pending close.
    this.keepOpen();
    if (this.open || this.#showTimer) return;
    const rect = (trigger as HTMLElement).getBoundingClientRect();
    this.top = Math.max(8, Math.min(rect.bottom + 7, window.innerHeight - estimatedHeight - 8));
    this.#showTimer = setTimeout(() => this.reveal(), this.#dwellMs);
  }

  /** Opens now, without waiting for the dwell. */
  reveal() {
    clearTimeout(this.#showTimer);
    this.#showTimer = undefined;
    this.open = true;
  }

  readonly hide = () => {
    clearTimeout(this.#showTimer);
    this.#showTimer = undefined;
    clearTimeout(this.#hideTimer);
    this.#hideTimer = setTimeout(() => (this.open = false), HIDE_DELAY_MS);
  };

  readonly keepOpen = () => clearTimeout(this.#hideTimer);

  readonly destroy = () => {
    clearTimeout(this.#showTimer);
    clearTimeout(this.#hideTimer);
  };
}
