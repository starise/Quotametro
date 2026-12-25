import { describe, expect, it } from 'vitest';
import { required } from '../test/required';
import { ringSectorPath, type SpendRingGeometry, spendRingArcs } from './spendRing';

const geometry: SpendRingGeometry = {
  ringDiameter: 104,
  innerRadiusRatio: 0.618,
  gapWidth: 1.6,
  cornerRadius: 3,
};

describe('Total Spend ring sectors', () => {
  it('closes the normalized ring and preserves a visible minimum slice', () => {
    const arcs = spendRingArcs([
      { id: 'cursor', value: 7_121.12 },
      { id: 'claude', value: 6_042.64 },
      { id: 'codex', value: 134.46 },
      { id: 'grok', value: 71.02 },
      { id: 'opencode', value: 0 },
    ]);

    const grok = required(arcs.find((arc) => arc.id === 'grok'));
    expect(arcs[0].start).toBe(0);
    expect(arcs.at(-1)?.end).toBeCloseTo(1, 10);
    expect(arcs.map(({ id }) => id)).toEqual(['cursor', 'claude', 'codex', 'grok']);
    expect(grok.end - grok.start).toBeGreaterThanOrEqual(0.02);
  });

  it('creates filled annular sectors with rounded inner and outer corners', () => {
    const arcs = spendRingArcs([
      { id: 'large', value: 999 },
      { id: 'tiny', value: 1 },
    ]);

    for (const arc of arcs) {
      const path = ringSectorPath(arc, geometry);
      expect(path).toMatch(/^M .* A .* Q .* L .* Q .* A .* Q .* L .* Q .* Z$/);
      expect(path).not.toContain('NaN');
    }
  });

  it('flags an arc as large only when the drawn arc passes half a turn', () => {
    // Shares of 0.45 to 0.56, across the point where the rounded corners pull each arc under half a turn.
    for (let step = 450; step <= 560; step += 1) {
      const path = ringSectorPath({ id: 'a', start: 0, end: step / 1000 }, geometry);
      const arcs = [
        ...path.matchAll(/([\d.-]+) ([\d.-]+) A ([\d.]+) \S+ 0 ([01]) ([01]) ([\d.-]+) ([\d.-]+)/g),
      ];
      expect(arcs).toHaveLength(2);
      for (const match of arcs) {
        const [x1, y1, , largeArc, sweep, x2, y2] = match.slice(1).map(Number);
        const from = Math.atan2(y1 - 52, x1 - 52);
        const to = Math.atan2(y2 - 52, x2 - 52);
        const turn = sweep === 1 ? to - from : from - to;
        const drawn = (turn + Math.PI * 2) % (Math.PI * 2);
        expect(largeArc, `share ${step / 1000}`).toBe(drawn > Math.PI ? 1 : 0);
      }
    }
  });
});
