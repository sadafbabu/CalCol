import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import vm from "node:vm";

const updateScript = readFileSync(new URL("../public/pwa-update.js", import.meta.url), "utf8");
const workerScript = readFileSync(new URL("../public/sw.js", import.meta.url), "utf8");

class FakeWorker extends EventTarget {
  state = "installed";
  constructor(onMessage) { super(); this.onMessage = onMessage; }
  postMessage(message) { this.onMessage(message); }
}
function updateHarness({ online = true, updateFails = false, waiting = false } = {}) {
  const sw = new EventTarget();
  const calls = { register: 0, check: 0, reload: 0, activate: 0 };
  const worker = new FakeWorker((message) => {
    assert.equal(message.type, "CALCOL_SKIP_WAITING");
    calls.activate++;
    sw.controller = worker;
    sw.dispatchEvent(new Event("controllerchange"));
  });
  const reg = {
    waiting: waiting ? worker : null, installing: null,
    async update() { calls.check++; if (updateFails) throw Error("network failure"); },
  };
  sw.register = async (path, options) => {
    assert.equal(path, "./sw.js");
    assert.equal(options.updateViaCache, "none");
    calls.register++;
    return reg;
  };
  const window = new EventTarget();
  window.location = { reload() { calls.reload++; } };
  const context = { window, navigator: { serviceWorker: sw, onLine: online },
    CustomEvent, setTimeout, clearTimeout };
  vm.runInNewContext(updateScript, context);
  return { window, calls };
}
test("manual update refreshes only after an online update check", async () => {
  const { window, calls } = updateHarness();
  await window.__calcolRequestUpdate();
  assert.deepEqual(calls, { register: 1, check: 1, reload: 1, activate: 0 });
});
test("waiting update waits for controllerchange before reload", async () => {
  const { window, calls } = updateHarness({ waiting: true });
  await window.__calcolRequestUpdate();
  assert.equal(calls.activate, 1);
  assert.equal(calls.reload, 1);
});
test("offline does not reload or check a network service", async () => {
  const { window, calls } = updateHarness({ online: false });
  await window.__calcolRequestUpdate();
  assert.equal(calls.reload, 0); assert.equal(calls.register, 0);
  assert.match(window.__calcolUpdateStatus(), /Offline/);
});
test("failed update leaves existing app open and reports retry", async () => {
  const { window, calls } = updateHarness({ updateFails: true });
  await window.__calcolRequestUpdate();
  assert.equal(calls.reload, 0);
  assert.match(window.__calcolUpdateStatus(), /Try again/);
});

function workerHarness() {
  const root = "https://example.test/CalCol/";
  const handlers = new Map();
  const saved = new Map();
  const deleted = [];
  const cache = {
    async addAll(requests) { for (const req of requests) saved.set(req.url, new Response("asset")); },
    async put(key, response) { saved.set(typeof key === "string" ? key : key.url, response); },
    async match(key) { return saved.get(typeof key === "string" ? key : key.url); },
  };
  const self = {
    registration: { scope: root },
    addEventListener(type, handler) { handlers.set(type, handler); },
    clients: { async claim() {} },
    async skipWaiting() {},
  };
  let network = true;
  const context = {
    self, URL, Request, Response, AbortController, setTimeout, clearTimeout,
    caches: {
      async open() { return cache; },
      async keys() { return ["calcol-v0.1.0-alpha.2", "calcol-v0.1.0-alpha.3", "unrelated-app"]; },
      async delete(key) { deleted.push(key); },
    },
    async fetch(url) {
      if (!network) throw Error("offline");
      if (String(url).endsWith("index.html")) {
        return new Response('<link rel="stylesheet" href="/CalCol/main-deadbeef.css"><link rel="modulepreload" href="/CalCol/calcol-cafe.js"><link rel="preload" href="/CalCol/calcol-cafe_bg.wasm"><script src="./pwa-update.js"></script>');
      }
      throw Error("optional CDN unavailable");
    },
  };
  vm.runInNewContext(workerScript, context);
  const trigger = async (type, data = {}) => {
    let promise;
    handlers.get(type)({ ...data, waitUntil(p) { promise = p; }, respondWith(p) { promise = p; } });
    return await promise;
  };
  return { root, saved, deleted, trigger, setOffline() { network = false; } };
}
test("install caches actual Trunk JS, WASM and CSS before first offline startup", async () => {
  const { root, saved, setOffline, trigger } = workerHarness();
  await trigger("install");
  for (const file of ["index.html", "main-deadbeef.css", "calcol-cafe.js", "calcol-cafe_bg.wasm", "pwa-update.js"]) {
    assert.ok(saved.has(root + file), file);
  }
  setOffline();
  const page = await trigger("fetch", { request: { url: root, mode: "navigate", method: "GET" } });
  assert.match(await page.text(), /calcol-cafe_bg.wasm/);
});
test("activation deletes only previous CalCol caches and ignores sibling sites", async () => {
  const { deleted, trigger } = workerHarness();
  await trigger("activate");
  assert.deepEqual(deleted, ["calcol-v0.1.0-alpha.2"]);
  assert.equal(await trigger("fetch", { request: { url: "https://example.test/Other/index.html", mode: "navigate", method: "GET" } }), undefined);
});
