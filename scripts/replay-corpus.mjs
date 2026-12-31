#!/usr/bin/env node
// Nightly Bloodwright/CDP + WebDriver BiDi deterministic offline replay corpus suite.
// Zero external npm dependencies (uses Node.js built-ins + global WebSocket/fetch).
//
// Usage: node scripts/replay-corpus.mjs [vixen-bin]
// Defaults to .tmp/vixen when omitted.

import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { inflateSync } from 'node:zlib';

const __dirname = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(__dirname, '..');
const corpusDir = join(repoRoot, 'corpus', 'replay');
const binary = resolve(process.argv[2] ?? join(repoRoot, '.tmp', 'vixen'));

if (!existsSync(binary)) {
  throw new Error(`Vixen binary not found: ${binary} (run ./scripts/dev.sh build-dev first)`);
}

const PNG_MAGIC_HEX = '89504e470d0a1a0a';

function paethPredictor(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  if (pb <= pc) return b;
  return c;
}

/**
 * Decode a PNG buffer, validate signature/dimensions, and compute pixel variance
 * + distinct RGBA color count to guarantee the screenshot is non-blank & non-monochrome.
 */
function inspectPngBuffer(buf, label) {
  assert.ok(buf.length > 64, `${label}: PNG too small (${buf.length} bytes)`);
  assert.equal(buf.subarray(0, 8).toString('hex'), PNG_MAGIC_HEX, `${label}: invalid PNG signature`);

  let width = 0;
  let height = 0;
  let bitDepth = 0;
  let colorType = 0;
  const idatParts = [];

  let off = 8;
  while (off + 8 <= buf.length) {
    const len = buf.readUInt32BE(off);
    const type = buf.subarray(off + 4, off + 8).toString('ascii');
    const dataStart = off + 8;
    const dataEnd = dataStart + len;
    assert.ok(dataEnd + 4 <= buf.length, `${label}: truncated PNG chunk ${type}`);
    if (type === 'IHDR') {
      width = buf.readUInt32BE(dataStart);
      height = buf.readUInt32BE(dataStart + 4);
      bitDepth = buf[dataStart + 8];
      colorType = buf[dataStart + 9];
    } else if (type === 'IDAT') {
      idatParts.push(buf.subarray(dataStart, dataEnd));
    } else if (type === 'IEND') {
      break;
    }
    off = dataEnd + 4;
  }

  assert.ok(width >= 100 && height >= 100, `${label}: unexpected PNG dimensions ${width}x${height}`);
  assert.equal(bitDepth, 8, `${label}: expected 8-bit PNG (got ${bitDepth})`);
  const bpp = colorType === 6 ? 4 : colorType === 2 ? 3 : colorType === 4 ? 2 : colorType === 0 ? 1 : 0;
  assert.ok(bpp >= 3, `${label}: expected RGB/RGBA PNG (colorType=${colorType})`);
  assert.ok(idatParts.length > 0, `${label}: PNG missing IDAT chunks`);

  const raw = inflateSync(Buffer.concat(idatParts));
  const stride = width * bpp;
  const expectedRaw = height * (stride + 1);
  assert.ok(raw.length >= expectedRaw, `${label}: inflated PNG too short (${raw.length} < ${expectedRaw})`);

  const prev = new Uint8Array(stride);
  const curr = new Uint8Array(stride);
  const distinctColors = new Set();
  let sampleCount = 0;
  let lumaSum = 0;
  let lumaSqSum = 0;
  const stepY = Math.max(1, Math.floor(height / 120));
  const stepX = Math.max(1, Math.floor(width / 160));

  for (let y = 0; y < height; y++) {
    const rowStart = y * (stride + 1);
    const filter = raw[rowStart];
    for (let i = 0; i < stride; i++) {
      const x = raw[rowStart + 1 + i];
      const a = i >= bpp ? curr[i - bpp] : 0;
      const b = prev[i];
      const c = i >= bpp ? prev[i - bpp] : 0;
      let v;
      if (filter === 0) v = x;
      else if (filter === 1) v = (x + a) & 0xff;
      else if (filter === 2) v = (x + b) & 0xff;
      else if (filter === 3) v = (x + ((a + b) >> 1)) & 0xff;
      else if (filter === 4) v = (x + paethPredictor(a, b, c)) & 0xff;
      else throw new Error(`${label}: unsupported PNG filter ${filter}`);
      curr[i] = v;
    }
    if (y % stepY === 0) {
      for (let px = 0; px < width; px += stepX) {
        const idx = px * bpp;
        const r = curr[idx];
        const g = curr[idx + 1];
        const b = curr[idx + 2];
        const rgb = (r << 16) | (g << 8) | b;
        if (distinctColors.size < 64) distinctColors.add(rgb);
        const luma = 0.299 * r + 0.587 * g + 0.114 * b;
        lumaSum += luma;
        lumaSqSum += luma * luma;
        sampleCount += 1;
      }
    }
    prev.set(curr);
  }

  const mean = lumaSum / Math.max(1, sampleCount);
  const variance = Math.max(0, lumaSqSum / Math.max(1, sampleCount) - mean * mean);
  assert.ok(distinctColors.size >= 3, `${label}: screenshot appears monochrome (${distinctColors.size} distinct colors)`);
  assert.ok(variance > 5.0, `${label}: screenshot pixel luminance variance too low (${variance.toFixed(2)})`);
  return { width, height, distinctColors: distinctColors.size, variance };
}

class JsonRpcWsClient {
  constructor(ws, mode) {
    this.ws = ws;
    this.mode = mode; // 'cdp' | 'bidi'
    this.nextId = 1;
    this.pending = new Map();
    this.events = [];
    ws.addEventListener('message', (evt) => {
      const msg = JSON.parse(String(evt.data));
      if (msg.id !== undefined && this.pending.has(msg.id)) {
        const { resolve: res, reject: rej } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (this.mode === 'cdp') {
          if (msg.error) rej(new Error(`CDP error ${msg.error.code}: ${msg.error.message}`));
          else res(msg.result ?? {});
        } else {
          if (msg.type === 'error') rej(new Error(`BiDi error ${msg.error}: ${msg.message}`));
          else res(msg.result ?? {});
        }
      } else if (msg.method) {
        this.events.push(msg);
      }
    });
  }

  static async connect(wsUrl, mode) {
    const ws = new WebSocket(wsUrl);
    await new Promise((res, rej) => {
      const onOpen = () => { ws.removeEventListener('error', onErr); res(); };
      const onErr = (err) => { ws.removeEventListener('open', onOpen); rej(new Error(`WebSocket connect failed (${wsUrl}): ${err?.message ?? err}`)); };
      ws.addEventListener('open', onOpen, { once: true });
      ws.addEventListener('error', onErr, { once: true });
    });
    return new JsonRpcWsClient(ws, mode);
  }

  clearEvents() {
    this.events.length = 0;
  }

  send(method, params = {}, sessionId = undefined) {
    const id = this.nextId++;
    const payload = { id, method, params };
    if (sessionId) payload.sessionId = sessionId;
    return new Promise((res, rej) => {
      const timer = setTimeout(() => {
        if (this.pending.delete(id)) {
          rej(new Error(`${this.mode.toUpperCase()} request timed out: ${method} (id=${id})`));
        }
      }, 20000);
      this.pending.set(id, {
        resolve: (val) => { clearTimeout(timer); res(val); },
        reject: (err) => { clearTimeout(timer); rej(err); },
      });
      this.ws.send(JSON.stringify(payload));
    });
  }

  close() {
    try { this.ws.close(); } catch {}
  }
}

function createCorpusServer() {
  return createServer((req, res) => {
    const url = new URL(req.url ?? '/', 'http://127.0.0.1');
    const name = url.pathname.replace(/^\/+/, '');
    if (!name || name.includes('..') || name.includes('/')) {
      res.writeHead(404, { 'Content-Type': 'text/plain' });
      res.end('not found');
      return;
    }
    const filePath = join(corpusDir, name);
    if (!existsSync(filePath)) {
      res.writeHead(404, { 'Content-Type': 'text/plain' });
      res.end('not found');
      return;
    }
    const html = readFileSync(filePath, 'utf8');
    res.writeHead(200, {
      'Content-Type': 'text/html; charset=utf-8',
      'Cache-Control': 'no-store',
    });
    res.end(html);
  });
}

async function spawnVixenDriver() {
  const proc = spawn(
    binary,
    ['serve', '--cdp', '--bidi', '--host', '127.0.0.1', '--port', '0', '--no-startup-window'],
    { stdio: ['ignore', 'pipe', 'pipe'] },
  );
  let stdoutBuf = '';
  let stderrBuf = '';
  let httpBase = null;
  let cdpWsUrl = null;

  await new Promise((res, rej) => {
    const timer = setTimeout(() => {
      rej(new Error(`Timed out waiting for vixen driver startup; stdout=${stdoutBuf} stderr=${stderrBuf}`));
    }, 20000);
    const maybeReady = () => {
      if (httpBase && cdpWsUrl) {
        clearTimeout(timer);
        res();
      }
    };
    proc.stdout.on('data', (chunk) => {
      stdoutBuf += chunk.toString('utf8');
      const m = stdoutBuf.match(/driver listening on (http:\/\/\S+)/);
      if (m) {
        httpBase = m[1];
        maybeReady();
      }
    });
    proc.stderr.on('data', (chunk) => {
      stderrBuf += chunk.toString('utf8');
      const m = stderrBuf.match(/DevTools listening on (ws:\/\/\S+)/);
      if (m) {
        cdpWsUrl = m[1];
        maybeReady();
      }
    });
    proc.once('exit', (code, sig) => {
      clearTimeout(timer);
      rej(new Error(`vixen exited early (code=${code}, sig=${sig}); stdout=${stdoutBuf} stderr=${stderrBuf}`));
    });
  });

  return { proc, httpBase, cdpWsUrl };
}

async function evalJs(cdp, sessionId, expression) {
  const res = await cdp.send('Runtime.evaluate', { expression, returnByValue: true }, sessionId);
  if (res.exceptionDetails) {
    throw new Error(`Uncaught JS error during eval: ${JSON.stringify(res.exceptionDetails)}`);
  }
  return res.result?.value;
}

const FIXTURES = [
  {
    file: 'wikipedia.html',
    expectedTitle: 'Vixen Browser Engine - Encyclopedia',
    expectedHeading: 'Vixen Browser Engine',
    minAxNodes: 8,
    expectedControls: ['#toggle-overview', '#infobox'],
    async interact(cdp, sessionId) {
      const before = await evalJs(cdp, sessionId, "document.getElementById('toggle-status').textContent");
      assert.equal(before, 'All sections expanded');
      await evalJs(cdp, sessionId, "document.getElementById('toggle-overview').click(); true");
      const after = await evalJs(
        cdp,
        sessionId,
        "document.getElementById('toggle-overview').getAttribute('aria-expanded') + '|' + document.getElementById('toggle-status').textContent",
      );
      assert.equal(after, 'false|1 section(s) collapsed');
    },
  },
  {
    file: 'hn.html',
    expectedTitle: 'Hacker News Replay',
    expectedHeading: 'Hacker News',
    minAxNodes: 8,
    expectedControls: ['#hnmain', '#upvote-101', '#collapse-thread-1'],
    async interact(cdp, sessionId) {
      await evalJs(cdp, sessionId, "document.getElementById('upvote-101').click(); document.getElementById('collapse-thread-1').click(); true");
      const state = await evalJs(
        cdp,
        sessionId,
        "[document.getElementById('score-101').textContent, document.getElementById('upvote-101').getAttribute('aria-pressed'), document.getElementById('vote-summary').textContent, document.getElementById('collapse-thread-1').textContent].join('|')",
      );
      assert.equal(state, '242|true|1 upvoted|[+]');
    },
  },
  {
    file: 'github-readme.html',
    expectedTitle: 'vixen/README.md - GitHub Replay',
    expectedHeading: 'Vixen Web Engine',
    minAxNodes: 8,
    expectedControls: ['#star-btn', '#tab-issues', '#panel-readme'],
    async interact(cdp, sessionId) {
      await evalJs(cdp, sessionId, "document.getElementById('star-btn').click(); document.getElementById('tab-issues').click(); true");
      const state = await evalJs(
        cdp,
        sessionId,
        "[document.getElementById('star-count').textContent, document.getElementById('tab-issues').getAttribute('aria-selected'), document.getElementById('panel-issues').classList.contains('hidden'), document.getElementById('panel-readme').classList.contains('hidden')].join('|')",
      );
      assert.equal(state, '1205|true|false|true');
    },
  },
  {
    file: 'mdn.html',
    expectedTitle: 'CSS Grid Layout - MDN Replay',
    expectedHeading: 'CSS Grid Layout',
    minAxNodes: 8,
    expectedControls: ['#sidebar-filter', '#btn-3col', '#demo-stage'],
    async interact(cdp, sessionId) {
      await evalJs(
        cdp,
        sessionId,
        "var inp = document.getElementById('sidebar-filter'); inp.value = 'grid'; inp.dispatchEvent(new Event('input')); document.getElementById('btn-3col').click(); true",
      );
      const state = await evalJs(
        cdp,
        sessionId,
        "[document.getElementById('filter-count').textContent, document.getElementById('example-output').textContent, document.getElementById('demo-stage').classList.contains('three-col')].join('|')",
      );
      assert.equal(state, '2 topics|grid-template-columns: 1fr 1fr 1fr|true');
    },
  },
  {
    file: 'todomvc.html',
    expectedTitle: 'TodoMVC - Replay SPA',
    expectedHeading: 'todos',
    minAxNodes: 6,
    expectedControls: ['#new-todo', '#add-todo', '#todo-list', '#clear-completed'],
    async interact(cdp, sessionId, pageUrl) {
      // Add item, filter active, clear completed, then reload to verify localStorage persistence
      await evalJs(
        cdp,
        sessionId,
        "var inp = document.getElementById('new-todo'); inp.value = 'Ship E3 replay'; document.getElementById('todo-form').dispatchEvent(new Event('submit', { cancelable: true })); true",
      );
      const afterAdd = await evalJs(
        cdp,
        sessionId,
        "[document.querySelectorAll('#todo-list li').length, document.getElementById('todo-count').textContent].join('|')",
      );
      assert.equal(afterAdd, '3|2 items left');

      await evalJs(cdp, sessionId, "document.getElementById('filter-active').click(); true");
      const activeRows = await evalJs(cdp, sessionId, "document.querySelectorAll('#todo-list li').length");
      assert.equal(activeRows, 2);

      await evalJs(cdp, sessionId, "document.getElementById('filter-all').click(); document.getElementById('clear-completed').click(); true");
      const afterClear = await evalJs(
        cdp,
        sessionId,
        "[document.querySelectorAll('#todo-list li').length, document.getElementById('todo-list').textContent.indexOf('Ship E3 replay') !== -1].join('|')",
      );
      assert.equal(afterClear, '2|true');

      // Reload same origin page and verify localStorage preserved the 2 todos
      await cdp.send('Page.navigate', { url: pageUrl }, sessionId);
      const persisted = await evalJs(
        cdp,
        sessionId,
        "[document.querySelectorAll('#todo-list li').length, document.getElementById('todo-list').textContent.indexOf('Ship E3 replay') !== -1].join('|')",
      );
      assert.equal(persisted, '2|true');
    },
  },
  {
    file: 'preact-spa.html',
    expectedTitle: 'Preact-style Component SPA Replay',
    expectedHeading: 'Vixen Preact SPA',
    minAxNodes: 8,
    expectedControls: ['#btn-inc', '#btn-add', '#btn-reverse', '#nav-metrics'],
    async interact(cdp, sessionId) {
      await evalJs(
        cdp,
        sessionId,
        "document.getElementById('btn-inc').click(); document.getElementById('btn-add').click(); document.getElementById('btn-reverse').click(); true",
      );
      const overviewState = await evalJs(
        cdp,
        sessionId,
        "[document.getElementById('btn-inc').textContent, document.querySelectorAll('#reconciled-list li').length, document.querySelector('#reconciled-list li').getAttribute('data-item-id')].join('|')",
      );
      assert.equal(overviewState, 'Counter: 2|4|4');

      await evalJs(cdp, sessionId, "document.getElementById('nav-metrics').click(); true");
      const metricsState = await evalJs(
        cdp,
        sessionId,
        "[document.getElementById('route-badge').textContent, document.getElementById('metrics-summary').textContent, document.getElementById('nav-metrics').getAttribute('aria-current')].join('|')",
      );
      assert.equal(metricsState, 'Route: #/metrics|Active items: 4, Render count: 2|page');
    },
  },
];

const corpusServer = createCorpusServer();
let driverProc = null;
let cdp = null;
let bidi = null;
let bidiSessionId = null;

try {
  corpusServer.listen(0, '127.0.0.1');
  await once(corpusServer, 'listening');
  const corpusBase = `http://127.0.0.1:${corpusServer.address().port}`;

  const started = await spawnVixenDriver();
  driverProc = started.proc;

  // 1. Run all 6 replay fixtures over CDP
  cdp = await JsonRpcWsClient.connect(started.cdpWsUrl, 'cdp');

  for (const fx of FIXTURES) {
    const pageUrl = `${corpusBase}/${fx.file}`;
    const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
    try {
      await cdp.send('Page.enable', {}, sessionId);
      await cdp.send('Runtime.enable', {}, sessionId);
      await cdp.send('DOM.enable', {}, sessionId);
      await cdp.send('Accessibility.enable', {}, sessionId);
      await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1024, height: 720, deviceScaleFactor: 1, mobile: false }, sessionId);
      await cdp.send('Page.addScriptToEvaluateOnNewDocument', {
        source: "globalThis.__replayUncaught = []; window.addEventListener('error', function(e) { globalThis.__replayUncaught.push(String(e.message || e)); });",
      }, sessionId);

      cdp.clearEvents();
      await cdp.send('Page.navigate', { url: pageUrl }, sessionId);

      // Assert 0 uncaught JS errors
      const cdpExceptions = cdp.events.filter((e) => e.method === 'Runtime.exceptionThrown');
      assert.equal(cdpExceptions.length, 0, `${fx.file}: Runtime.exceptionThrown: ${JSON.stringify(cdpExceptions)}`);
      const uncaughtLen = await evalJs(cdp, sessionId, '(globalThis.__replayUncaught || []).length');
      assert.equal(uncaughtLen, 0, `${fx.file}: window error event fired`);

      // Assert title + heading + interactive controls in DOM
      const title = await evalJs(cdp, sessionId, 'document.title');
      assert.equal(title, fx.expectedTitle, `${fx.file}: unexpected document.title`);
      const h1Text = await evalJs(cdp, sessionId, "document.querySelector('h1') ? document.querySelector('h1').textContent.trim() : ''");
      assert.equal(h1Text, fx.expectedHeading, `${fx.file}: missing/mismatched h1`);
      for (const sel of fx.expectedControls) {
        const present = await evalJs(cdp, sessionId, `Boolean(document.querySelector(${JSON.stringify(sel)}))`);
        assert.equal(present, true, `${fx.file}: expected control ${sel} missing`);
      }

      // Assert non-empty Accessibility tree parity
      const axTree = await cdp.send('Accessibility.getFullAXTree', {}, sessionId);
      assert.ok(Array.isArray(axTree.nodes) && axTree.nodes.length >= fx.minAxNodes, `${fx.file}: AXTree too small (${axTree.nodes?.length ?? 0})`);

      // Run fixture-specific interactive assertions
      await fx.interact(cdp, sessionId, pageUrl);

      // Re-check 0 uncaught JS errors after interactions
      const postExceptions = cdp.events.filter((e) => e.method === 'Runtime.exceptionThrown');
      assert.equal(postExceptions.length, 0, `${fx.file}: post-interaction JS exception: ${JSON.stringify(postExceptions)}`);
      const postUncaught = await evalJs(cdp, sessionId, '(globalThis.__replayUncaught || []).length');
      assert.equal(postUncaught, 0, `${fx.file}: post-interaction window error`);

      // Capture PNG screenshot & verify non-blank pixel variance
      const shot = await cdp.send('Page.captureScreenshot', { format: 'png' }, sessionId);
      assert.ok(typeof shot.data === 'string' && shot.data.length > 0, `${fx.file}: empty CDP screenshot`);
      const pngInfo = inspectPngBuffer(Buffer.from(shot.data, 'base64'), `CDP/${fx.file}`);

      console.log(
        `PASS CDP  ${fx.file.padEnd(20)} axNodes=${String(axTree.nodes.length).padStart(3)} png=${pngInfo.width}x${pngInfo.height} colors=${pngInfo.distinctColors} var=${pngInfo.variance.toFixed(1)}`,
      );
    } finally {
      await cdp.send('Target.closeTarget', { targetId });
    }
  }

  // 2. Verify all 6 replay fixtures over WebDriver BiDi as well
  const newSessRes = await fetch(`${started.httpBase}/session`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ capabilities: { alwaysMatch: { webSocketUrl: true } } }),
  });
  assert.equal(newSessRes.status, 200);
  const newSess = await newSessRes.json();
  bidiSessionId = newSess.value.sessionId;
  const bidiWsUrl = newSess.value.capabilities.webSocketUrl;
  assert.ok(bidiWsUrl, 'BiDi session missing webSocketUrl');

  bidi = await JsonRpcWsClient.connect(bidiWsUrl, 'bidi');
  await bidi.send('session.subscribe', { events: ['browsingContext', 'log'] });
  const { context: bidiCtx } = await bidi.send('browsingContext.create', { type: 'tab' });
  await bidi.send('browsingContext.setViewport', { context: bidiCtx, viewport: { width: 1024, height: 720 } });

  for (const fx of FIXTURES) {
    const pageUrl = `${corpusBase}/${fx.file}`;
    bidi.clearEvents();
    await bidi.send('browsingContext.navigate', { context: bidiCtx, url: pageUrl, wait: 'complete' });
    assert.ok(bidi.events.some((e) => e.method === 'browsingContext.load'), `BiDi/${fx.file}: missing load event`);

    const titleRes = await bidi.send('script.evaluate', {
      target: { context: bidiCtx },
      expression: 'document.title',
      awaitPromise: false,
    });
    assert.equal(titleRes.type, 'success', `BiDi/${fx.file}: script.evaluate failed`);
    assert.equal(titleRes.result.value, fx.expectedTitle, `BiDi/${fx.file}: title mismatch`);

    const h1Loc = await bidi.send('browsingContext.locateNodes', {
      context: bidiCtx,
      locator: { type: 'accessibility', value: { role: 'heading', name: fx.expectedHeading } },
    });
    assert.ok(Array.isArray(h1Loc.nodes) && h1Loc.nodes.length >= 1, `BiDi/${fx.file}: accessibility heading not located`);

    const bShot = await bidi.send('browsingContext.captureScreenshot', { context: bidiCtx });
    const pngInfo = inspectPngBuffer(Buffer.from(bShot.data, 'base64'), `BiDi/${fx.file}`);
    console.log(
      `PASS BiDi ${fx.file.padEnd(20)} a11yH1=${h1Loc.nodes.length} png=${pngInfo.width}x${pngInfo.height} colors=${pngInfo.distinctColors} var=${pngInfo.variance.toFixed(1)}`,
    );
  }

  await bidi.send('browsingContext.close', { context: bidiCtx });
  if (bidiSessionId) {
    await fetch(`${started.httpBase}/session/${bidiSessionId}`, { method: 'DELETE' });
  }
  console.log(`\nALL ${FIXTURES.length} REPLAY CORPUS FIXTURES PASSED (CDP + BiDi).`);
} finally {
  if (cdp) cdp.close();
  if (bidi) bidi.close();
  if (driverProc && driverProc.exitCode === null) {
    driverProc.kill('SIGTERM');
    await Promise.race([once(driverProc, 'exit'), new Promise((r) => setTimeout(r, 2000))]);
    if (driverProc.exitCode === null) driverProc.kill('SIGKILL');
  }
  corpusServer.close();
}