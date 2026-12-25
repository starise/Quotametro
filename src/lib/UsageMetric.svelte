<script lang="ts">
  import { onDestroy } from 'svelte';
  import { HoverDetail } from './hoverDetail.svelte';
  import Icon from './Icon.svelte';
  import ModelUsageDetail from './ModelUsageDetail.svelte';
  import { formatMetricValue, formatUsageCost } from './metricFormat';
  import type { UsagePeriod } from './types';

  interface Props {
    label: string;
    period: UsagePeriod | null;
  }
  let { label, period }: Props = $props();
  const detail = new HoverDetail(400);
  onDestroy(detail.destroy);

  function reading(value: UsagePeriod | null) {
    if (!value) return 'No data';
    const tokens = formatMetricValue(value.tokens, 'count', 'row', 'tokens');
    if (value.estimatedCostUsd === null) return tokens;
    return `${formatUsageCost(value.estimatedCostUsd, value.estimateComplete)} · ${tokens}`;
  }
  function valueTooltip(value: UsagePeriod | null) {
    if (!value) return undefined;
    if (value.modelBreakdown?.models.length) return undefined;
    const notes = [
      ...(value.estimateComplete
        ? []
        : [
            ...(value.estimatedCostUsd === null
              ? ['Cost unavailable: some usage has no known price']
              : []),
            'Older saved token totals may be incomplete until refreshed',
          ]),
      ...(value.estimatedCostUsd !== null && value.costEstimated
        ? ['Estimated locally, so it may be off']
        : []),
    ];
    const abbreviated =
      Math.abs(value.tokens) >= 1000 || Math.abs(value.estimatedCostUsd ?? 0) >= 1000;
    if (!abbreviated && notes.length === 0) return undefined;
    const figures = [
      value.estimatedCostUsd === null
        ? undefined
        : formatUsageCost(value.estimatedCostUsd, value.estimateComplete, 'full'),
      formatMetricValue(value.tokens, 'count', 'full', 'tokens'),
    ].filter(Boolean);
    return [...figures, ...notes].join('\n');
  }
  function unknownModelTooltip(models: string[], hasModelDetail: boolean) {
    const heading = models.length === 1 ? 'Unknown model found' : 'Unknown models found';
    return [
      heading,
      ...(hasModelDetail ? ['Older saved token totals may be incomplete until refreshed.'] : []),
      ...models.map((model) => `- ${model}`),
    ].join('\n');
  }
  function scheduleShow(event: Event) {
    const models = period?.modelBreakdown?.models.length;
    if (models) detail.show(event.currentTarget, Math.min(86 + models * 52, 360));
  }
</script>

<div class="usage-row">
  <span
    >{label}{#if period?.unknownModels?.length}
      <i
        class="usage-label-warning"
        role="img"
        data-tooltip-align="left"
        data-tooltip={unknownModelTooltip(
          period.unknownModels,
          Boolean(period.modelBreakdown?.models.length),
        )}
        aria-label="This period used a model with unknown pricing"
        ><Icon name="warning" size={10} strokeWidth={2.2} /></i
      >
    {/if}</span
  >
  <button
    type="button"
    class:usage-reading-interactive={period?.modelBreakdown?.models.length}
    data-tooltip={valueTooltip(period)}
    disabled={!period?.modelBreakdown?.models.length}
    onmouseenter={scheduleShow}
    onmouseleave={detail.hide}
    onfocus={scheduleShow}
    onblur={detail.hide}
  >
    {reading(period)}
  </button>
</div>

{#if detail.open && period?.modelBreakdown}
  <ModelUsageDetail
    title={label}
    breakdown={period.modelBreakdown}
    estimatedCostUsd={period.estimatedCostUsd}
    estimateComplete={period.estimateComplete}
    top={detail.top}
    onEnter={detail.keepOpen}
    onLeave={detail.hide}
  />
{/if}

<style>
  :global {
    .usage-row {
      padding: 6px 14px;
      font-size: 12px;
      line-height: 15px;
    }

    .usage-row span {
      color: color-mix(in srgb, var(--text) 88%, var(--card));
      font-weight: 600;
    }

    .usage-row > button {
      padding: 0;
      border: 0;
      color: inherit;
      background: none;
      font: inherit;
      text-align: right;
    }

    .usage-row > button:disabled {
      opacity: 1;
    }

    .usage-reading-interactive {
      padding: 0 1px;
      border-radius: 6px;
      outline: none;
      cursor: default;
      transition:
        background-color 120ms ease,
        box-shadow 120ms ease;
    }

    .usage-reading-interactive:hover,
    .usage-reading-interactive:focus-visible {
      background: var(--button-hover);
      box-shadow: 0 0 0 4px var(--button-hover);
    }

    .usage-label-warning {
      display: inline-block;
      margin-left: 4px;
      color: var(--warning);
      font-style: normal;
      font-size: 9px;
      transform: translateY(-1px);
    }

    :root[data-density='compact'] .usage-row {
      padding: 3px 14px;
      font-size: 11px;
    }
  }
</style>
