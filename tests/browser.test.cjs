const { chromium } = require('playwright');
const { createServer } = require('node:http');
const { readFile, stat, mkdir } = require('node:fs/promises');
const path = require('node:path');
const assert = require('node:assert/strict');
const dist = path.resolve(__dirname, '../dist');
const shots = process.env.CALCOL_SCREENSHOT_DIR || '/tmp/calcol-screenshots';
let serveUpdate = false;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.svg': 'image/svg+xml', '.webmanifest': 'application/manifest+json' };
const server = createServer(async (req, res) => {
  try {
    const u = new URL(req.url, 'http://127.0.0.1');
    if (!u.pathname.startsWith('/CalCol/')) return res.writeHead(404).end();
    let filename = path.join(dist, u.pathname.slice('/CalCol/'.length) || 'index.html');
    if ((await stat(filename)).isDirectory()) filename = path.join(filename, 'index.html');
    res.setHeader('Content-Type', types[path.extname(filename)] || 'application/octet-stream');
    res.setHeader('Cache-Control','no-cache');
    let data = await readFile(filename);
    if (serveUpdate && u.pathname === '/CalCol/sw.js') {
      data = data.toString().replace('calcol-v0.1.0-alpha.3', 'calcol-test-update');
    }
    res.end(data);
  } catch { res.writeHead(404).end(); }
});
server.listen(0, '127.0.0.1', async () => {
  let browser;
  try {
    await mkdir(shots, {recursive:true});
    browser = await chromium.launch({ headless: true });
    const url = 'http://127.0.0.1:' + server.address().port + '/CalCol/';
    const ctx = await browser.newContext({ viewport:{width:390,height:844} });
    const page = await ctx.newPage();
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    await page.goto(url);
    await page.getByRole('button',{name:'Open calculation history'}).waitFor();
    assert.equal(await page.locator('header button').count(),2);
    assert.equal(await page.locator('header').getByText('Install',{exact:true}).count(),0);
    await page.keyboard.type('2+3');
    await page.keyboard.press('Enter');
    await page.getByRole('button',{name:'Open calculation history'}).click();
    await page.getByRole('dialog',{name:'Calculation History'}).waitFor();
    assert.match(await page.locator('.history-list').innerText(), /= 5/);
    await page.keyboard.press('Escape');
    assert.equal(await page.getByRole('dialog').count(),0);
    assert.equal(await page.evaluate(()=>document.activeElement.getAttribute('aria-label')),'Open calculation history');
    console.log('PASS calculator keyboard, History and focus restoration');
    for (const [w,h] of [[320,568],[360,640],[390,844],[768,1024],[1024,768],[1366,768],[1920,1080],[844,390]]) {
      await page.setViewportSize({width:w,height:h});
      for (const name of ['Calc','Units','Prog','Finance']) {
        await page.getByRole('navigation',{name:'Primary navigation'}).getByRole('button',{name,exact:true}).click();
        await page.getByRole('navigation',{name:'Primary navigation'}).getByRole('button',{name,exact:true}).getAttribute('aria-pressed').then(x=>assert.equal(x,'true'));
        const rect = await page.evaluate(() => ({
          overflow:document.documentElement.scrollWidth > innerWidth,
          header:document.querySelector('header').getBoundingClientRect().bottom,
          nav:document.querySelector('nav').getBoundingClientRect().bottom,
          viewport:innerHeight
        }));
        assert.equal(rect.overflow,false, name+' '+w+'x'+h);
        assert.ok(rect.nav <= rect.viewport+1, name+' nav clipped');
      }
      await page.getByRole('navigation',{name:'Primary navigation'}).getByRole('button',{name:'Calc',exact:true}).click();
      // The standard portrait and landscape viewports must expose every
      // scientific/numeric key without scrolling or hidden touch targets.
      const geometry = await page.evaluate(() => {
        const shell = document.querySelector('.primary-column').getBoundingClientRect();
        return [...document.querySelectorAll('.cw-sci, .cw-key')].map(key => {
          const r = key.getBoundingClientRect();
          return {label:key.innerText, height:r.height, top:r.top, bottom:r.bottom, shellTop:shell.top, shellBottom:shell.bottom};
        });
      });
      assert.equal(geometry.length, 38);
      for (const key of geometry) {
        assert.ok(key.height >= 43.5, 'short key '+key.label+' at '+w+'x'+h+': '+key.height);
        assert.ok(key.top >= key.shellTop-1 && key.bottom <= key.shellBottom+1,
          'calculator key clipped '+key.label+' at '+w+'x'+h);
      }
      await page.screenshot({path:path.join(shots,'calcol-'+w+'x'+h+'.png')});
      console.log('PASS viewport '+w+'x'+h+' all four modes');
    }
    await page.waitForFunction(()=>Boolean(navigator.serviceWorker.controller),{},{timeout:30000});
    const assets=await page.evaluate(async()=>{const c=await caches.open('calcol-v0.1.0-alpha.3');return (await c.keys()).map(r=>r.url);});
    assert.ok(assets.some(u=>u.endsWith('.wasm'))); assert.ok(assets.some(u=>u.includes('calcol-')&&u.endsWith('.js')));
    await ctx.setOffline(true);
    await page.reload({waitUntil:'domcontentloaded'});
    await page.getByRole('button',{name:'Open calculation history'}).waitFor();
    await page.getByRole('button',{name:'Check for app updates and reload'}).click();
    await page.getByText('Offline. Reconnect to check for updates.').waitFor();
    await page.getByRole('button',{name:'Open calculation history'}).click();
    assert.match(await page.locator('.history-list').innerText(), /= 5/);
    await page.keyboard.press('Escape');
    console.log('PASS first controlled offline reload, app assets and history retained');
    await ctx.setOffline(false);
    serveUpdate = true;
    const reload=page.waitForEvent('load',{timeout:45000});
    await page.getByRole('button',{name:'Check for app updates and reload'}).click();
    await reload;
    assert.ok(await page.evaluate(async()=> (await caches.keys()).includes('calcol-test-update')));
    await page.getByRole('button',{name:'Open calculation history'}).waitFor();
    await page.getByRole('button',{name:'Open calculation history'}).click();
    assert.match(await page.locator('.history-list').innerText(), /= 5/);
    assert.deepEqual(errors,[]);
    console.log('PASS new service worker activated before online reload, retained history; no uncaught browser exceptions');
    await ctx.close();
  } catch (e) { console.error(e); process.exitCode=1; }
  finally { if(browser) await browser.close(); server.close(); }
});
