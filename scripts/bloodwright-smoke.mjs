import assert from 'node:assert/strict';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [binary, packageDir] = process.argv.slice(2);
if (!binary || !packageDir) {
  throw new Error('Usage: node scripts/bloodwright-smoke.mjs VIXEN BLOODWRIGHT_NPM_PREFIX');
}

const fromPrefix = createRequire(resolve(packageDir, 'package.json'));
const { SessionManager } = await import(
  pathToFileURL(fromPrefix.resolve('bloodwright-core/session')).href
);
const sessions = new SessionManager();
let loads = 0;
const fixture = createServer((request, response) => {
  if (request.url !== '/probe.html') {
    response.writeHead(404).end();
    return;
  }
  response.writeHead(200, {
    'Cache-Control': 'no-store',
    'Content-Type': 'text/html; charset=utf-8',
  });
  response.end(`<title>Vixen Bloodwright ${++loads}</title><h1>Local page</h1>`);
});

try {
  fixture.listen(0, '127.0.0.1');
  await once(fixture, 'listening');
  const url = `http://127.0.0.1:${fixture.address().port}/probe.html`;
  const timeout = 10000;
  const opened = await sessions.open({
    engine: 'blood', executablePath: resolve(binary), timeout, url,
  });
  assert.equal(opened.url, url);
  assert.equal(opened.title, 'Vixen Bloodwright 1');

  const reloaded = await sessions.reload({ timeout });
  assert.equal(reloaded.url, url);
  assert.equal(reloaded.title, 'Vixen Bloodwright 2');

  const { base64 } = await sessions.screenshot({ timeout });
  assert.equal(Buffer.from(base64, 'base64').subarray(0, 8).toString('hex'), '89504e470d0a1a0a');
  console.log('Bloodwright: managed launch, live navigation, reload, and PNG passed');
} finally {
  try {
    await sessions.closeAll();
  } finally {
    await new Promise(resolve => fixture.close(resolve));
  }
}
