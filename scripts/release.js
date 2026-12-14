import { execFileSync } from 'node:child_process';
import fs from 'node:fs';

const level = process.argv[2];
if (!['patch', 'minor', 'major'].includes(level)) {
  console.error('Usage: pnpm release <patch|minor|major>');
  process.exit(1);
}

const run = (cmd, ...args) => execFileSync(cmd, args, { encoding: 'utf8' }).trim();
const root = new URL('../', import.meta.url);
const file = (path) => new URL(path, root);

if (run('git', 'status', '--porcelain')) throw new Error('The working tree is not clean.');
run('git', 'switch', 'main');
run('git', 'pull', '--ff-only');

const current = JSON.parse(fs.readFileSync(file('package.json'), 'utf8')).version;
const [major, minor, patch] = current.split('.').map(Number);
const next = {
  major: `${major + 1}.0.0`,
  minor: `${major}.${minor + 1}.0`,
  patch: `${major}.${minor}.${patch + 1}`,
}[level];

const replace = (path, pattern) => {
  const text = fs.readFileSync(file(path), 'utf8');
  const updated = text.replace(pattern, `$1${next}$2`);
  if (updated === text) throw new Error(`Could not update the version in ${path}.`);
  fs.writeFileSync(file(path), updated);
};

const branch = `chore/release-v${next}`;
run('git', 'switch', '-c', branch);
replace('package.json', /("version":\s*")[^"]+(")/);
replace('src-tauri/tauri.conf.json', /("version":\s*")[^"]+(")/);
replace('src-tauri/Cargo.toml', /(\[package\][\s\S]*?^version\s*=\s*")[^"]+(")/m);
replace('src-tauri/Cargo.lock', /(name = "quotametro"\r?\nversion = ")[^"]+(")/);
run('node', 'scripts/check/versions.js', `v${next}`);

const title = `chore(release): bump version to ${next}`;
run('git', 'commit', '--all', '--message', title);
run('git', 'push', '--set-upstream', 'origin', branch);
const url = run(
  'gh',
  'pr',
  'create',
  '--base',
  'main',
  '--title',
  title,
  '--body',
  `Bump Quotametro from ${current} to ${next}. Merging tags \`v${next}\` and starts the release.`,
);
console.log(`Release pull request for v${next}: ${url}`);
