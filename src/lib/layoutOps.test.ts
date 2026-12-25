import { describe, expect, it } from 'vitest';
import { settingsState } from '../test/appFixtures';
import { reorderMetrics, reorderProviders } from './layoutOps';
import type { AppSettings, MetricSection, ProviderLayout } from './types';

const provider = (id: string, enabled: boolean): ProviderLayout => ({
  id,
  enabled,
  detected: true,
  expanded: false,
  metrics: [],
});
const settings: AppSettings = {
  ...settingsState.settings,
  providers: [provider('a', true), provider('off', false), provider('b', true)],
};
const metric = (id: string, section: MetricSection) => ({
  id,
  enabled: true,
  section,
  pinned: false,
});
const layout: ProviderLayout = {
  ...provider('a', true),
  metrics: [
    metric('one', 'alwaysVisible'),
    metric('two', 'alwaysVisible'),
    metric('x', 'onDemand'),
  ],
};
const order = (next: ProviderLayout | null) =>
  next?.metrics.map((item) => `${item.id}:${item.section}`);

describe('layout operations', () => {
  it('reorders enabled providers and keeps disabled ones last', () => {
    const next = reorderProviders(settings, 'b', 'a');
    expect(next?.providers.map((item) => item.id)).toEqual(['b', 'a', 'off']);
    expect(reorderProviders(settings, 'a', 'a')).toBeNull();
    expect(reorderProviders(settings, 'a', 'off')).toBeNull();
  });

  it('moves a metric onto another one and adopts its section', () => {
    expect(order(reorderMetrics(layout, 'one', 'x'))).toEqual([
      'two:alwaysVisible',
      'x:onDemand',
      'one:onDemand',
    ]);
    expect(reorderMetrics(layout, 'one', 'one')).toBeNull();
    expect(reorderMetrics(layout, 'one', 'missing')).toBeNull();
    expect(reorderMetrics(layout, 'missing', 'one')).toBeNull();
  });

  it('moves a metric to the end of a section, even an empty one', () => {
    expect(order(reorderMetrics(layout, 'x', 'section:alwaysVisible'))).toEqual([
      'one:alwaysVisible',
      'two:alwaysVisible',
      'x:alwaysVisible',
    ]);
    const onlyOnDemand = { ...layout, metrics: [metric('x', 'onDemand'), metric('y', 'onDemand')] };
    expect(order(reorderMetrics(onlyOnDemand, 'y', 'section:alwaysVisible'))).toEqual([
      'y:alwaysVisible',
      'x:onDemand',
    ]);
  });
});
