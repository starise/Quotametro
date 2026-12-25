import type { AppSettings, MetricSection, ProviderLayout } from './types';

/** Moves an enabled provider to another enabled provider's place. `null` means nothing moved. */
export function reorderProviders(
  settings: AppSettings,
  draggedId: string,
  targetId: string,
): AppSettings | null {
  if (draggedId === targetId) return null;
  const enabled = settings.providers.filter((provider) => provider.enabled);
  const from = enabled.findIndex((provider) => provider.id === draggedId);
  const to = enabled.findIndex((provider) => provider.id === targetId);
  if (from < 0 || to < 0) return null;
  const [moved] = enabled.splice(from, 1);
  enabled.splice(to, 0, moved);
  const disabled = settings.providers.filter((provider) => !provider.enabled);
  return { ...settings, providers: [...enabled, ...disabled] };
}

/**
 * Drops a metric on another metric, taking its place and section, or on a `section:<name>` target,
 * going to the end of that section. `null` means nothing moved.
 */
export function reorderMetrics(
  provider: ProviderLayout,
  draggedId: string,
  targetId: string,
): ProviderLayout | null {
  const from = provider.metrics.findIndex((metric) => metric.id === draggedId);
  if (from < 0 || draggedId === targetId) return null;
  const metrics = [...provider.metrics];
  const [source] = metrics.splice(from, 1);
  if (targetId.startsWith('section:')) {
    const section = targetId.slice('section:'.length) as MetricSection;
    const lastInSection = metrics.reduce(
      (last, metric, index) => (metric.section === section ? index : last),
      -1,
    );
    const insertAt =
      lastInSection >= 0 ? lastInSection + 1 : section === 'alwaysVisible' ? 0 : metrics.length;
    metrics.splice(insertAt, 0, { ...source, section });
  } else {
    // Indexed before the removal, so dragging downwards lands after the target.
    const to = provider.metrics.findIndex((metric) => metric.id === targetId);
    if (to < 0) return null;
    metrics.splice(to, 0, { ...source, section: provider.metrics[to].section });
  }
  return { ...provider, metrics };
}
