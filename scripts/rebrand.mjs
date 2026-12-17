// Termy → MoonTerm, FoolMoon's terminal. Run once in the repository's root: node scripts/rebrand.mjs
// MoonTerm is the desktop terminal (Windows first) with its core, PTY and CLI. The original's iOS, macOS (Swift), web, SDK and
// WASM/FFI products, its site and its store packaging are its own and left out. The original's copyright stays (LICENSE, NOTICE).
import { existsSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

for (const d of ['ios', 'next', 'remote', 'website', 'packages', 'sdk', 'packaging', 'flake.nix', 'flake.lock', 'crates/wasm', 'crates/engine_ffi',
  'AGENTS.md', 'CLAUDE.md', 'docs/agents', 'docs/libtermy.md', 'scripts/aur', 'scripts/build-dmg.sh', 'scripts/build-dmg-signed.sh', 'scripts/fetch-sparkle.sh',
  'assets/termy-readme-hero.png', 'assets/termy-readme-hero-v2.png', 'assets/termy_old_icon.png'])
  rmSync(d, { recursive: true, force: true });

// files and folders whose names carry the old name, deepest first
const all = d => readdirSync(d).flatMap(n => n === '.git' || n === 'target' ? [] : [join(d, n), ...(statSync(join(d, n)).isDirectory() ? all(join(d, n)) : [])]);
for (const p of all('.').sort((a, b) => b.length - a.length)) {
  const base = p.split(/[\\/]/).pop();
  if (/termy/i.test(base)) renameSync(p, p.slice(0, p.length - base.length) + base.replace(/Termy/g, 'MoonTerm').replace(/termy/g, 'moonterm').replace(/TERMY/g, 'MOONTERM'));
}

const words = [
  // where it came from and where it goes now
  [/https?:\/\/(?:www\.)?termy\.sh\/schemas\/([\w.-]+)/g, 'https://raw.githubusercontent.com/zaorenn/moonterm/main/assets/schemas/$1'],
  [/https?:\/\/(?:www\.)?termy\.sh[\w/#.?=-]*/g, 'https://github.com/zaorenn/moonterm'],
  [/lassejlv\/termy/g, 'zaorenn/moonterm'],
  [/@termysh/g, '@moonterm'],
  [/Termy/g, 'MoonTerm'], [/TERMY/g, 'MOONTERM'], [/termy/g, 'moonterm'],
];
const text = /\.(rs|toml|md|json|js|ts|html|css|mjs|py|sh|ps1|yml|yaml|svg|txt|lock|nsi|iss|desktop|xml|plist|rc|manifest|bash|fish|zsh|h|c|cpp|hpp|swift|wflow|nemo_action|ini|cfg|conf|vbs|bat|cmd)$|justfile$/;
const keep = new Set(['.git', 'target', 'LICENSE', 'NOTICE', 'rebrand.mjs']);
const files = d => readdirSync(d).flatMap(n => keep.has(n) ? [] : statSync(join(d, n)).isDirectory() ? files(join(d, n)) : [join(d, n)]);
let changed = 0;
for (const f of files('.')) {
  if (!text.test(f)) continue;
  const was = readFileSync(f, 'utf8');
  let s = was;
  for (const [a, b] of words) s = s.replace(a, b);
  if (s !== was) { writeFileSync(f, s); changed++; }
}
// the workspace keeps the desktop app, its core, the PTY and the CLI
let c = readFileSync('Cargo.toml', 'utf8');
c = c.replace(/\s*"crates\/(wasm|engine_ffi)",/g, '');
writeFileSync('Cargo.toml', c);
console.log(`${changed} files`);
