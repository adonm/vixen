import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync } from 'node:fs';
import { createServer } from 'node:http';
import { resolve } from 'node:path';

const [rawBin] = process.argv.slice(2);
if (!rawBin) {
  throw new Error('Usage: node scripts/bidi-e2e.mjs <vixen-bin>');
}
const binary = resolve(rawBin);
if (!existsSync(binary)) {
  throw new Error(`Vixen binary not found: ${binary}`);
}

const PNG_MAGIC_HEX = '89504e470d0a1a0a';

function parsePngDims(b64) {
  const buf = Buffer.from(b64, 'base64');
  assert.ok(buf.length >= 24, `PNG too small: ${buf.length}B`);
  assert.equal(buf.subarray(0, 8).toString('hex'), PNG_MAGIC_HEX, 'Invalid PNG magic');
  return {
    width: buf.readUInt32BE(16),
    height: buf.readUInt32BE(20),
    bytes: buf.length,
  };
}

class BidiClient {
  constructor(ws) {
    this.ws = ws;
    this.nextId = 1;
    this.pending = new Map();
    this.events = [];
    ws.addEventListener('message', (evt) => {
      const msg = JSON.parse(String(evt.data));
      if (msg.type === 'event') {
        this.events.push(msg);
        return;
      }
      if (msg.id !== undefined && this.pending.has(msg.id)) {
        const { resolve: res, reject: rej } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.type === 'error') {
          const err = new Error(`BiDi error ${msg.error}: ${msg.message}`);
          err.bidiError = msg.error;
          rej(err);
        } else {
          res(msg.result ?? {});
        }
      }
    });
  }

  static async connect(wsUrl) {
    const ws = new WebSocket(wsUrl);
    await new Promise((res, rej) => {
      const onOpen = () => {
        ws.removeEventListener('error', onErr);
        res();
      };
      const onErr = (err) => {
        ws.removeEventListener('open', onOpen);
        rej(new Error(`WebSocket error connecting to ${wsUrl}: ${err?.message ?? err}`));
      };
      ws.addEventListener('open', onOpen, { once: true });
      ws.addEventListener('error', onErr, { once: true });
    });
    return new BidiClient(ws);
  }

  clearEvents() {
    this.events.length = 0;
  }

  send(method, params = {}) {
    const id = this.nextId++;
    return new Promise((res, rej) => {
      const timer = setTimeout(() => {
        if (this.pending.delete(id)) {
          rej(new Error(`BiDi request timed out: ${method} (id=${id})`));
        }
      }, 15000);
      this.pending.set(id, {
        resolve: (val) => { clearTimeout(timer); res(val); },
        reject: (err) => { clearTimeout(timer); rej(err); },
      });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }

  close() {
    try { this.ws.close(); } catch {}
  }
}

function createFixtureServer() {
  let page2Hits = 0;
  return createServer((req, res) => {
    const url = new URL(req.url, 'http://127.0.0.1');
    if (url.pathname === '/redir') {
      res.writeHead(302, {
        Location: '/page1',
        'Set-Cookie': 'bidi_nav=v10; Path=/',
      });
      res.end();
      return;
    }
    if (url.pathname === '/page1') {
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
      res.end(`<!doctype html>
<html><head><title>BiDi Page 1</title></head>
<body>
  <h1 id="title1">Welcome Page 1</h1>
  <script>console.log('page1-live');</script>
</body></html>`);
      return;
    }
    if (url.pathname === '/page2') {
      page2Hits += 1;
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
      res.end(`<!doctype html>
<html><head><title>BiDi Page 2</title></head>
<body>
  <h1 id="hit">Hit ${page2Hits}</h1>
  <script>console.log('page2-hit-' + ${page2Hits});</script>
</body></html>`);
      return;
    }
    if (url.pathname === '/api/echo') {
      res.writeHead(200, {
        'Content-Type': 'application/json',
        'Set-Cookie': 'from_api=yes; Path=/',
      });
      res.end(JSON.stringify({
        ok: true,
        cookie: req.headers.cookie ?? '',
        bidiHeader: req.headers['x-bidi-e2e'] ?? '',
      }));
      return;
    }
    if (url.pathname === '/app') {
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
      res.end(`<!doctype html>
<html>
<head>
  <title>BiDi App</title>
  <style>
    body { margin: 0; padding: 0; font-family: sans-serif; }
    #hero { width: 160px; height: 60px; background: #1a5fb4; color: #fff; }
    #todo-input { display: block; width: 220px; height: 32px; }
    #save-btn { display: block; width: 110px; height: 32px; }
    #tall { height: 700px; background: #eeeeee; }
  </style>
</head>
<body>
  <div id="hero">Hero Banner</div>
  <section id="panel">
    <h2>Tasks</h2>
    <form id="todo-form">
      <input id="todo-input" type="text" placeholder="Add task" value="">
      <button id="save-btn" data-action="save" type="submit">Save Item</button>
    </form>
    <ul id="todo-list"></ul>
  </section>
  <div id="tall">Tall Footer</div>
  <script>
    globalThis.__pageSawPreload = globalThis.__preloadTag || 'missing';
    document.getElementById('todo-form').addEventListener('submit', function(e) {
      e.preventDefault();
      var inp = document.getElementById('todo-input');
      var li = document.createElement('li');
      li.textContent = inp.getAttribute('value');
      document.getElementById('todo-list').appendChild(li);
      console.log('todo-added:' + li.textContent);
    });
  </script>
</body>
</html>`);
      return;
    }
    res.writeHead(404, { 'Content-Type': 'text/plain' });
    res.end('not found');
  });
}

async function spawnVixenBidi() {
  const proc = spawn(
    binary,
    ['serve', '--bidi', '--host', '127.0.0.1', '--port', '0', '--no-startup-window'],
    { stdio: ['ignore', 'pipe', 'pipe'] },
  );
  let stdoutBuf = '';
  let stderrBuf = '';
  proc.stderr.on('data', (chunk) => { stderrBuf += chunk.toString('utf8'); });
  const httpBase = await new Promise((res, rej) => {
    const timer = setTimeout(() => {
      rej(new Error(`Timed out waiting for vixen driver listening line; stdout=${stdoutBuf} stderr=${stderrBuf}`));
    }, 15000);
    proc.stdout.on('data', (chunk) => {
      stdoutBuf += chunk.toString('utf8');
      const m = stdoutBuf.match(/driver listening on (http:\/\/\S+)/);
      if (m) {
        clearTimeout(timer);
        res(m[1]);
      }
    });
    proc.once('exit', (code, sig) => {
      clearTimeout(timer);
      rej(new Error(`vixen exited early (code=${code}, sig=${sig}); stdout=${stdoutBuf} stderr=${stderrBuf}`));
    });
  });
  return { proc, httpBase };
}

const fixture = createFixtureServer();
let vixenProc = null;
let bidi = null;

try {
  fixture.listen(0, '127.0.0.1');
  await once(fixture, 'listening');
  const fixtureBase = `http://127.0.0.1:${fixture.address().port}`;

  const started = await spawnVixenBidi();
  vixenProc = started.proc;
  const httpBase = started.httpBase;

  // 1. W3C WebDriver HTTP discovery + POST /session handshake -> webSocketUrl
  const statusRes = await fetch(`${httpBase}/status`);
  assert.equal(statusRes.status, 200);
  const statusJson = await statusRes.json();
  assert.equal(statusJson.value.ready, true);

  const newSessRes = await fetch(`${httpBase}/session`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ capabilities: { alwaysMatch: { webSocketUrl: true } } }),
  });
  assert.equal(newSessRes.status, 200);
  const newSess = await newSessRes.json();
  const initialSessionId = newSess.value.sessionId;
  const wsUrl = newSess.value.capabilities.webSocketUrl;
  assert.ok(initialSessionId && wsUrl.startsWith('ws://'), `Invalid session payload: ${JSON.stringify(newSess)}`);

  bidi = await BidiClient.connect(wsUrl);
  const bidiStat = await bidi.send('session.status');
  assert.equal(bidiStat.ready, true);

  // Subscribe to all core BiDi modules
  const sub = await bidi.send('session.subscribe', {
    events: ['browsingContext', 'log', 'network', 'script'],
  });
  assert.ok(sub.subscription, 'Missing subscription ID');

  // 2. User contexts + browsingContext lifecycle events (arriving BEFORE command response!)
  const { userContext } = await bidi.send('browser.createUserContext');
  const { userContexts } = await bidi.send('browser.getUserContexts');
  assert.ok(userContexts.some((u) => u.userContext === 'default'));
  assert.ok(userContexts.some((u) => u.userContext === userContext));

  bidi.clearEvents();
  const { context: isolatedCtx } = await bidi.send('browsingContext.create', {
    type: 'tab',
    userContext,
  });
  assert.ok(bidi.events.some((e) => e.method === 'browsingContext.contextCreated' && e.params.context === isolatedCtx));
  assert.ok(bidi.events.some((e) => e.method === 'script.realmCreated' && e.params.context === isolatedCtx));

  bidi.clearEvents();
  await bidi.send('browser.removeUserContext', { userContext });
  assert.ok(bidi.events.some((e) => e.method === 'browsingContext.contextDestroyed' && e.params.context === isolatedCtx));
  assert.ok(bidi.events.some((e) => e.method === 'script.realmDestroyed' && e.params.realm === isolatedCtx));
  console.log('PASS BiDi 1: HTTP POST /session handshake, session.subscribe, userContexts, lifecycle events');

  // 3. Live HTTP navigate (with redirect), reload, traverseHistory, network.* and log.entryAdded
  const { context: ctx } = await bidi.send('browsingContext.create', { type: 'tab' });
  bidi.clearEvents();
  const nav1 = await bidi.send('browsingContext.navigate', {
    context: ctx,
    url: `${fixtureBase}/redir`,
    wait: 'complete',
  });
  assert.equal(nav1.url, `${fixtureBase}/page1`);
  assert.ok(nav1.navigation, 'Missing navigation id');
  const nav1Methods = bidi.events.map((e) => e.method);
  assert.ok(nav1Methods.includes('browsingContext.navigationStarted'));
  assert.ok(nav1Methods.includes('network.beforeRequestSent'));
  assert.ok(nav1Methods.includes('network.responseStarted'));
  assert.ok(nav1Methods.includes('network.responseCompleted'));
  assert.ok(nav1Methods.includes('browsingContext.domContentLoaded'));
  assert.ok(nav1Methods.includes('browsingContext.load'));
  assert.ok(bidi.events.some((e) => e.method === 'log.entryAdded' && e.params.text === 'page1-live'));

  await bidi.send('browsingContext.navigate', { context: ctx, url: `${fixtureBase}/page2`, wait: 'complete' });
  const h1 = await bidi.send('script.evaluate', {
    target: { context: ctx },
    expression: "document.getElementById('hit').textContent",
  });
  assert.equal(h1.result.value, 'Hit 1');

  // Back -> /page1, OOB -> no such history entry, Forward -> /page2, Reload -> Hit 3
  await bidi.send('browsingContext.traverseHistory', { context: ctx, delta: -1 });
  const tBack = await bidi.send('script.evaluate', { target: { context: ctx }, expression: 'document.title' });
  assert.equal(tBack.result.value, 'BiDi Page 1');

  await assert.rejects(
    bidi.send('browsingContext.traverseHistory', { context: ctx, delta: -10 }),
    (err) => err.bidiError === 'no such history entry',
  );

  await bidi.send('browsingContext.traverseHistory', { context: ctx, delta: 1 });
  const tFwd = await bidi.send('script.evaluate', { target: { context: ctx }, expression: 'document.title' });
  assert.equal(tFwd.result.value, 'BiDi Page 2');

  bidi.clearEvents();
  await bidi.send('browsingContext.reload', { context: ctx, ignoreCache: true });
  assert.ok(bidi.events.some((e) => e.method === 'browsingContext.load'));
  const hReload = await bidi.send('script.evaluate', {
    target: { context: ctx },
    expression: "document.getElementById('hit').textContent",
  });
  assert.notEqual(hReload.result.value, 'Hit 1');
  console.log('PASS BiDi 2: Live HTTP redirect navigate, traverseHistory (-1/+1/OOB), reload, network.* & log.entryAdded');

  // 4. storage.* cookies (Set-Cookie + string + base64 + delete) + network.setExtraHeaders + live fetch()
  const ck1 = await bidi.send('storage.getCookies', { partition: { type: 'context', context: ctx } });
  assert.ok(ck1.cookies.some((c) => c.name === 'bidi_nav' && c.value.value === 'v10'));

  await bidi.send('storage.setCookie', {
    cookie: {
      name: 'bidi_b64',
      value: { type: 'base64', value: Buffer.from('secret42').toString('base64') },
      domain: '127.0.0.1',
      path: '/',
      httpOnly: true,
      sameSite: 'strict',
    },
  });
  await bidi.send('network.setExtraHeaders', {
    contexts: [ctx],
    headers: [{ name: 'X-BiDi-E2E', value: { type: 'string', value: 'track-v10' } }],
  });

  bidi.clearEvents();
  const fetchEval = await bidi.send('script.evaluate', {
    target: { context: ctx },
    expression: "fetch('/api/echo').then(r=>r.text())",
    awaitPromise: true,
  });
  const echo = JSON.parse(fetchEval.result.value);
  assert.equal(echo.ok, true);
  assert.equal(echo.bidiHeader, 'track-v10');
  assert.ok(echo.cookie.includes('bidi_nav=v10'), `Missing bidi_nav in Cookie: ${echo.cookie}`);
  assert.ok(echo.cookie.includes('bidi_b64=secret42'), `Missing bidi_b64 in Cookie: ${echo.cookie}`);
  assert.ok(bidi.events.some((e) => e.method === 'network.beforeRequestSent' && e.params.request.url.endsWith('/api/echo')));
  assert.ok(bidi.events.some((e) => e.method === 'network.responseCompleted' && e.params.response.status === 200));

  await bidi.send('storage.deleteCookies', { filter: { name: 'bidi_b64' } });
  const ckAfterDel = await bidi.send('storage.getCookies');
  assert.ok(!ckAfterDel.cookies.some((c) => c.name === 'bidi_b64'));
  assert.ok(ckAfterDel.cookies.some((c) => c.name === 'from_api' && c.value.value === 'yes'));
  console.log('PASS BiDi 3: storage.* cookies (string/base64/Set-Cookie/delete) + network.setExtraHeaders + live fetch()');

  // 5. Preload script + channel (`script.message`), locateNodes (`css`/`innerText`/`accessibility`/`xpath`/`startNodes`), callFunction (`sharedId`)
  const { script: preloadId } = await bidi.send('script.addPreloadScript', {
    functionDeclaration: "function(ch){ globalThis.__preloadTag = 'v10-pre'; ch({ ready: true }); }",
    arguments: [{ type: 'channel', value: { channel: 'boot_ch' } }],
  });
  bidi.clearEvents();
  await bidi.send('browsingContext.navigate', { context: ctx, url: `${fixtureBase}/app`, wait: 'complete' });
  assert.ok(bidi.events.some((e) => e.method === 'script.message' && e.params.channel === 'boot_ch'));
  const sawPre = await bidi.send('script.evaluate', { target: { context: ctx }, expression: 'globalThis.__pageSawPreload' });
  assert.equal(sawPre.result.value, 'v10-pre');

  const panelLoc = await bidi.send('browsingContext.locateNodes', {
    context: ctx,
    locator: { type: 'css', value: '#panel' },
  });
  const panelSharedId = panelLoc.nodes[0].sharedId;
  const xpBtn = await bidi.send('browsingContext.locateNodes', {
    context: ctx,
    startNodes: [{ sharedId: panelSharedId }],
    locator: { type: 'xpath', value: "//button[@data-action='save']" },
  });
  assert.equal(xpBtn.nodes.length, 1);
  assert.equal(xpBtn.nodes[0].value.localName, 'button');
  const saveBtnSharedId = xpBtn.nodes[0].sharedId;

  const textLoc = await bidi.send('browsingContext.locateNodes', {
    context: ctx,
    locator: { type: 'innerText', value: 'hero banner', ignoreCase: true, matchType: 'full' },
  });
  assert.ok(textLoc.nodes.some((n) => n.value.attributes?.id === 'hero'));
  const heroSharedId = textLoc.nodes.find((n) => n.value.attributes?.id === 'hero').sharedId;

  const a11yLoc = await bidi.send('browsingContext.locateNodes', {
    context: ctx,
    locator: { type: 'accessibility', value: { role: 'heading', name: 'Tasks' } },
  });
  assert.equal(a11yLoc.nodes.length, 1);

  bidi.clearEvents();
  const callRes = await bidi.send('script.callFunction', {
    target: { context: ctx },
    functionDeclaration: 'function(el, ch){ ch(el.textContent); return el; }',
    arguments: [
      { sharedId: saveBtnSharedId },
      { type: 'channel', value: { channel: 'fn_ch' } },
    ],
    resultOwnership: 'root',
  });
  assert.equal(callRes.result.type, 'node');
  assert.equal(callRes.result.sharedId, saveBtnSharedId);
  assert.ok(callRes.result.handle, 'Expected handle when resultOwnership=root');
  assert.ok(bidi.events.some((e) => e.method === 'script.message' && e.params.channel === 'fn_ch' && e.params.data.value === 'Save Item'));

  await bidi.send('script.disown', { target: { context: ctx }, handles: [callRes.result.handle] });
  const { realms } = await bidi.send('script.getRealms', { context: ctx, type: 'window' });
  assert.equal(realms.length, 1);
  assert.equal(realms[0].origin, fixtureBase);
  await bidi.send('script.removePreloadScript', { script: preloadId });

  bidi.clearEvents();
  const excRes = await bidi.send('script.evaluate', {
    target: { context: ctx },
    expression: "throw new Error('e2e-err');",
  });
  assert.equal(excRes.type, 'exception');
  assert.ok(bidi.events.some((e) => e.method === 'log.entryAdded' && e.params.type === 'javascript' && e.params.level === 'error'));
  console.log('PASS BiDi 4: script preload/channels, locateNodes (css/xpath/innerText/a11y/startNodes), sharedId callFunction, realms');

  // 6. input.performActions (element-origin pointer + keyboard PUA Backspace/Enter + wheel scroll) & releaseActions
  const inpLoc = await bidi.send('browsingContext.locateNodes', {
    context: ctx,
    locator: { type: 'css', value: '#todo-input' },
  });
  const inpSharedId = inpLoc.nodes[0].sharedId;
  const keyActions = [
    { type: 'pause', duration: 0 },
    { type: 'pause', duration: 0 },
    { type: 'pause', duration: 0 },
    ...[...'Buy milx', '\uE003', 'k', '\uE007'].flatMap((ch) => [
      { type: 'keyDown', value: ch },
      { type: 'keyUp', value: ch },
    ]),
  ];
  bidi.clearEvents();
  await bidi.send('input.performActions', {
    context: ctx,
    actions: [
      {
        type: 'pointer',
        id: 'mouse',
        actions: [
          { type: 'pointerMove', x: 0, y: 0, origin: { type: 'element', element: { sharedId: inpSharedId } } },
          { type: 'pointerDown', button: 0 },
          { type: 'pointerUp', button: 0 },
        ],
      },
      { type: 'key', id: 'kbd', actions: keyActions },
      { type: 'wheel', id: 'whl', actions: [{ type: 'scroll', x: 0, y: 0, deltaX: 0, deltaY: 160 }] },
    ],
  });
  await bidi.send('input.releaseActions', { context: ctx });
  assert.ok(bidi.events.some((e) => e.method === 'log.entryAdded' && e.params.text === 'todo-added:Buy milk'));
  const todoText = await bidi.send('script.evaluate', {
    target: { context: ctx },
    expression: "document.querySelector('#todo-list li').textContent",
  });
  assert.equal(todoText.result.value, 'Buy milk');
  console.log('PASS BiDi 5: input.performActions (element pointer + keyboard PUA + wheel) & releaseActions');

  // 7. setViewport + captureScreenshot (viewport, full document, box clip, element sharedId clip)
  await bidi.send('browsingContext.setViewport', { context: ctx, viewport: { width: 400, height: 240 } });
  const vpShot = parsePngDims((await bidi.send('browsingContext.captureScreenshot', { context: ctx })).data);
  assert.equal(vpShot.width, 400);
  assert.equal(vpShot.height, 240);

  const docShot = parsePngDims((await bidi.send('browsingContext.captureScreenshot', {
    context: ctx,
    origin: 'document',
  })).data);
  assert.equal(docShot.width, 400);
  assert.ok(docShot.height > 240, `Expected full-document height > 240, got ${docShot.height}`);

  const boxShot = parsePngDims((await bidi.send('browsingContext.captureScreenshot', {
    context: ctx,
    clip: { type: 'box', x: 10, y: 10, width: 64, height: 40 },
  })).data);
  assert.equal(boxShot.width, 64);
  assert.equal(boxShot.height, 40);

  const elShot = parsePngDims((await bidi.send('browsingContext.captureScreenshot', {
    context: ctx,
    clip: { type: 'element', element: { sharedId: heroSharedId } },
  })).data);
  assert.ok(elShot.width >= 150 && elShot.height >= 50, `Unexpected hero clip dims: ${elShot.width}x${elShot.height}`);
  console.log(`PASS BiDi 6: captureScreenshot viewport=${vpShot.width}x${vpShot.height}, doc=${docShot.width}x${docShot.height}, box=${boxShot.width}x${boxShot.height}, element=${elShot.width}x${elShot.height}`);

  // 8. Unsubscribe + close + HTTP DELETE /session/<id>
  await bidi.send('session.unsubscribe', { subscriptions: [sub.subscription] });
  bidi.clearEvents();
  await bidi.send('browsingContext.close', { context: ctx });
  assert.equal(bidi.events.length, 0);

  const del1 = await fetch(`${httpBase}/session/${initialSessionId}`, { method: 'DELETE' });
  assert.equal(del1.status, 200);
  const del2 = await fetch(`${httpBase}/session/${initialSessionId}`, { method: 'DELETE' });
  assert.equal(del2.status, 404);
  console.log('PASS BiDi 7: session.unsubscribe, browsingContext.close, HTTP DELETE /session/<id>');
  console.log('WebDriver BiDi V10 E2E: ALL 7 SCENARIOS PASSED');
} finally {
  if (bidi) bidi.close();
  if (vixenProc) {
    vixenProc.kill('SIGTERM');
    await Promise.race([
      once(vixenProc, 'exit'),
      new Promise((r) => setTimeout(r, 3000)),
    ]);
  }
  await new Promise((r) => fixture.close(r));
}