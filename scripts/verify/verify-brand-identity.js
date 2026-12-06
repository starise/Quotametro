import { execFileSync } from 'node:child_process';
import fs from 'node:fs';

const root = new URL('../../', import.meta.url);
const exists = (path) => fs.existsSync(new URL(path, root));
const read = (path) => fs.readFileSync(new URL(path, root), 'utf8');
const readJson = (path) => JSON.parse(read(path));

const PRODUCT = 'Quotametro';
const SLUG = 'quotametro';
const IDENTIFIER = 'com.andreabrandi.quotametro';
const REPOSITORY = 'https://github.com/starise/Quotametro';
const UPDATE_PREFIX = `${REPOSITORY}/releases/latest/download/`;
const RELEASE_URL = `${REPOSITORY}/releases/latest`;
const SUPPLEMENT_PATH = 'src-tauri/resources/pricing_supplement.json';
const SUPPLEMENT_URL = `https://raw.githubusercontent.com/starise/Quotametro/main/${SUPPLEMENT_PATH}`;
const SIGN_SCRIPT = `${SLUG}-sign-windows.cmd`;

const failures = [];
const expect = (condition, message) => {
  if (!condition) failures.push(message);
};
const expectEqual = (actual, expected, label) =>
  expect(
    actual === expected,
    `${label} must be ${JSON.stringify(expected)}, found ${JSON.stringify(actual)}.`,
  );
const rustConst = (source, name) =>
  source.match(new RegExp(`const ${name}: &str =\\s*"([^"]*)"`))?.[1];

const tauri = readJson('src-tauri/tauri.conf.json');
expectEqual(tauri.productName, PRODUCT, 'tauri.conf.json productName');
expectEqual(tauri.identifier, IDENTIFIER, 'tauri.conf.json identifier');
expectEqual(tauri.app?.windows?.[0]?.title, PRODUCT, 'Main window title');

const packageJson = readJson('package.json');
expectEqual(packageJson.name, SLUG, 'package.json name');

const cargo = read('src-tauri/Cargo.toml');
expectEqual(
  cargo.match(/\[package\][\s\S]*?^name\s*=\s*"([^"]+)"/m)?.[1],
  SLUG,
  'Cargo package name',
);
expectEqual(
  cargo.match(/\[lib\][\s\S]*?^name\s*=\s*"([^"]+)"/m)?.[1],
  `${SLUG}_lib`,
  'Cargo library name',
);
expect(
  read('src-tauri/src/main.rs').includes(`${SLUG}_lib::run()`),
  `src-tauri/src/main.rs must start ${SLUG}_lib.`,
);

const endpoints = [
  ...(tauri.plugins?.updater?.endpoints ?? []),
  ...(readJson('src-tauri/tauri.macos.conf.json').plugins?.updater?.endpoints ?? []),
];
expect(endpoints.length > 0, 'At least one updater endpoint must be configured.');
for (const endpoint of endpoints) {
  expect(
    endpoint.startsWith(UPDATE_PREFIX),
    `Updater endpoint ${endpoint} must start with ${UPDATE_PREFIX}.`,
  );
}
expectEqual(rustConst(read('src-tauri/src/updates.rs'), 'RELEASE_URL'), RELEASE_URL, 'RELEASE_URL');
expectEqual(
  rustConst(read('src-tauri/src/pricing/store.rs'), 'SUPPLEMENT_URL'),
  SUPPLEMENT_URL,
  'SUPPLEMENT_URL',
);
expect(exists(SUPPLEMENT_PATH), `The pricing supplement must exist at ${SUPPLEMENT_PATH}.`);

// Identifiers derived from the bundle identifier and product name.
const application = read('src-tauri/src/lib.rs');
expect(application.includes(`.join("${SLUG}.db")`), `The database file must be ${SLUG}.db.`);
expect(
  application.includes(`TrayIconBuilder::with_id("${SLUG}-tray")`),
  `The tray id must be ${SLUG}-tray.`,
);
expectEqual(
  rustConst(read('src-tauri/src/tray_presentation.rs'), 'TRAY_ID'),
  `${SLUG}-tray`,
  'Tray presentation TRAY_ID',
);
expectEqual(
  rustConst(read('src-tauri/src/providers/api_key.rs'), 'SERVICE'),
  `${IDENTIFIER}.api-key`,
  'API key credential service',
);
const credentialStore = read('src-tauri/src/providers/credential_store.rs');
expect(
  credentialStore.includes(`create_collection("${PRODUCT}", "default")`),
  `The Secret Service collection must be ${PRODUCT}.`,
);
const autostart = read('src-tauri/src/xdg_autostart.rs');
expectEqual(
  rustConst(autostart, 'DESKTOP_FILE'),
  `${IDENTIFIER}.desktop`,
  'XDG autostart desktop file',
);
expect(
  autostart.includes(`Icon=${IDENTIFIER}\\n`),
  `The XDG desktop entry icon must be ${IDENTIFIER}.`,
);
expect(
  read('src-tauri/src/notifications.rs').includes('app_id(&app.config().identifier)'),
  'Notifications must use the bundle identifier as their app id.',
);
const logging = read('src-tauri/src/logging.rs');
expect(logging.includes(`.join("${SLUG}.log")`), `The log file must be ${SLUG}.log.`);

// Outbound HTTP clients identify as the product; environment variables use its prefix.
const userAgents = [];
const scanRust = (directory) => {
  for (const entry of fs.readdirSync(new URL(directory, root), { withFileTypes: true })) {
    const path = `${directory}/${entry.name}`;
    if (entry.isDirectory()) scanRust(path);
    else if (entry.name.endsWith('.rs')) {
      const source = read(path);
      for (const match of source.matchAll(
        /concat!\("([^"/]+)\/", env!\("CARGO_PKG_VERSION"\)\)/g,
      )) {
        userAgents.push([path, match[1]]);
      }
    }
  }
};
scanRust('src-tauri/src');
expect(userAgents.length > 0, 'Provider clients must send a product user agent.');
for (const [path, product] of userAgents) {
  expectEqual(product, PRODUCT, `User agent product in ${path}`);
}

// Release-only scripts: Windows signing and platform smoke.
const signing = readJson('src-tauri/tauri.windows-signing.conf.json');
expect(
  signing.bundle?.windows?.signCommand?.args?.includes(SIGN_SCRIPT),
  `The Windows sign command must run ${SIGN_SCRIPT}.`,
);
expect(exists(`.github/scripts/${SIGN_SCRIPT}`), `.github/scripts/${SIGN_SCRIPT} must exist.`);
const windowsSmoke = read('.github/actions/platform-smoke/scripts/windows.ps1');
expect(
  windowsSmoke.includes(`'${PRODUCT}\\${PRODUCT}.exe'`) &&
    windowsSmoke.includes(`'${PRODUCT}\\logs\\${SLUG}.log'`),
  'The Windows smoke script must look for the renamed binary and log.',
);
const macosSmoke = read('.github/actions/platform-smoke/scripts/macos.sh');
expect(
  macosSmoke.includes(`${PRODUCT}.app`) && macosSmoke.includes(`Contents/MacOS/${SLUG}`),
  'The macOS smoke script must launch the renamed app bundle.',
);

// The upstream name may only appear where Quotametro credits or reproduces upstream material.
// Built from parts so this script does not match itself. Each line rule allows only lines that
// contain its exact text.
const LEGACY_NAME = ['Open', 'Quota'].join('');
const legacy = new RegExp(LEGACY_NAME, 'i');
const LEGACY_ALLOWED = [
  // The MIT license keeps the upstream copyright line unchanged.
  { path: 'LICENSE' },
  // The README credits the upstream project Quotametro was forked from.
  {
    path: 'README.md',
    line: `href="https://github.com/deviffyy/${LEGACY_NAME}">${LEGACY_NAME}</a>`,
  },
  // Cached pricing fixtures record supplement URLs from the upstream repository.
  {
    path: 'src-tauri/src/pricing/store.rs',
    line: `https://raw.githubusercontent.com/deviffyy/${LEGACY_NAME}/main/`,
  },
  // The imported mark generator and SVGs keep their original contents for the parity proof.
  { prefix: 'assets/brand/reference/' },
  // The Code of Conduct enforcement contact stays until a Quotametro address exists.
  {
    path: 'CODE_OF_CONDUCT.md',
    line: `(mailto:${LEGACY_NAME.toLowerCase()}@proton.me)`,
  },
];
const allowedFile = (path) =>
  LEGACY_ALLOWED.some(
    (rule) => (rule.prefix && path.startsWith(rule.prefix)) || (rule.path === path && !rule.line),
  );
const allowedLine = (path, line) =>
  LEGACY_ALLOWED.some((rule) => rule.path === path && rule.line && line.includes(rule.line));

const tracked = execFileSync('git', ['ls-files', '-z'], { cwd: root, encoding: 'utf8' })
  .split('\0')
  .filter(Boolean);
for (const path of tracked) {
  if (allowedFile(path)) continue;
  expect(!legacy.test(path), `${path} must not name ${LEGACY_NAME} in its path.`);
  if (!exists(path)) continue;
  const bytes = fs.readFileSync(new URL(path, root));
  if (bytes.includes(0)) continue;
  bytes
    .toString('utf8')
    .split(/\r?\n/)
    .forEach((line, index) => {
      if (legacy.test(line) && !allowedLine(path, line)) {
        failures.push(`${path}:${index + 1} must not name ${LEGACY_NAME}.`);
      }
    });
}

if (failures.length > 0) {
  throw new Error(`Brand identity is inconsistent:\n- ${failures.join('\n- ')}`);
}

console.log(`${PRODUCT} brand identity (${IDENTIFIER}) is consistent.`);
