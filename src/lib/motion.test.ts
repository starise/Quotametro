import { describe, expect, it } from 'vitest';
import { motionEasing, sharedMotion } from './motion';

describe('shared motion profile', () => {
  it('settles into place without overshooting', () => {
    let previous = motionEasing(0);
    expect(previous).toBe(0);
    for (let step = 1; step <= 100; step += 1) {
      const value = motionEasing(step / 100);
      expect(value).toBeGreaterThanOrEqual(previous);
      expect(value).toBeLessThanOrEqual(1);
      previous = value;
    }
    expect(previous).toBe(1);
  });

  it('uses the shared duration and disables movement for reduced motion', () => {
    expect(sharedMotion(false).duration).toBe(360);
    expect(sharedMotion(true).duration).toBe(0);
    expect(sharedMotion(false).easing).toBe(motionEasing);
  });
});
