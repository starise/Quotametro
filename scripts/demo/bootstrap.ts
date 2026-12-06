// Demo data for the README GIF. `record.js` loads this page, so the panel renders the real UI
// with fixed, realistic usage instead of reading any provider.
import { emit } from '@tauri-apps/api/event';
import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import type {
  DailyUsage,
  MetricDefinition,
  MetricSection,
  ProviderCatalog,
  ProviderDefinition,
  ProviderViewState,
  QuotaWindow,
  SettingsViewState,
  UsageHistory,
  UsageViewState,
} from '../../src/lib/types';

const HOUR = 3_600_000;
const DAY = 24 * HOUR;
const now = Date.parse(new URLSearchParams(location.search).get('now') ?? '2026-12-02T15:00:00Z');

function metric(
  id: string,
  label: string,
  source: MetricDefinition['source'],
  section: MetricSection,
  enabled = true,
): MetricDefinition {
  return {
    id,
    label,
    source,
    pinnable: source.kind !== 'trend',
    defaultEnabled: enabled,
    defaultSection: section,
    defaultPinned: false,
    tray: null,
  };
}

const quota = (id: string, label: string, sourceId: string, section: MetricSection) =>
  metric(id, label, { kind: 'quota', sourceId, sessionWindow: false }, section);
const trend = (id: string) => metric(id, 'Usage Trend', { kind: 'trend' }, 'alwaysVisible');
const periods = (provider: string) => [
  metric(`${provider}.today`, 'Today', { kind: 'usage', period: 'today' }, 'onDemand'),
  metric(`${provider}.yesterday`, 'Yesterday', { kind: 'usage', period: 'yesterday' }, 'onDemand'),
  metric(`${provider}.last30`, 'Last 30 Days', { kind: 'usage', period: 'last30Days' }, 'onDemand'),
];

function provider(
  id: string,
  displayName: string,
  metrics: MetricDefinition[],
): ProviderDefinition {
  return {
    id,
    displayName,
    shortName: displayName.slice(0, 2),
    fallbackEnabled: false,
    localUsageSourceNote: `From your ${displayName} usage history (estimated)`,
    links: [],
    metrics,
  };
}

const catalog: ProviderCatalog = {
  apiKeyProviderIds: [],
  providers: [
    provider('claude', 'Claude', [
      {
        ...quota('claude.session', 'Session', 'session', 'alwaysVisible'),
        source: { kind: 'quota', sourceId: 'session', sessionWindow: true },
      },
      quota('claude.weekly', 'Weekly', 'weekly', 'alwaysVisible'),
      quota('claude.fable', 'Fable', 'fable', 'onDemand'),
      trend('claude.trend'),
      ...periods('claude'),
    ]),
    provider('codex', 'Codex', [
      quota('codex.session', 'Session', 'session', 'alwaysVisible'),
      quota('codex.weekly', 'Weekly', 'weekly', 'alwaysVisible'),
      trend('codex.trend'),
      ...periods('codex'),
    ]),
    provider('antigravity', 'Antigravity', [
      quota('antigravity.geminiWeekly', 'Weekly', 'geminiWeekly', 'alwaysVisible'),
      trend('antigravity.trend'),
      ...periods('antigravity'),
    ]),
  ],
};

function quotaWindow(
  id: string,
  label: string,
  usedPercent: number,
  resetsIn: number,
  periodSeconds: number,
): QuotaWindow {
  return {
    id,
    label,
    usedPercent,
    resetsAt: new Date(now + resetsIn).toISOString(),
    periodSeconds,
    format: 'percent',
    usedValue: null,
    limitValue: null,
    estimated: false,
  };
}

const SESSION = 5 * 3600;
const WEEK = 7 * 86400;

// A deterministic, uneven 30-day history so the trend bars look like real work.
function history(seed: number, costPerDay: number, tokensPerDollar: number): UsageHistory {
  const daily: DailyUsage[] = [];
  for (let day = 29; day >= 0; day -= 1) {
    const wave = 0.55 + 0.45 * Math.sin((day + seed) * 1.7) ** 2;
    const weekend = new Date(now - day * DAY).getUTCDay() % 6 === 0 ? 0.35 : 1;
    const cost = Math.round(costPerDay * wave * weekend * 100) / 100;
    daily.push({
      date: new Date(now - day * DAY).toISOString().slice(0, 10),
      tokens: Math.round(cost * tokensPerDollar),
      estimatedCostUsd: cost,
      estimateComplete: true,
    });
  }
  const period = (days: DailyUsage[]) => ({
    tokens: days.reduce((sum, day) => sum + day.tokens, 0),
    estimatedCostUsd:
      Math.round(days.reduce((sum, day) => sum + (day.estimatedCostUsd ?? 0), 0) * 100) / 100,
    costEstimated: true,
    estimateComplete: true,
  });
  return {
    today: period(daily.slice(-1)),
    yesterday: period(daily.slice(-2, -1)),
    last30Days: period(daily),
    daily,
    unknownModels: [],
  };
}

function state(
  providerId: string,
  plan: string,
  quotas: QuotaWindow[],
  usage: UsageHistory,
): ProviderViewState {
  return {
    source: 'live',
    refreshing: false,
    stale: false,
    error: null,
    errorKind: null,
    lastAttemptAt: null,
    snapshot: {
      providerId,
      plan,
      refreshedAt: new Date(now).toISOString(),
      warnings: [],
      quotas,
      valueMetrics: [],
      statusMetrics: [],
      notices: [],
      usage,
    },
  };
}

const usage: UsageViewState = {
  lastFullRefreshAt: new Date(now).toISOString(),
  providers: {
    claude: state(
      'claude',
      'Max',
      [
        quotaWindow('session', 'Session', 41, 3 * HOUR + 42 * 60_000, SESSION),
        quotaWindow('weekly', 'Weekly', 56, 3 * DAY + 9 * HOUR, WEEK),
        quotaWindow('fable', 'Fable', 31, 3 * DAY + 9 * HOUR, WEEK),
      ],
      history(1, 26, 480_000),
    ),
    codex: state(
      'codex',
      'Pro',
      [
        quotaWindow('session', 'Session', 18, 2 * HOUR + 10 * 60_000, SESSION),
        quotaWindow('weekly', 'Weekly', 34, 4 * DAY + 2 * HOUR, WEEK),
      ],
      history(4, 7, 560_000),
    ),
    antigravity: state(
      'antigravity',
      'Pro',
      [quotaWindow('geminiWeekly', 'Weekly', 47, 2 * DAY + 5 * HOUR, WEEK)],
      history(7, 15, 300_000),
    ),
  },
};

const settings: SettingsViewState = {
  settingsRevision: 0,
  accountRevision: 0,
  renamableProviderIds: [],
  notificationPermission: 'granted',
  integrationError: null,
  trayAvailable: true,
  platformSummary: null,
  settings: {
    schemaVersion: 7,
    providerNames: {},
    knownProviderIds: catalog.providers.map((entry) => entry.id),
    showTotalSpend: true,
    theme: 'system',
    density: 'compact',
    reduceAnimations: false,
    windowMode: 'popup',
    menuBarStyle: 'text',
    usageDisplay: 'left',
    resetDisplay: 'countdown',
    timeFormat: 'system',
    alwaysShowPacing: false,
    launchAtLogin: false,
    autoCheckUpdates: true,
    dismissedUpdateVersion: null,
    lastUpdateCheckAt: null,
    globalShortcut: null,
    logLevel: 'info',
    notifications: { almostOut: true, cuttingItClose: true, willRunOut: true },
    totalSpendMetric: 'cost',
    totalSpendPeriod: 'today',
    detectionNoticeDismissed: true,
    providers: catalog.providers.map((entry) => ({
      id: entry.id,
      enabled: true,
      detected: true,
      expanded: false,
      metrics: entry.metrics.map((definition) => ({
        id: definition.id,
        enabled: definition.defaultEnabled,
        section: definition.defaultSection,
        pinned: definition.defaultPinned,
      })),
    })),
  },
};

// Advances usage the way a live session does, so the GIF shows numbers moving.
function tick() {
  for (const entry of Object.values(usage.providers)) {
    const snapshot = entry.snapshot;
    if (!snapshot) continue;
    const today = snapshot.usage.today;
    const last30 = snapshot.usage.last30Days;
    const daily = snapshot.usage.daily.at(-1);
    const cost = snapshot.providerId === 'claude' ? 0.31 : 0.07;
    for (const period of [today, last30, daily]) {
      if (!period || period.estimatedCostUsd === null) continue;
      period.estimatedCostUsd = Math.round((period.estimatedCostUsd + cost) * 100) / 100;
      period.tokens += Math.round(cost * 480_000);
    }
    for (const quotaWindow of snapshot.quotas) {
      if (snapshot.providerId === 'claude' && quotaWindow.id !== 'fable') {
        quotaWindow.usedPercent += 1;
      }
    }
  }
  return emit('usage-state', structuredClone(usage));
}

declare global {
  interface Window {
    __QUOTAMETRO_DEMO__?: { tick: () => Promise<void> };
  }
}
window.__QUOTAMETRO_DEMO__ = { tick };

const panelHeight = () => window.innerHeight;
mockWindows('main');
mockIPC(
  (command, payload) => {
    const args = (payload ?? {}) as Record<string, unknown>;
    switch (command) {
      case 'get_bootstrap_state':
        return { usage: structuredClone(usage), settings, catalog };
      case 'get_app_settings':
        return settings;
      case 'save_app_settings':
        settings.settingsRevision += 1;
        settings.settings = args.settings as SettingsViewState['settings'];
        return settings;
      case 'refresh_usage':
      case 'refresh_provider_usage':
        return structuredClone(usage);
      case 'get_panel_resize_edge':
        return 'bottom';
      case 'get_panel_height_mode':
        return 'automatic';
      case 'get_panel_height_bounds':
        return { minimum: 240, maximum: 900 };
      case 'fit_panel_to_content':
        return true;
      case 'plugin:window|inner_size':
        return { width: 320, height: panelHeight() };
      case 'plugin:window|scale_factor':
        return 1;
      case 'check_for_updates':
        return {
          available: false,
          currentVersion: '0.1.0',
          version: null,
          body: null,
          installable: true,
          releaseUrl: 'https://github.com/starise/Quotametro/releases/latest',
        };
      default:
        return null;
    }
  },
  { shouldMockEvents: true },
);

await import('../../src/main.ts');
