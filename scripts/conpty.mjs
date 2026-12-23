// Puts Microsoft's newer console host (conpty.dll and OpenConsole.exe, MIT) beside moonterm.exe: node scripts/conpty.mjs <folder>
// The one inside Windows re-draws every line it passes on; this one hands text through, so long output is many times quicker
// (bench/ in zaorenn/foolmoon-launcher has the numbers). The files are held against the sums below; anything else is refused.
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';

const VERSION = '1.25.261218001', NAME = 'microsoft.windows.console.conpty';
const FILES = {
  'runtimes/win-x64/native/conpty.dll': '0942fb3251d93a0da10fdb14a67addd841ed884fa2e3198edebcf11a226d6a12',
  'build/native/runtimes/x64/OpenConsole.exe': 'df8593637a0609b291633c5652bdf887b3d7375c2e68194f56a6593525744980',
};
const to = process.argv[2];
if (!to) { console.error('where to? node scripts/conpty.mjs <folder>'); process.exit(1); }

const d = mkdtempSync(join(tmpdir(), 'moonterm-conpty-'));
try {
  const r = await fetch(`https://api.nuget.org/v3-flatcontainer/${NAME}/${VERSION}/${NAME}.${VERSION}.nupkg`);
  if (!r.ok) throw new Error(`the package did not come: ${r.status}`);
  writeFileSync(join(d, 'p.zip'), Buffer.from(await r.arrayBuffer()));
  // (Windows' own tar reads zip; the one of Git Bash does not)
  execFileSync(join(process.env.SystemRoot, 'System32', 'tar.exe'), ['-xf', 'p.zip', ...Object.keys(FILES)], { cwd: d });
  mkdirSync(to, { recursive: true });
  for (const [f, want] of Object.entries(FILES)) {
    const is = createHash('sha256').update(readFileSync(join(d, f))).digest('hex');
    if (is !== want) throw new Error(`${basename(f)} is not the file it should be: ${is}`);
    copyFileSync(join(d, f), join(to, basename(f)));
  }
  console.log(`console host ${VERSION} -> ${to}`);
} finally { rmSync(d, { recursive: true, force: true }); }
