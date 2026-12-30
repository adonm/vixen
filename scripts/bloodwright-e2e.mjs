import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtempSync, readFileSync, rmSync, existsSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const [rawBin] = process.argv.slice(2);
if (!rawBin) {
  throw new Error('Usage: node scripts/bloodwright-e2e.mjs <vixen-bin>');
}
const binary = resolve(rawBin);
if (!existsSync(binary)) {
  throw new Error(`Vixen binary not found: ${binary}`);
}

const PNG_MAGIC_HEX = '89504e470d0a1a0a';

class CdpClient {
  constructor(ws) {
    this.ws = ws;
    this.nextId = 1;
    this.pending = new Map();
    this.events = [];
    ws.addEventListener('message', (evt) => {
      const msg = JSON.parse(String(evt.data));
      if (msg.id !== undefined && this.pending.has(msg.id)) {
        const { resolve: res, reject: rej } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) {
          rej(new Error(`CDP error ${msg.error.code}: ${msg.error.message}`));
        } else {
          res(msg.result ?? {});
        }
      } else if (msg.method) {
        this.events.push(msg);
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
    return new CdpClient(ws);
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
          rej(new Error(`CDP request timed out: ${method} (id=${id})`));
        }
      }, 15000);
      this.pending.set(id, {
        resolve: (val) => { clearTimeout(timer); res(val); },
        reject: (err) => { clearTimeout(timer); rej(err); },
      });
      this.ws.send(JSON.stringify(payload));
    });
  }

  async waitForEvents(predicate, timeoutMs = 2000) {
    const deadline = Date.now() + timeoutMs;
    while (Date.now() < deadline) {
      if (predicate(this.events)) return;
      await new Promise((r) => setTimeout(r, 20));
    }
  }

  close() {
    try { this.ws.close(); } catch {}
  }
}

function quadCenter(quad) {
  const x = (quad[0] + quad[2] + quad[4] + quad[6]) / 4;
  const y = (quad[1] + quad[3] + quad[5] + quad[7]) / 4;
  return { x, y };
}

function createFixtureServer() {
  const spa3Tasks = ['alpha', 'beta'];
  let mcpLoads = 0;

  const server = createServer((req, res) => {
    const url = new URL(req.url ?? '/', 'http://127.0.0.1');
    const path = url.pathname;

    // SPA 1: Auth cookies & extra HTTP headers
    if (path === '/spa1/login') {
      const tok = req.headers['x-e2e-token'] ?? '';
      const cookie = req.headers['cookie'] ?? '';
      res.writeHead(200, {
        'Content-Type': 'text/html; charset=utf-8',
        'Cache-Control': 'no-store',
        'Set-Cookie': 'session_id=v5-auth-999; Path=/; HttpOnly; SameSite=Lax',
      });
      res.end(`<!doctype html><html><head><title>SPA1 Login</title></head><body><h1 id="hdr">Login</h1><div id="seen">${tok}|${cookie}</div></body></html>`);
      return;
    }
    if (path === '/spa1/profile') {
      const tok = req.headers['x-e2e-token'] ?? '';
      const cookie = req.headers['cookie'] ?? '';
      const authed = cookie.includes('session_id=v5-auth-999') && tok === 'bloodwright-v5';
      res.writeHead(authed ? 200 : 401, {
        'Content-Type': 'text/html; charset=utf-8',
        'Cache-Control': 'no-store',
      });
      res.end(`<!doctype html><html><head><title>SPA1 Profile</title></head><body><h1 id="status">${authed ? 'Authenticated: v5-auth-999' : 'Unauthorized'}</h1></body></html>`);
      return;
    }

    // SPA 2: TodoMVC interactive form
    if (path === '/spa2/todomvc') {
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store' });
      res.end(`<!doctype html>
<html>
<head>
  <title>SPA2 TodoMVC</title>
  <style>
    body { margin: 16px; font-family: sans-serif; }
    #new-todo { width: 220px; height: 28px; display: inline-block; }
    #priority { width: 100px; height: 28px; display: inline-block; }
    #add-btn { width: 80px; height: 32px; display: inline-block; }
    #todo-list { list-style: none; padding: 0; margin: 12px 0; }
    #todo-list li { display: block; height: 32px; margin: 4px 0; }
    .toggle { width: 20px; height: 20px; display: inline-block; }
    #notes { width: 220px; height: 48px; display: block; margin-top: 8px; }
  </style>
</head>
<body>
  <h1>TodoMVC</h1>
  <form id="todo-form">
    <input id="new-todo" type="text" value="" placeholder="What needs doing?">
    <select id="priority">
      <option value="normal" selected>Normal</option>
      <option value="high">High</option>
    </select>
    <button id="add-btn" type="submit">Add</button>
  </form>
  <ul id="todo-list"></ul>
  <div id="remaining">0 items left</div>
  <textarea id="notes"></textarea>
  <script>
    const list = document.getElementById('todo-list');
    const input = document.getElementById('new-todo');
    const priority = document.getElementById('priority');
    const rem = document.getElementById('remaining');
    function updateCount() {
      const toggles = list.querySelectorAll('.toggle');
      let active = 0;
      for (let i = 0; i < toggles.length; i++) {
        if (!toggles[i].hasAttribute('checked')) active++;
      }
      rem.textContent = active + ' items left';
    }
    document.getElementById('todo-form').addEventListener('submit', function(e) {
      e.preventDefault();
      const text = (input.value || '').trim();
      if (!text) return;
      const li = document.createElement('li');
      const cb = document.createElement('input');
      cb.setAttribute('type', 'checkbox');
      cb.setAttribute('class', 'toggle');
      cb.addEventListener('change', function() {
        if (cb.hasAttribute('checked')) li.setAttribute('class', 'completed');
        else li.setAttribute('class', '');
        updateCount();
      });
      const span = document.createElement('span');
      span.setAttribute('class', 'label');
      span.textContent = text + ' [' + priority.value + ']';
      li.appendChild(cb);
      li.appendChild(span);
      list.appendChild(li);
      input.value = '';
      updateCount();
    });
  </script>
</body>
</html>`);
      return;
    }

    // SPA 3: Live fetch() + JSON API + init script + Runtime.addBinding
    if (path === '/spa3/api/tasks') {
      if (req.method === 'POST') {
        const chunks = [];
        req.on('data', (c) => chunks.push(c));
        req.on('end', () => {
          const body = Buffer.concat(chunks).toString('utf8');
          let name = 'unnamed';
          try { name = JSON.parse(body).name ?? name; } catch {}
          spa3Tasks.push(name);
          res.writeHead(200, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' });
          res.end(JSON.stringify({ items: spa3Tasks, count: spa3Tasks.length }));
        });
        return;
      }
      res.writeHead(200, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' });
      res.end(JSON.stringify({ items: spa3Tasks, count: spa3Tasks.length }));
      return;
    }
    if (path === '/spa3/app') {
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store' });
      res.end(`<!doctype html>
<html>
<head><title>SPA3 Fetch & Binding</title></head>
<body>
  <div id="boot-banner"></div>
  <ul id="tasks"></ul>
  <button id="create-task" style="width:120px;height:36px">Add Task</button>
  <script>
    const token = globalThis.__vixenBootToken || 'missing';
    document.getElementById('boot-banner').textContent = 'token:' + token;
    function renderTasks(data) {
      const ul = document.getElementById('tasks');
      ul.innerHTML = '';
      for (const item of data.items) {
        const li = document.createElement('li');
        li.textContent = item;
        ul.appendChild(li);
      }
    }
    fetch('/spa3/api/tasks')
      .then((r) => r.json())
      .then((data) => {
        renderTasks(data);
        if (typeof globalThis.onSpaEvent === 'function') {
          globalThis.onSpaEvent('boot:' + token + ':loaded:' + data.count);
        }
      });
    document.getElementById('create-task').addEventListener('click', function() {
      fetch('/spa3/api/tasks', { method: 'POST', body: JSON.stringify({ name: 'gamma' }) })
        .then((r) => r.json())
        .then((data) => {
          renderTasks(data);
          if (typeof globalThis.onSpaEvent === 'function') {
            globalThis.onSpaEvent('posted:' + data.count);
          }
        });
    });
  </script>
</body>
</html>`);
      return;
    }

    // SPA 4: Media query prefers-color-scheme dark vs light
    if (path === '/spa4/theme') {
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store' });
      res.end(`<!doctype html>
<html>
<head>
  <title>SPA4 Media Query Theme</title>
  <style>
    body { margin: 0; padding: 16px; background: #fff4cc; color: #111111; }
    #hero { width: 260px; height: 120px; background: #ff9900; color: #000000; padding: 12px; }
    @media (prefers-color-scheme: light) {
      body { background: #fff4cc; color: #111111; }
      #hero { background: #ff9900; color: #000000; }
    }
    @media (prefers-color-scheme: dark) {
      body { background: #0b1220; color: #e2e8f0; }
      #hero { background: #1d4ed8; color: #ffffff; }
    }
  </style>
</head>
<body>
  <div id="hero"><h1>Theme Preview</h1></div>
</body>
</html>`);
      return;
    }

    // MCP Live Test Page
    if (path === '/mcp/page') {
      mcpLoads += 1;
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store' });
      res.end(`<!doctype html>
<html>
<head><title>MCP Live Page ${mcpLoads}</title></head>
<body>
  <div id="hero" style="width:140px;height:60px;background:#2563eb;color:#ffffff">MCP Load ${mcpLoads}</div>
  <script>
    console.log('mcp-live-console-ok:' + ${mcpLoads});
    setTimeout(function() {
      const p = document.createElement('p');
      p.id = 'late';
      p.textContent = 'DELAYED_OK';
      document.body.appendChild(p);
    }, 80);
  </script>
</body>
</html>`);
      return;
    }

    res.writeHead(404).end('not found');
  });

  return server;
}

async function spawnVixenCdp(userDataDir) {
  const proc = spawn(
    binary,
    [
      '--headless=new',
      '--remote-debugging-address=127.0.0.1',
      '--remote-debugging-port=0',
      `--user-data-dir=${userDataDir}`,
      '--no-sandbox',
    ],
    { stdio: ['ignore', 'pipe', 'pipe'] },
  );
  let stderrBuf = '';
  const wsUrl = await new Promise((res, rej) => {
    const timer = setTimeout(() => {
      rej(new Error(`Timed out waiting for DevTools listening line; stderr=${stderrBuf}`));
    }, 15000);
    proc.stderr.on('data', (chunk) => {
      stderrBuf += chunk.toString('utf8');
      const m = stderrBuf.match(/DevTools listening on (ws:\/\/\S+)/);
      if (m) {
        clearTimeout(timer);
        res(m[1]);
      }
    });
    proc.once('exit', (code, sig) => {
      clearTimeout(timer);
      rej(new Error(`vixen exited early (code=${code}, sig=${sig}); stderr=${stderrBuf}`));
    });
  });
  return { proc, wsUrl };
}

async function createAndAttachPage(cdp) {
  const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
  await cdp.send('Page.enable', {}, sessionId);
  return { targetId, sessionId };
}

async function runSpa1AuthCookies(cdp, baseUrl) {
  const { targetId, sessionId } = await createAndAttachPage(cdp);
  try {
    await cdp.send('Network.enable', {}, sessionId);
    await cdp.send('Network.setExtraHTTPHeaders', {
      headers: { 'X-E2E-Token': 'bloodwright-v5' },
    }, sessionId);
    const setRes = await cdp.send('Network.setCookie', {
      name: 'pre_auth',
      value: 'seed1',
      url: `${baseUrl}/spa1/login`,
    }, sessionId);
    assert.equal(setRes.success, true);

    cdp.clearEvents();
    await cdp.send('Page.navigate', { url: `${baseUrl}/spa1/login` }, sessionId);
    await cdp.waitForEvents((evs) =>
      evs.some((e) => e.method === 'Network.loadingFinished'),
    );
    const methods = cdp.events.map((e) => e.method);
    assert.ok(methods.includes('Network.requestWillBeSent'), 'missing Network.requestWillBeSent');
    assert.ok(methods.includes('Network.responseReceived'), 'missing Network.responseReceived');
    assert.ok(methods.includes('Network.loadingFinished'), 'missing Network.loadingFinished');

    const { cookies } = await cdp.send('Network.getCookies', {
      urls: [`${baseUrl}/spa1/profile`],
    }, sessionId);
    const pre = cookies.find((c) => c.name === 'pre_auth');
    const sess = cookies.find((c) => c.name === 'session_id');
    assert.equal(pre?.value, 'seed1');
    assert.equal(sess?.value, 'v5-auth-999');
    assert.equal(sess?.httpOnly, true);

    await cdp.send('Page.navigate', { url: `${baseUrl}/spa1/profile` }, sessionId);
    const authText = await cdp.send('Runtime.evaluate', {
      expression: "document.getElementById('status').textContent",
      returnByValue: true,
    }, sessionId);
    assert.equal(authText.result.value, 'Authenticated: v5-auth-999');

    await cdp.send('Network.deleteCookies', {
      name: 'session_id',
      url: `${baseUrl}/spa1/profile`,
    }, sessionId);
    await cdp.send('Page.navigate', { url: `${baseUrl}/spa1/profile` }, sessionId);
    const unauthText = await cdp.send('Runtime.evaluate', {
      expression: "document.getElementById('status').textContent",
      returnByValue: true,
    }, sessionId);
    assert.equal(unauthText.result.value, 'Unauthorized');

    await cdp.send('Network.clearBrowserCookies', {}, sessionId);
    const afterClear = await cdp.send('Network.getCookies', {}, sessionId);
    assert.equal(afterClear.cookies.length, 0);

    await cdp.send('Network.disable', {}, sessionId);
    cdp.clearEvents();
    await cdp.send('Page.navigate', { url: `${baseUrl}/spa1/profile` }, sessionId);
    assert.ok(!cdp.events.some((e) => e.method === 'Network.requestWillBeSent'));
    console.log('PASS SPA 1: Auth cookies, extra headers, and Network.* events');
  } finally {
    await cdp.send('Target.closeTarget', { targetId });
  }
}

async function runSpa2TodoMvc(cdp, baseUrl) {
  const { targetId, sessionId } = await createAndAttachPage(cdp);
  try {
    await cdp.send('DOM.enable', {}, sessionId);
    await cdp.send('Page.navigate', { url: `${baseUrl}/spa2/todomvc` }, sessionId);
    const { root } = await cdp.send('DOM.getDocument', { depth: 2 }, sessionId);

    // 1. Focus #new-todo, type via insertText, submit via Enter key
    const { nodeId: inputId } = await cdp.send('DOM.querySelector', {
      nodeId: root.nodeId,
      selector: '#new-todo',
    }, sessionId);
    assert.ok(inputId > 0);
    await cdp.send('DOM.focus', { nodeId: inputId }, sessionId);
    await cdp.send('Input.insertText', { text: 'Ship V5' }, sessionId);
    await cdp.send('Input.insertText', { text: ' CDP' }, sessionId);
    await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Enter', code: 'Enter' }, sessionId);

    // 2. Switch #priority <select> with ArrowDown
    const { nodeId: selId } = await cdp.send('DOM.querySelector', {
      nodeId: root.nodeId,
      selector: '#priority',
    }, sessionId);
    await cdp.send('DOM.focus', { nodeId: selId }, sessionId);
    await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'ArrowDown', code: 'ArrowDown' }, sessionId);

    // 3. Add second todo and click #add-btn via mousePressed/mouseReleased
    await cdp.send('DOM.focus', { nodeId: inputId }, sessionId);
    await cdp.send('Input.insertText', { text: 'Write E2E' }, sessionId);
    const { nodeId: btnId } = await cdp.send('DOM.querySelector', {
      nodeId: root.nodeId,
      selector: '#add-btn',
    }, sessionId);
    const { model: btnBox } = await cdp.send('DOM.getBoxModel', { nodeId: btnId }, sessionId);
    const btnPt = quadCenter(btnBox.content);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: btnPt.x, y: btnPt.y }, sessionId);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: btnPt.x, y: btnPt.y }, sessionId);

    // 4. Toggle first checkbox via mouse click
    const { nodeId: cbId } = await cdp.send('DOM.querySelector', {
      nodeId: root.nodeId,
      selector: '.toggle',
    }, sessionId);
    const { model: cbBox } = await cdp.send('DOM.getBoxModel', { nodeId: cbId }, sessionId);
    const cbPt = quadCenter(cbBox.content);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: cbPt.x, y: cbPt.y }, sessionId);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: cbPt.x, y: cbPt.y }, sessionId);

    // 5. Type into textarea + Backspace
    const { nodeId: taId } = await cdp.send('DOM.querySelector', {
      nodeId: root.nodeId,
      selector: '#notes',
    }, sessionId);
    await cdp.send('DOM.focus', { nodeId: taId }, sessionId);
    await cdp.send('Input.insertText', { text: 'ok!' }, sessionId);
    await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Backspace', code: 'Backspace' }, sessionId);

    const summary = await cdp.send('Runtime.evaluate', {
      expression: "Array.from(document.querySelectorAll('#todo-list .label')).map(n => n.textContent).join(' | ') + ' :: ' + document.getElementById('remaining').textContent + ' :: ' + document.getElementById('notes').value",
      returnByValue: true,
    }, sessionId);
    assert.equal(summary.result.value, 'Ship V5 CDP [normal] | Write E2E [high] :: 1 items left :: ok');

    // 6. Runtime.evaluate (objectId) -> DOM.requestNode -> DOM.describeNode
    const listEval = await cdp.send('Runtime.evaluate', {
      expression: "document.getElementById('todo-list')",
      returnByValue: false,
    }, sessionId);
    assert.ok(listEval.result.objectId, 'expected objectId for DOM node');
    const reqNode = await cdp.send('DOM.requestNode', { objectId: listEval.result.objectId }, sessionId);
    assert.ok(reqNode.nodeId > 0);
    const desc = await cdp.send('DOM.describeNode', { objectId: listEval.result.objectId, depth: 2 }, sessionId);
    assert.equal(desc.node.nodeId, reqNode.nodeId);
    assert.equal(desc.node.localName, 'ul');
    assert.equal(desc.node.childNodeCount, 2);
    console.log('PASS SPA 2: TodoMVC form parity, DOM.requestNode, and DOM.describeNode');
  } finally {
    await cdp.send('Target.closeTarget', { targetId });
  }
}

async function runSpa3FetchInitBinding(cdp, baseUrl) {
  const { targetId, sessionId } = await createAndAttachPage(cdp);
  try {
    cdp.clearEvents();
    await cdp.send('Runtime.enable', {}, sessionId);
    await cdp.waitForEvents((evs) => evs.some((e) => e.method === 'Runtime.executionContextCreated'));
    assert.ok(cdp.events.some((e) => e.method === 'Runtime.executionContextCreated'));

    await cdp.send('Network.enable', {}, sessionId);
    await cdp.send('Runtime.addBinding', { name: 'onSpaEvent' }, sessionId);
    const { identifier } = await cdp.send('Page.addScriptToEvaluateOnNewDocument', {
      source: "globalThis.__vixenBootToken = 'pre-script-v5';",
    }, sessionId);
    assert.ok(identifier);

    cdp.clearEvents();
    await cdp.send('Page.navigate', { url: `${baseUrl}/spa3/app` }, sessionId);
    await cdp.waitForEvents((evs) =>
      evs.some((e) => e.method === 'Runtime.bindingCalled') &&
      evs.some((e) => e.method === 'Page.loadEventFired'),
    );

    const ctxEv = cdp.events.find((e) => e.method === 'Runtime.executionContextCreated');
    assert.ok(ctxEv, 'expected Runtime.executionContextCreated on navigation');
    const netUrls = cdp.events
      .filter((e) => e.method === 'Network.requestWillBeSent')
      .map((e) => e.params.request.url);
    assert.ok(netUrls.some((u) => u.includes('/spa3/app')), 'missing document Network.requestWillBeSent');
    assert.ok(netUrls.some((u) => u.includes('/spa3/api/tasks')), 'missing fetch Network.requestWillBeSent');
    const bootBind = cdp.events.find(
      (e) => e.method === 'Runtime.bindingCalled' && e.params.name === 'onSpaEvent',
    );
    assert.equal(bootBind?.params?.payload, 'boot:pre-script-v5:loaded:2');

    // Click #create-task to trigger live POST fetch('/spa3/api/tasks') + Runtime.bindingCalled
    cdp.clearEvents();
    const { root } = await cdp.send('DOM.getDocument', { depth: 2 }, sessionId);
    const { nodeId: addTaskBtn } = await cdp.send('DOM.querySelector', {
      nodeId: root.nodeId,
      selector: '#create-task',
    }, sessionId);
    const { model: btnBox } = await cdp.send('DOM.getBoxModel', { nodeId: addTaskBtn }, sessionId);
    const pt = quadCenter(btnBox.content);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: pt.x, y: pt.y }, sessionId);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: pt.x, y: pt.y }, sessionId);
    await cdp.waitForEvents((evs) =>
      evs.some((e) => e.method === 'Runtime.bindingCalled' && e.params.payload === 'posted:3'),
    );
    assert.ok(
      cdp.events.some((e) => e.method === 'Runtime.bindingCalled' && e.params.payload === 'posted:3'),
      'expected posted:3 Runtime.bindingCalled event',
    );
    const tasksText = await cdp.send('Runtime.evaluate', {
      expression: "Array.from(document.querySelectorAll('#tasks li')).map(x => x.textContent).join(',')",
      returnByValue: true,
    }, sessionId);
    assert.equal(tasksText.result.value, 'alpha,beta,gamma');

    // Remove init script + binding and reload
    await cdp.send('Page.removeScriptToEvaluateOnNewDocument', { identifier }, sessionId);
    await cdp.send('Runtime.removeBinding', { name: 'onSpaEvent' }, sessionId);
    await cdp.send('Page.reload', {}, sessionId);
    const afterRemove = await cdp.send('Runtime.evaluate', {
      expression: "typeof globalThis.__vixenBootToken + ':' + typeof globalThis.onSpaEvent",
      returnByValue: true,
    }, sessionId);
    assert.equal(afterRemove.result.value, 'undefined:undefined');
    console.log('PASS SPA 3: Live fetch() JSON API, init scripts, and Runtime.addBinding');
  } finally {
    await cdp.send('Target.closeTarget', { targetId });
  }
}

async function runSpa4EmulatedMediaScreenshot(cdp, baseUrl) {
  const { targetId, sessionId } = await createAndAttachPage(cdp);
  try {
    await cdp.send('Emulation.setDeviceMetricsOverride', {
      width: 320,
      height: 200,
      deviceScaleFactor: 1,
      mobile: false,
    }, sessionId);
    await cdp.send('Page.navigate', { url: `${baseUrl}/spa4/theme` }, sessionId);

    await cdp.send('Emulation.setEmulatedMedia', {
      media: 'screen',
      features: [{ name: 'prefers-color-scheme', value: 'light' }],
    }, sessionId);
    const mmLight = await cdp.send('Runtime.evaluate', {
      expression: "window.matchMedia('(prefers-color-scheme: light)').matches + ':' + window.matchMedia('(prefers-color-scheme: dark)').matches",
      returnByValue: true,
    }, sessionId);
    assert.equal(mmLight.result.value, 'true:false');
    const lightShot = await cdp.send('Page.captureScreenshot', { format: 'png' }, sessionId);
    const lightPng = Buffer.from(lightShot.data, 'base64');
    assert.equal(lightPng.subarray(0, 8).toString('hex'), PNG_MAGIC_HEX);
    assert.ok(lightPng.length > 200);

    await cdp.send('Emulation.setEmulatedMedia', {
      media: 'screen',
      features: [{ name: 'prefers-color-scheme', value: 'dark' }],
    }, sessionId);
    const mmDark = await cdp.send('Runtime.evaluate', {
      expression: "window.matchMedia('(prefers-color-scheme: light)').matches + ':' + window.matchMedia('(prefers-color-scheme: dark)').matches",
      returnByValue: true,
    }, sessionId);
    assert.equal(mmDark.result.value, 'false:true');
    const darkShot = await cdp.send('Page.captureScreenshot', { format: 'png' }, sessionId);
    const darkPng = Buffer.from(darkShot.data, 'base64');
    assert.equal(darkPng.subarray(0, 8).toString('hex'), PNG_MAGIC_HEX);
    assert.ok(darkPng.length > 200);
    assert.notEqual(Buffer.compare(lightPng, darkPng), 0, 'dark and light PNG screenshots must differ');
    console.log(`PASS SPA 4: prefers-color-scheme dark/light PNG diff (light=${lightPng.length}B, dark=${darkPng.length}B)`);
  } finally {
    await cdp.send('Target.closeTarget', { targetId });
  }
}

async function runLiveMcpStdio(baseUrl) {
  const proc = spawn(binary, ['--mcp', `${baseUrl}/mcp/page`], {
    stdio: ['pipe', 'pipe', 'pipe'],
  });
  let outBuf = '';
  let errBuf = '';
  proc.stdout.on('data', (c) => { outBuf += c.toString('utf8'); });
  proc.stderr.on('data', (c) => { errBuf += c.toString('utf8'); });

  const requests = [
    { jsonrpc: '2.0', id: 1, method: 'initialize', params: { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'bloodwright-e2e', version: '1.0' } } },
    { jsonrpc: '2.0', method: 'notifications/initialized' },
    { jsonrpc: '2.0', id: 2, method: 'tools/list' },
    { jsonrpc: '2.0', id: 3, method: 'tools/call', params: { name: 'browser_console_messages', arguments: {} } },
    { jsonrpc: '2.0', id: 4, method: 'tools/call', params: { name: 'browser_wait_for', arguments: { selector: '#late', text: 'DELAYED_OK', timeout_ms: 500, step_ms: 40 } } },
    { jsonrpc: '2.0', id: 5, method: 'tools/call', params: { name: 'browser_screenshot', arguments: { width: 160, height: 120 } } },
    { jsonrpc: '2.0', id: 6, method: 'tools/call', params: { name: 'browser_navigate', arguments: { url: 'data:text/html,<title>McpDataNav</title><script>console.log("mcp-nav-ok");</script><h1>Hi</h1>' } } },
    { jsonrpc: '2.0', id: 7, method: 'tools/call', params: { name: 'browser_console_messages', arguments: {} } },
  ];
  for (const r of requests) {
    proc.stdin.write(`${JSON.stringify(r)}\n`);
  }
  proc.stdin.end();
  const [code] = await once(proc, 'exit');
  assert.equal(code, 0, `vixen --mcp exited with code ${code}; stderr=${errBuf}`);

  const lines = outBuf.trim().split('\n').filter(Boolean).map((l) => JSON.parse(l));
  assert.equal(lines.length, 7, `expected 7 MCP responses, got ${lines.length}`);

  const toolNames = lines[1].result.tools.map((t) => t.name);
  for (const expected of ['browser_navigate', 'browser_reload', 'browser_screenshot', 'browser_wait_for', 'browser_console_messages']) {
    assert.ok(toolNames.includes(expected), `missing MCP tool ${expected}`);
  }

  const cons1 = JSON.parse(lines[2].result.content[0].text);
  assert.ok(cons1.messages.some((m) => m.includes('mcp-live-console-ok:')));

  const waitRes = JSON.parse(lines[3].result.content[0].text);
  assert.equal(waitRes.matched, true);

  const shotRes = JSON.parse(lines[4].result.content[0].text);
  const shotPng = Buffer.from(shotRes.data, 'base64');
  assert.equal(shotPng.subarray(0, 8).toString('hex'), PNG_MAGIC_HEX);

  const navRes = JSON.parse(lines[5].result.content[0].text);
  assert.equal(navRes.title, 'McpDataNav');

  const cons2 = JSON.parse(lines[6].result.content[0].text);
  assert.ok(cons2.messages.includes('mcp-nav-ok'));
  console.log(`PASS MCP stdio (vixen --mcp): ${toolNames.length} tools, navigate, wait_for, console_messages, PNG=${shotPng.length}B`);
}

async function runLiveMcpHttp(httpBase, fixtureBase, userDataDir) {
  const postMcp = async (msg) => {
    const res = await fetch(`${httpBase}/mcp`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(msg),
    });
    if (res.status === 204) return null;
    assert.equal(res.status, 200);
    return res.json();
  };

  const init = await postMcp({
    jsonrpc: '2.0', id: 1, method: 'initialize',
    params: { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'e2e-http', version: '1.0' } },
  });
  assert.equal(init.result.protocolVersion, '2025-11-25');
  await postMcp({ jsonrpc: '2.0', method: 'notifications/initialized' });

  const nav = await postMcp({
    jsonrpc: '2.0', id: 2, method: 'tools/call',
    params: { name: 'browser_navigate', arguments: { url: `${fixtureBase}/mcp/page`, width: 200, height: 140 } },
  });
  const navPayload = JSON.parse(nav.result.content[0].text);
  assert.ok(navPayload.title.startsWith('MCP Live Page'));

  const rel = await postMcp({
    jsonrpc: '2.0', id: 3, method: 'tools/call',
    params: { name: 'browser_reload', arguments: { session_id: navPayload.session_id } },
  });
  const relPayload = JSON.parse(rel.result.content[0].text);
  assert.equal(relPayload.reloaded, true);
  assert.notEqual(relPayload.title, navPayload.title);

  const shotPath = join(userDataDir, 'mcp-live-shot.png');
  const shot = await postMcp({
    jsonrpc: '2.0', id: 4, method: 'tools/call',
    params: { name: 'browser_screenshot', arguments: { session_id: navPayload.session_id, path: shotPath } },
  });
  const shotPayload = JSON.parse(shot.result.content[0].text);
  assert.equal(shotPayload.path, shotPath);
  const diskPng = readFileSync(shotPath);
  assert.equal(diskPng.subarray(0, 8).toString('hex'), PNG_MAGIC_HEX);
  console.log(`PASS MCP HTTP (/mcp): live browser_navigate, browser_reload, file screenshot=${diskPng.length}B`);
}

const fixture = createFixtureServer();
const userDataDir = mkdtempSync(join(tmpdir(), 'vixen-bloodwright-e2e-'));
let vixenProc = null;
let cdp = null;

try {
  fixture.listen(0, '127.0.0.1');
  await once(fixture, 'listening');
  const fixtureBase = `http://127.0.0.1:${fixture.address().port}`;

  const started = await spawnVixenCdp(userDataDir);
  vixenProc = started.proc;
  const parsedWs = new URL(started.wsUrl);
  const httpBase = `http://${parsedWs.host}`;

  const verResp = await fetch(`${httpBase}/json/version`);
  assert.equal(verResp.status, 200);
  const verJson = await verResp.json();
  assert.equal(verJson.webSocketDebuggerUrl, started.wsUrl);

  cdp = await CdpClient.connect(started.wsUrl);
  await runSpa1AuthCookies(cdp, fixtureBase);
  await runSpa2TodoMvc(cdp, fixtureBase);
  await runSpa3FetchInitBinding(cdp, fixtureBase);
  await runSpa4EmulatedMediaScreenshot(cdp, fixtureBase);
  await runLiveMcpHttp(httpBase, fixtureBase, userDataDir);
  await runLiveMcpStdio(fixtureBase);

  console.log('Bloodwright V5 E2E: ALL 4 SPAs + live MCP (stdio & HTTP) PASSED');
} finally {
  if (cdp) cdp.close();
  if (vixenProc) {
    vixenProc.kill('SIGTERM');
    await Promise.race([
      once(vixenProc, 'exit'),
      new Promise((r) => setTimeout(r, 3000)),
    ]);
  }
  await new Promise((r) => fixture.close(r));
  rmSync(userDataDir, { recursive: true, force: true });
}