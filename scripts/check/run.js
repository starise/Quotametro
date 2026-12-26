// Runs the checks of the named groups, or all of them. Prints one line for each passing step and
// the output of the first one that fails.
import { spawnSync } from 'node:child_process';

const contracts = [
  'versions',
  'brand-identity',
  'command-contract',
  'model-contract',
  'provider-registry-contract',
  'single-instance-contract',
  'release-policy',
  'icons',
];
const cargo = (command, flags = '') =>
  `cargo ${command} --quiet --locked --manifest-path src-tauri/Cargo.toml --all-targets ${flags}`;

const groups = {
  repo: {
    'project contracts': contracts.map((name) => `node scripts/check/${name}.js`).join(' && '),
  },
  web: {
    lint: 'pnpm lint',
    types: 'pnpm typecheck',
    'frontend tests': 'pnpm test',
    'frontend build': 'pnpm build',
  },
  rust: {
    'Rust format': 'cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check',
    Clippy: cargo('clippy', '-- -D warnings'),
    'Rust tests': cargo('test'),
  },
};

const names = process.argv.length > 2 ? process.argv.slice(2) : Object.keys(groups);
for (const name of names) {
  if (!Object.hasOwn(groups, name)) {
    console.error(`Unknown check group: ${name}. Use ${Object.keys(groups).join(', ')}.`);
    process.exit(1);
  }
}

for (const [step, command] of names.flatMap((name) => Object.entries(groups[name]))) {
  if (process.stdout.isTTY) process.stdout.write(`...   ${step}\r`);
  const { status, stdout } = spawnSync(`(${command}) 2>&1`, {
    shell: true,
    encoding: 'utf8',
    maxBuffer: Number.POSITIVE_INFINITY,
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  if (status !== 0) {
    console.log(`FAIL  ${step}`);
    // svelte-check lists its warnings among the errors.
    console.log(stdout.replace(/^\d+ WARNING .*\n/gm, ''));
    process.exit(1);
  }
  const warnings = stdout.match(/ ([1-9]\d*) WARNINGS /)?.[1];
  console.log(`OK    ${step}${warnings ? ` (${warnings} warnings)` : ''}`);
}
