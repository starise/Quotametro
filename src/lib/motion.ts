const MOTION_DURATION_MS = 360;

export function motionEasing(progress: number) {
  if (progress <= 0) return 0;
  if (progress >= 1) return 1;
  return 1 - (1 - progress) ** 4;
}

export function sharedMotion(reducedMotion: boolean) {
  return {
    duration: reducedMotion ? 0 : MOTION_DURATION_MS,
    easing: motionEasing,
  };
}
