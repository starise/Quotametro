const componentSources = Object.values(
  import.meta.glob<string>('../**/*.svelte', { query: '?raw', import: 'default', eager: true }),
);

function extractStyleBlocks(source: string): string[] {
  return Array.from(source.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g), (match) => match[1]);
}

export const coLocatedComponentCss = componentSources.flatMap(extractStyleBlocks).join('\n');
