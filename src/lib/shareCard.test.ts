import { afterEach, describe, expect, it, vi } from 'vitest';
import { codexState, providerCatalogIndex, settingsState } from '../test/appFixtures';
import { required } from '../test/required';
import { FLAME_ICON_PATH } from './iconPaths';
import { ProviderCatalogIndex } from './metrics';
import {
  buildProviderShareRows,
  providerIconPlacement,
  providerShareCardHeight,
  renderProviderShareCard,
  renderTotalSpendShareCard,
  SHARE_CARD_SCALE,
  SHARE_CARD_WIDTH,
  type ShareRow,
  TOTAL_SPEND_GEOMETRY,
  totalSpendShareCardHeight,
} from './shareCard';
import { ringSectorPath, spendRingArcs } from './spendRing';
import totalSpendSource from './TotalSpend.svelte?raw';
import type { AppSettings, ProviderLayout, ProviderSnapshot, QuotaWindow } from './types';

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const NOW = Date.parse('2026-08-12T12:00:00Z');

/** The exported Session row for a percent quota; `elapsed` is the share of its period gone by. */
function sessionRow(quota: Partial<QuotaWindow>, elapsed: number | null = null) {
  const snapshot = structuredClone(required(codexState.snapshot));
  const base = { ...snapshot.quotas[0], ...quota };
  snapshot.quotas[0] = {
    ...base,
    resetsAt:
      elapsed === null
        ? null
        : new Date(NOW + base.periodSeconds * 1000 * (1 - elapsed)).toISOString(),
  };
  return buildProviderShareRows(
    providerCatalogIndex,
    snapshot,
    settingsState.settings.providers[0],
    settingsState.settings,
    NOW,
  )[0];
}

/** A canvas that records what is drawn; every character is 6px wide. */
function stubCanvas() {
  const drawn: string[] = [];
  const texts: { text: string; start: number; end: number; y: number }[] = [];
  const context = {
    scale: vi.fn(),
    fillRect: vi.fn(),
    beginPath: vi.fn(),
    roundRect: vi.fn(),
    fill: vi.fn(),
    save: vi.fn(),
    restore: vi.fn(),
    translate: vi.fn(),
    arc: vi.fn(),
    moveTo: vi.fn(),
    lineTo: vi.fn(),
    quadraticCurveTo: vi.fn(),
    closePath: vi.fn(),
    stroke: vi.fn(),
    measureText: (value: string) => ({ width: value.length * 6 }),
    fillText: (value: string, x: number, y: number) => {
      const width = value.length * 6;
      const start =
        context.textAlign === 'right'
          ? x - width
          : context.textAlign === 'center'
            ? x - width / 2
            : x;
      drawn.push(value);
      texts.push({ text: value, start, end: start + width, y });
    },
    textAlign: 'left',
    textBaseline: 'alphabetic',
    fillStyle: '',
    strokeStyle: '',
    font: '',
    lineWidth: 1,
    lineCap: 'butt',
  };
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
    context as unknown as CanvasRenderingContext2D,
  );
  vi.stubGlobal(
    'Path2D',
    class {
      constructor(readonly d: string) {}
    },
  );
  return { context, drawn, texts };
}

describe('share card matches the dashboard', () => {
  it('prints no pace label when the projection lands exactly at the limit', () => {
    expect(sessionRow({ usedPercent: 50 }, 0.5)).toMatchObject({
      severity: 'critical',
      paceLabel: null,
    });
  });

  it.each([
    { name: 'healthy pace at 85% used', usedPercent: 85, elapsed: 0.95, severity: 'normal' },
    { name: 'no projection at 79.6% used', usedPercent: 79.6, elapsed: null, severity: 'caution' },
    { name: 'no projection at 89.6% used', usedPercent: 89.6, elapsed: null, severity: 'critical' },
  ])('colors the bar like the dashboard: $name', ({ usedPercent, elapsed, severity }) => {
    expect(sessionRow({ usedPercent }, elapsed)).toMatchObject({ severity });
  });

  it('reports spend, not budget left, for an amount without a limit', () => {
    expect(
      sessionRow({ format: 'dollars', usedValue: 12.34, limitValue: null, currency: 'USD' }),
    ).toMatchObject({ reading: '$12.34 spent' });
  });

  it('shows an unused session window as not started', () => {
    const snapshot = structuredClone(required(codexState.snapshot));
    snapshot.quotas[0] = {
      ...snapshot.quotas[0],
      usedPercent: 0,
      resetsAt: new Date(NOW + 3_600_000).toISOString(),
    };
    const catalog = new ProviderCatalogIndex({
      providers: [
        {
          id: 'codex',
          displayName: 'Codex',
          shortName: 'C',
          fallbackEnabled: false,
          localUsageSourceNote: null,
          links: [],
          metrics: [
            {
              id: 'codex.session',
              label: 'Session',
              source: { kind: 'quota', sourceId: 'session', sessionWindow: true },
              pinnable: true,
              defaultEnabled: true,
              defaultSection: 'alwaysVisible',
              defaultPinned: true,
              tray: { shortLabel: 'S', suffix: null },
            },
          ],
        },
      ],
    });
    const rows = buildProviderShareRows(
      catalog,
      snapshot,
      settingsState.settings.providers[0],
      settingsState.settings,
      NOW,
    );

    expect(rows[0]).toMatchObject({ trailing: 'Not started' });
  });

  it('draws the trend as 30 days, oldest first, with idle days filled in', () => {
    const day = (offset: number) => {
      const date = new Date(NOW);
      date.setDate(date.getDate() - offset);
      return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
    };
    const snapshot = structuredClone(required(codexState.snapshot));
    // The backend sends only days with usage, newest first.
    snapshot.usage.daily = [0, 2, 29].map((offset) => ({
      date: day(offset),
      tokens: 100 + offset,
      estimatedCostUsd: null,
      estimateComplete: true,
    }));
    const rows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      settingsState.settings.providers[0],
      settingsState.settings,
      NOW,
    );

    const trend = required(rows.find((row) => row.kind === 'trend'));
    expect(trend.kind === 'trend' && trend.daily.map((point) => point.tokens)).toEqual(
      Array.from({ length: 30 }, (_, index) => ({ 0: 129, 27: 102, 29: 100 })[index] ?? 0),
    );
  });
});

describe('share card markers', () => {
  // The card content spans x = 30 to 330; the first quota bar starts at y = 86.
  const LEFT = 30;
  const RIGHT = 330;

  function quotaRow(
    quota: Partial<QuotaWindow>,
    elapsed: number | null = 0.5,
    settings: Partial<AppSettings> = {},
  ) {
    const snapshot = structuredClone(required(codexState.snapshot));
    const base = { ...snapshot.quotas[0], ...quota };
    snapshot.quotas[0] = {
      ...base,
      resetsAt:
        elapsed === null
          ? null
          : new Date(NOW + base.periodSeconds * 1000 * (1 - elapsed)).toISOString(),
    };
    return buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      settingsState.settings.providers[0],
      { ...settingsState.settings, ...settings },
      NOW,
    )[0];
  }

  function draw(rows: ShareRow[]) {
    const canvas = stubCanvas();
    renderProviderShareCard(providerCatalogIndex, { providerId: 'codex', plan: null, rows });
    const flames = canvas.context.fill.mock.calls.filter(([path]) => path?.d === FLAME_ICON_PATH);
    // The first row puts its flame 12px below the row top, at y = 55.
    const flameStarts = canvas.context.translate.mock.calls
      .filter(([, y]) => y === 67)
      .map(([x]) => x as number);
    const ticks = canvas.context.roundRect.mock.calls.filter(
      ([, , width, height]) => width === 2 && height === 9,
    );
    const text = (value: string) => required(canvas.texts.find((item) => item.text === value));
    return { ...canvas, flames, flameStarts, ticks, text };
  }

  it.each([
    { name: 'running out before the reset', usedPercent: 60, elapsed: 0.5, flames: 1 },
    { name: 'spent', usedPercent: 100, elapsed: 0.5, flames: 1 },
    { name: 'close to the limit', usedPercent: 46, elapsed: 0.5, flames: 0 },
    { name: 'healthy', usedPercent: 30, elapsed: 0.5, flames: 0 },
    { name: 'without a projection', usedPercent: 95, elapsed: null, flames: 0 },
  ])('draws the flame only for a quota $name', ({ usedPercent, elapsed, flames }) => {
    expect(draw([quotaRow({ usedPercent }, elapsed)]).flames).toHaveLength(flames);
  });

  it('puts the flame beside the pace text', () => {
    const card = draw([quotaRow({ usedPercent: 60 })]);
    const pace = required(card.texts.find((item) => item.text.startsWith('Limit ')));

    expect(pace.end).toBe(RIGHT);
    expect(card.flameStarts).toEqual([pace.start - 15]);
  });

  it('draws the flame alone when the run-out time lands on the reset', () => {
    const card = draw([quotaRow({ usedPercent: 50 })]);

    expect(card.flames).toHaveLength(1);
    expect(card.flameStarts).toEqual([RIGHT - 12]);
  });

  it.each([
    { usageDisplay: 'left' as const, x: LEFT + 0.75 * 300 - 1 },
    { usageDisplay: 'used' as const, x: LEFT + 0.25 * 300 - 1 },
  ])('puts the even-pace tick on the $usageDisplay scale', ({ usageDisplay, x }) => {
    const card = draw([quotaRow({ usedPercent: 30 }, 0.25, { usageDisplay })]);

    expect(card.ticks).toEqual([[x, 84, 2, 9, 1]]);
  });

  it('keeps the tick inside the bar at the end of the period', () => {
    const card = draw([quotaRow({ usedPercent: 95 }, 1 - 1e-6, { usageDisplay: 'used' })]);

    expect(card.ticks).toEqual([[RIGHT - 2, 84, 2, 9, 1]]);
  });

  it.each([
    { name: 'healthy pace, pacing on demand', usedPercent: 30, always: false, ticks: 0 },
    { name: 'healthy pace, pacing always shown', usedPercent: 30, always: true, ticks: 1 },
    { name: 'spent quota', usedPercent: 100, always: true, ticks: 0 },
    { name: 'unused quota', usedPercent: 0, always: true, ticks: 0 },
  ])('draws the tick like the dashboard: $name', ({ usedPercent, always, ticks }) => {
    const card = draw([quotaRow({ usedPercent }, 0.5, { alwaysShowPacing: always })]);

    expect(card.ticks).toHaveLength(ticks);
  });

  it('writes "estimated" after the label of an estimated amount only', () => {
    const rows = buildProviderShareRows(
      providerCatalogIndex,
      required(codexState.snapshot),
      { ...settingsState.settings.providers[0], expanded: true },
      settingsState.settings,
      NOW,
    );
    const card = draw(rows);
    const marks = card.texts.filter((item) => item.text === 'estimated');

    expect(marks).toHaveLength(1);
    expect(marks[0].y).toBe(card.text('Extra Usage').y);
    expect(marks[0].start).toBe(card.text('Extra Usage').end + 6);
  });

  it('writes "estimated" on an estimated quota', () => {
    expect(draw([quotaRow({ estimated: true })]).drawn).toContain('estimated');
    expect(draw([quotaRow({ estimated: false })]).drawn).not.toContain('estimated');
  });

  it('shortens a long quota label before the estimate note, flame, and pace text', () => {
    const card = draw([
      quotaRow({
        label: 'An unreasonably long quota label that cannot possibly fit',
        usedPercent: 60,
        estimated: true,
      }),
    ]);
    const label = required(card.texts.find((item) => item.text.startsWith('An unreasonably')));

    expect(label.text).toMatch(/…$/);
    expect(card.text('estimated').start).toBeGreaterThanOrEqual(label.end);
    expect(card.flameStarts[0]).toBeGreaterThanOrEqual(card.text('estimated').end + 8);
  });

  it('shortens the value of an estimated row before it reaches the note', () => {
    const card = draw([
      {
        kind: 'text',
        label: 'A very long estimated amount label',
        value: 'an equally long value that needs every pixel it can get',
        condensed: false,
        estimated: true,
      },
    ]);
    const value = required(card.texts.find((item) => item.text.startsWith('an equally')));

    expect(value.text).toMatch(/…$/);
    expect(value.start).toBeGreaterThanOrEqual(card.text('estimated').end + 8);
  });
});

describe('share card layout', () => {
  it('uses the authored width and 4x export scale', () => {
    expect(SHARE_CARD_WIDTH).toBe(360);
    expect(SHARE_CARD_SCALE).toBe(4);
  });

  it('aspect-fits non-100 provider viewBoxes in exported headers', () => {
    expect(providerIconPlacement('codex', 16, 16, 22)).toEqual({
      x: 16,
      y: 16,
      scale: 0.22,
    });
    expect(providerIconPlacement('devin', 16, 16, 22)).toEqual({
      x: 17.32,
      y: 16,
      scale: 0.44,
    });
    const opencode = providerIconPlacement('opencode', 16, 16, 22);
    expect(opencode.x).toBeCloseTo(18.2);
    expect(opencode.y).toBe(16);
    expect(opencode.scale).toBeCloseTo(22 / 30);
  });

  it('exports only the provider rows visible on the dashboard', () => {
    const snapshot = required(codexState.snapshot);
    const settings = settingsState.settings;
    const collapsed = settings.providers[0];
    const collapsedRows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      collapsed,
      settings,
      Date.now(),
    );

    expect(collapsedRows.map((row) => row.kind)).toEqual(['quota', 'quota', 'trend']);

    const expandedRows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      { ...collapsed, expanded: true },
      settings,
      Date.now(),
    );
    expect(expandedRows.map((row) => row.kind)).toEqual([
      'quota',
      'quota',
      'trend',
      'quota',
      'quota',
      'text',
      'text',
      'text',
      'text',
      'text',
    ]);
    expect(expandedRows.slice(-3)).toMatchObject([
      { condensed: true },
      { condensed: true },
      { condensed: true },
    ]);
  });

  it('marks partial USD in provider usage rows without changing token totals', () => {
    const snapshot = structuredClone(required(codexState.snapshot));
    snapshot.usage.today = {
      tokens: 500,
      estimatedCostUsd: 0.03,
      costEstimated: true,
      estimateComplete: false,
      unknownModels: ['future-unpriced-model'],
    };
    const rows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      { ...settingsState.settings.providers[0], expanded: true },
      settingsState.settings,
      Date.now(),
    );

    expect(rows.find((row) => row.kind === 'text' && row.label === 'Today')).toMatchObject({
      value: '$0.03 partial · 500 tokens',
    });

    snapshot.usage.today.estimatedCostUsd = null;
    const noCostRows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      { ...settingsState.settings.providers[0], expanded: true },
      settingsState.settings,
      Date.now(),
    );
    expect(noCostRows.find((row) => row.kind === 'text' && row.label === 'Today')).toMatchObject({
      value: '500 tokens · cost unavailable',
    });
  });

  it('keeps provider notices in exported cards', () => {
    const snapshot = structuredClone(required(codexState.snapshot));
    snapshot.notices = [
      {
        id: 'rateLimited',
        title: 'Live usage paused',
        message: 'Retrying in about 5 minutes',
        tone: 'warning',
      },
    ];
    const rows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      settingsState.settings.providers[0],
      settingsState.settings,
      Date.now(),
    );

    expect(rows[0]).toMatchObject({
      kind: 'text',
      label: 'Live usage paused',
      value: 'Retrying in about 5 minutes',
    });
  });

  it('keeps provider-supplied count units in exported quota rows', () => {
    const snapshot = structuredClone(required(codexState.snapshot));
    snapshot.quotas[0] = {
      ...snapshot.quotas[0],
      format: 'count',
      usedPercent: 25,
      usedValue: 25,
      limitValue: 100,
      unit: 'searches',
    };

    const rows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      settingsState.settings.providers[0],
      settingsState.settings,
      Date.now(),
    );

    expect(rows[0]).toMatchObject({ kind: 'quota', reading: '75 searches left' });
  });

  it('keeps the provider currency in exported amount rows', () => {
    const snapshot = structuredClone(required(codexState.snapshot));
    snapshot.quotas[0] = {
      ...snapshot.quotas[0],
      format: 'dollars',
      usedPercent: 25,
      usedValue: 12.5,
      limitValue: 50,
      currency: 'EUR',
    };

    const rows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      settingsState.settings.providers[0],
      settingsState.settings,
      Date.now(),
    );

    expect(rows[0]).toMatchObject({ kind: 'quota', reading: '€37.50 left' });
  });

  it('omits pacing copy for an unused non-session quota', () => {
    const now = Date.parse('2026-08-12T12:00:00Z');
    const snapshot = structuredClone(required(codexState.snapshot));
    snapshot.quotas[1] = {
      ...snapshot.quotas[1],
      usedPercent: 0,
      resetsAt: new Date(now + (snapshot.quotas[1].periodSeconds * 1000) / 2).toISOString(),
    };
    const rows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      settingsState.settings.providers[0],
      { ...settingsState.settings, alwaysShowPacing: true },
      now,
    );

    expect(rows.find((row) => row.kind === 'quota' && row.label === 'Weekly')).toMatchObject({
      paceLabel: null,
    });
  });

  it('exports customizable status metrics as text rows', () => {
    const catalog = new ProviderCatalogIndex({
      providers: [
        {
          id: 'grok',
          displayName: 'Grok',
          shortName: 'G',
          fallbackEnabled: false,
          localUsageSourceNote: null,
          links: [],
          metrics: [
            {
              id: 'grok.payAsYouGo',
              label: 'Extra Usage',
              source: { kind: 'status', sourceId: 'payAsYouGo' },
              pinnable: true,
              defaultEnabled: true,
              defaultSection: 'alwaysVisible',
              defaultPinned: true,
              tray: { shortLabel: 'E', suffix: null },
            },
          ],
        },
      ],
    });
    const snapshot: ProviderSnapshot = {
      providerId: 'grok',
      plan: null,
      quotas: [],
      valueMetrics: [],
      statusMetrics: [
        {
          id: 'payAsYouGo',
          label: 'Extra Usage',
          text: '2500 cap',
          tone: 'positive',
        },
      ],
      notices: [],
      usage: { today: null, yesterday: null, last30Days: null, daily: [], unknownModels: [] },
      warnings: [],
      refreshedAt: '2026-07-18T00:00:00Z',
    };
    const layout: ProviderLayout = {
      id: 'grok',
      enabled: true,
      detected: true,
      expanded: false,
      metrics: [
        {
          id: 'grok.payAsYouGo',
          enabled: true,
          section: 'alwaysVisible',
          pinned: true,
        },
      ],
    };

    expect(
      buildProviderShareRows(catalog, snapshot, layout, settingsState.settings, Date.now()),
    ).toEqual([{ kind: 'text', label: 'Extra Usage', value: '2500 cap', condensed: false }]);
  });

  it('keeps always-visible rows ahead of expanded rows like the dashboard', () => {
    const snapshot = required(codexState.snapshot);
    const settings = settingsState.settings;
    const layout = settings.providers[0];
    const metric = (id: string) => required(layout.metrics.find((item) => item.id === id));
    const interleaved = {
      ...layout,
      expanded: true,
      metrics: [
        metric('codex.today'),
        metric('codex.session'),
        metric('codex.yesterday'),
        metric('codex.weekly'),
      ],
    };

    const rows = buildProviderShareRows(
      providerCatalogIndex,
      snapshot,
      interleaved,
      settings,
      Date.now(),
    );
    expect(rows.map((row) => row.label)).toEqual(['Session', 'Weekly', 'Today', 'Yesterday']);
  });

  it('grows provider exports with content instead of enforcing a minimum canvas', () => {
    const settings = settingsState.settings;
    const layout = { ...settings.providers[0], expanded: true };
    const rows = buildProviderShareRows(
      providerCatalogIndex,
      required(codexState.snapshot),
      layout,
      settings,
      Date.now(),
    );

    expect(providerShareCardHeight(rows)).toBeGreaterThan(
      providerShareCardHeight(rows.slice(0, 1)),
    );
    expect(providerShareCardHeight([])).toBeLessThan(providerShareCardHeight(rows));
  });

  it('keeps the Total Spend export at its authored size', () => {
    expect(TOTAL_SPEND_GEOMETRY).toMatchObject({ width: 320, legendGap: 18 });
    expect(totalSpendShareCardHeight()).toBe(187);
  });

  it('shares the same geometry source with the live Total Spend card', () => {
    expect(totalSpendSource).toContain("import { TOTAL_SPEND_GEOMETRY } from './shareCard';");
    expect(totalSpendSource).toContain('--total-switcher-height:');
    expect(totalSpendSource).toContain('--total-ring-size:');
    expect(totalSpendSource).toContain('ringSectorPath(segment, TOTAL_SPEND_GEOMETRY)');
  });

  it('does not add a title, selected-period caption, or marketing footer to Total Spend', () => {
    const { context, drawn } = stubCanvas();

    const canvas = renderTotalSpendShareCard(providerCatalogIndex, {
      projection: {
        slices: [
          {
            id: 'codex',
            value: 12,
            period: {
              tokens: 1_000_000,
              estimatedCostUsd: 12,
              costEstimated: true,
              estimateComplete: true,
            },
          },
        ],
        centerValue: 12,
        costEstimated: true,
        estimateComplete: true,
      },
      metric: 'cost',
      period: 'last30Days',
    });

    expect(canvas.width).toBe(TOTAL_SPEND_GEOMETRY.width * SHARE_CARD_SCALE);
    expect(canvas.height).toBe(totalSpendShareCardHeight() * SHARE_CARD_SCALE);
    expect(drawn).toEqual(
      expect.arrayContaining(['Today', 'Yesterday', '30 Days', 'Codex', 'dollars']),
    );
    const [arc] = spendRingArcs([{ id: 'codex', value: 12 }]);
    expect(context.fill).toHaveBeenCalledWith(
      expect.objectContaining({ d: ringSectorPath(arc, TOTAL_SPEND_GEOMETRY) }),
    );
    for (const text of ['Cost', 'Last 30 Days', 'Monitor Your AI Subscriptions with Quotametro']) {
      expect(drawn).not.toContain(text);
    }

    drawn.length = 0;
    renderTotalSpendShareCard(providerCatalogIndex, {
      projection: {
        slices: [
          {
            id: 'codex',
            value: 0.03,
            period: {
              tokens: 500,
              estimatedCostUsd: 0.03,
              costEstimated: true,
              estimateComplete: false,
            },
          },
        ],
        centerValue: 0.03,
        costEstimated: true,
        estimateComplete: false,
      },
      metric: 'cost',
      period: 'today',
    });
    expect(drawn).toEqual(expect.arrayContaining(['partial dollars', '$0.03 partial']));

    drawn.length = 0;
    renderTotalSpendShareCard(providerCatalogIndex, {
      projection: {
        slices: [],
        centerValue: null,
        costEstimated: false,
        estimateComplete: false,
      },
      metric: 'costPerMillion',
      period: 'today',
    });
    expect(drawn).toContain('Cost/MTok unavailable: some usage is unpriced');
  });
});
