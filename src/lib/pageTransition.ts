import type { EasingFunction, TransitionConfig } from 'svelte/transition';

interface PageTransitionOptions {
  direction: number;
  duration: number;
  easing: EasingFunction;
}

export function horizontalPageTransition(
  node: Element,
  { direction, duration, easing }: PageTransitionOptions,
): TransitionConfig {
  const distance = node.getBoundingClientRect().width * direction;
  return {
    duration,
    easing,
    css: (t) => `transform: translate3d(${(1 - t) * distance}px, 0, 0);`,
  };
}
