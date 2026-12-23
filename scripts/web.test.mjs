import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { startFixture } from './web-fixture.mjs';

let fixture;
before(async () => { fixture = await startFixture(); });
after(() => fixture?.close());

// Unlike isVisible(), this also detects clipping, overlays and off-screen controls.
function hitAtCenter(el) {
  const r = el.getBoundingClientRect();
  return r.width > 0 && r.height > 0 && r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight &&
    el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
}

async function railState(page, expanded) {
  const toggle = page.locator('#btnToggleRail');
  await page.locator('#btnAudit').waitFor({ state: expanded ? 'visible' : 'hidden' });
  assert.equal(await toggle.getAttribute('aria-controls'), 'studioRailTools');
  assert.equal(await toggle.getAttribute('aria-expanded'), String(expanded));
  assert.ok(await toggle.evaluate(hitAtCenter), 'rail toggle must remain on screen and clickable');
}

async function moreState(page, expanded) {
  const more = page.locator('#btnMoreTools');
  assert.equal(await more.getAttribute('aria-controls'), 'railMoreTools');
  assert.equal(await more.getAttribute('aria-expanded'), String(expanded));
  await page.locator('#railMoreTools #btnBrush').waitFor({ state: expanded ? 'visible' : 'hidden' });
}

for (const advanced of [false, true]) {
  test(`rail restores the ${advanced ? 'open' : 'never-opened'} advanced group without closing its dock`, async t => {
    const page = await fixture.open(t);
    const toggle = page.locator('#btnToggleRail');
    const more = page.locator('#btnMoreTools');
    const tools = page.locator('#studioRailTools');
    await railState(page, true);
    await moreState(page, false);
    if (advanced) {
      await more.click();
      await moreState(page, true);
    }
    await page.locator(advanced ? '#btnBrush' : '#btnClip').click();
    const option = page.locator(advanced ? '#brushDock #brushRadSlider' : '#clipDock #clipYMax');
    await option.waitFor();
    const initial = await option.inputValue();
    await option.press(initial === await option.getAttribute('min') ? 'End' : 'Home');
    const chosen = await option.inputValue();
    assert.notEqual(chosen, initial);

    await toggle.click();
    await railState(page, false);
    await option.waitFor();
    await page.keyboard.press('Tab');
    assert.ok(!await tools.evaluate(el => el.contains(document.activeElement)), 'Tab entered the collapsed tools');
    assert.deepEqual(await tools.locator('button').evaluateAll(buttons => buttons.filter(b => {
      b.focus();
      return b === document.activeElement;
    }).map(b => b.id)), [], 'collapsed tools must not take focus');

    await toggle.press(advanced ? 'Enter' : 'Space');
    await railState(page, true);
    await moreState(page, advanced);
    if (advanced) {
      await more.click();
      await moreState(page, false);
      await option.waitFor();
      await more.press('Space');
      await moreState(page, true);
    }
    await toggle.dblclick();
    await railState(page, true);
    await moreState(page, advanced);
    await toggle.click({ clickCount: 3 });
    await railState(page, false);
    await option.waitFor();
    assert.equal(await option.inputValue(), chosen, 'the open dock must retain its chosen value');
  });
}

function twoColumns([a, b, c, d]) {
  assert.ok(a.x + a.width <= b.x + 1 && Math.abs(a.y - b.y) <= 2, 'first pair must be side by side');
  assert.ok(c.y >= a.y + a.height - 1 && Math.abs(c.y - d.y) <= 2, 'next pair must form a second row');
  assert.ok(Math.abs(a.x - c.x) <= 2 && Math.abs(b.x - d.x) <= 2, 'both rows must share two columns');
}

function overlaps(a, b) {
  return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
}

test('short viewport: two columns, unobstructed toggle and last tool reachable by wheel', async t => {
  const page = await fixture.open(t, { viewport: { width: 1024, height: 400 }, reducedMotion: 'reduce', warnings: true });
  const box = selector => page.locator(selector).boundingBox();
  const footer = page.locator('#fallbackAtlasFooterBar');
  await footer.waitFor();
  await page.locator('#crashRecoveryBanner').waitFor();
  if (await page.locator('#clientJarBackdrop').isVisible()) await page.locator('#btnCloseClientJarModal').click();
  await page.locator('#btnMoreTools').click();
  await moreState(page, true);
  await railState(page, true);
  twoColumns(await Promise.all(['#btnAudit', '#btnClip', '#btnPartsHistory', '#btnArch'].map(box)));
  twoColumns(await Promise.all(['#btnBrush', '#btnPin', '#btnMeasure', '#btnPlan'].map(box)));
  const rail = await box('#studioToolRail');
  for (const bar of ['.topbar', '#crashRecoveryBanner', '#fallbackAtlasFooterBar']) {
    assert.ok(!overlaps(rail, await box(bar)), `rail overlaps ${bar}`);
  }

  const last = page.locator('#railMoreTools button').last();
  const before = await last.boundingBox();
  const more = await box('#btnMoreTools');
  await page.mouse.move(more.x + more.width / 2, more.y + more.height / 2);
  await page.mouse.wheel(0, 1000);
  await page.waitForFunction(hitAtCenter, await last.elementHandle());
  const end = await last.boundingBox();
  assert.ok(end.y < before.y, 'the wheel must actually scroll the tools');
  assert.ok(end.y + end.height <= (await footer.boundingBox()).y, 'last tool must clear the footer');
  await railState(page, true);
  await page.mouse.click(end.x + end.width / 2, end.y + end.height / 2);
  await page.locator('#perturbDock').waitFor();
});

async function iconOnly(button) {
  await button.waitFor();
  const text = (await button.innerText()).trim();
  assert.ok(!text || /^[x\u00d7\u2715-\u2718]$/iu.test(text), `unexpected visible button label: ${text}`);
  assert.ok(text || await button.locator('svg, img').first().isVisible(), 'missing visible button icon');
}

async function reducedMotion(locator) {
  const moving = await locator.evaluateAll(nodes => nodes.flatMap(el => {
    const css = getComputedStyle(el);
    const long = times => times.split(',').some(t => parseFloat(t) * (t.trim().endsWith('ms') ? 1 : 1000) > 1);
    const animated = css.animationName !== 'none' && long(css.animationDuration);
    const transitioning = /\b(all|transform|translate|scale|rotate|inset|top|left)\b/.test(css.transitionProperty) && long(css.transitionDuration);
    return animated || transitioning ? [el.id || el.className] : [];
  }));
  assert.deepEqual(moving, [], 'reduced motion must suppress panel and control movement');
}

for (const [opener, id] of [['#btnStudio', '#studioBackdrop']]) {
  test(`${id}: named icon-only close works with reduced motion`, async t => {
    const page = await fixture.open(t, { reducedMotion: 'reduce' });
    await page.locator(opener).click();
    const layer = page.locator(id);
    const close = layer.locator('.studio-head').getByRole('button', { name: /\u5173\u95ed|close/i });
    await iconOnly(close);
    await reducedMotion(page.locator(`${id}, ${id} .studio-modal, #btnToggleRail`));
    await close.click();
    await layer.waitFor({ state: 'hidden' });
  });
}

test('Studio loads under its strict CSP without removed Task Wizard controls', async t => {
  const page = await fixture.open(t);
  assert.equal(await page.locator('#btnTaskWizard').count(), 0);
  assert.equal(await page.locator('#taskWizardBackdrop').count(), 0);
});

test('file:// manual: sound icon has an accessible name and toggles both ways offline', async t => {
  const page = await fixture.open(t, { manual: true });
  assert.equal(new URL(page.url()).protocol, 'file:');
  const sound = page.getByRole('button', { name: /\u97f3\u6548|sound/i });
  await sound.focus();
  await iconOnly(sound);
  const off = await sound.ariaSnapshot();
  await sound.click();
  await iconOnly(sound);
  assert.notEqual(await sound.ariaSnapshot(), off, 'name or pressed state must announce the sound change');
  await sound.press('Space');
  await iconOnly(sound);
  assert.equal(await sound.ariaSnapshot(), off);
});

test('Studio language selector switches UI between Chinese, English and Spanish', async t => {
  const page = await fixture.open(t, { locale: 'zh-CN' });
  const sel = page.locator('#langSel');
  const studioBtn = page.locator('#btnStudio');
  assert.equal(await sel.inputValue(), 'zh');
  assert.equal(await page.evaluate(() => document.documentElement.lang), 'zh-CN');
  await sel.selectOption('en');
  assert.equal(await page.evaluate(() => document.documentElement.lang), 'en');
  assert.match(await studioBtn.innerText(), /Render/i);
  await sel.selectOption('es');
  assert.equal(await page.evaluate(() => document.documentElement.lang), 'es');
  assert.equal(await page.evaluate(() => localStorage.getItem('ouranix_lang')), 'es');
  assert.match(await page.locator('#btnManual').getAttribute('aria-label'), /Manual de usuario/);
  await sel.selectOption('zh');
  assert.equal(await page.evaluate(() => document.documentElement.lang), 'zh-CN');
  assert.match(await studioBtn.innerText(), /渲染工坊/);
  assert.equal(await page.locator('#btnManual').getAttribute('aria-label'), '使用手册');
});

test('Studio defaults to English under an en-US browser locale and switches to Chinese', async t => {
  const page = await fixture.open(t, { locale: 'en-US' });
  const sel = page.locator('#langSel');
  const studioBtn = page.locator('#btnStudio');
  assert.equal(await sel.inputValue(), 'en');
  assert.equal(await page.evaluate(() => document.documentElement.lang), 'en');
  assert.match(await studioBtn.innerText(), /Render/i);
  await sel.selectOption('zh');
  assert.equal(await page.evaluate(() => document.documentElement.lang), 'zh-CN');
  assert.match(await studioBtn.innerText(), /渲染工坊/);
});

test('?lang=es applies Spanish in Studio and the manual, persists across reloads, and es-* locales are detected', async t => {
  const page = await fixture.open(t, { locale: 'zh-CN', search: '?lang=es' });
  assert.equal(await page.locator('#langSel').inputValue(), 'es');
  assert.equal(await page.evaluate(() => document.documentElement.lang), 'es');
  assert.match(await page.locator('#btnManual').getAttribute('aria-label'), /Manual de usuario/);
  assert.ok(!/[\u3400-\u9fff]/.test(await page.locator('.cluster').first().innerText()), 'no CJK left in the top bar');
  await page.reload({ waitUntil: 'load' });
  assert.equal(await page.evaluate(() => localStorage.getItem('ouranix_lang')), 'es');
  const manual = await fixture.open(t, { manual: true, locale: 'zh-CN', search: '?lang=es' });
  assert.equal(await manual.evaluate(() => document.documentElement.lang), 'es');
  const detected = await fixture.open(t, { locale: 'es-MX' });
  assert.equal(await detected.evaluate(() => document.documentElement.lang), 'es');
});

test('?lang=zh and ?lang=en are unchanged by the Spanish dictionary', async t => {
  const zh = await fixture.open(t, { locale: 'en-US', search: '?lang=zh' });
  assert.equal(await zh.evaluate(() => document.documentElement.lang), 'zh-CN');
  assert.equal(await zh.locator('#btnManual').getAttribute('aria-label'), '使用手册');
  const en = await fixture.open(t, { locale: 'zh-CN', search: '?lang=en' });
  assert.equal(await en.evaluate(() => document.documentElement.lang), 'en');
  assert.notEqual(await en.locator('#btnManual').getAttribute('aria-label'), '使用手册');
  assert.ok(!/[\u3400-\u9fff]/.test(await en.locator('#btnManual').getAttribute('aria-label')));
});

test('free-fly: E and Space rise, Q descends, Shift is turbo, blur releases held keys', async t => {
  const page = await fixture.open(t);
  await page.evaluate(async () => {
    const { Object3D } = await import('three');
    const lookAt = Object3D.prototype.lookAt;
    Object3D.prototype.lookAt = function (...args) {
      if (this.isPerspectiveCamera) window.testCamera = this;
      return lookAt.apply(this, args);
    };
  });
  await page.waitForFunction(() => window.testCamera);
  const pos = () => page.evaluate(() => window.testCamera.position.toArray());
  // Frame time is capped at 50 ms, so slow software rendering moves less per second: compare rates per frame.
  const fly = frames => page.evaluate(n => new Promise(done => {
    const from = window.testCamera.position.clone();
    const tick = () => (n-- > 0 ? requestAnimationFrame(tick) : done([window.testCamera.position.y - from.y, window.testCamera.position.distanceTo(from)]));
    tick();
  }), frames);
  const still = async why => { const before = await pos(); await fly(4); assert.deepEqual(await pos(), before, why); };

  for (const [key, sign] of [['Space', 1], ['KeyE', 1], ['KeyQ', -1]]) {
    await page.keyboard.down(key);
    const [dy] = await fly(6);
    await page.keyboard.up(key);
    assert.ok(dy * sign > 0, `${key} moved ${dy}`);
  }
  await still('released keys must stop the camera');

  await page.keyboard.down('ShiftLeft');
  await still('Shift alone must not move the camera');
  await page.keyboard.up('ShiftLeft');

  await page.keyboard.down('KeyQ');
  await page.evaluate(() => window.dispatchEvent(new Event('blur')));
  await still('blur must release Q');
  await page.keyboard.up('KeyQ');

  const speed = () => page.evaluate(() => new Promise(done => {
    const from = window.testCamera.position.clone(); const t0 = performance.now(); let n = 0;
    const tick = () => (++n < 12 ? requestAnimationFrame(tick) : done(window.testCamera.position.distanceTo(from) / (performance.now() - t0)));
    requestAnimationFrame(tick);
  }));
  await page.keyboard.down('KeyW');
  const walk = await speed();
  await page.keyboard.down('ShiftLeft');
  const turbo = await speed();
  await page.keyboard.up('ShiftLeft');
  await page.keyboard.up('KeyW');
  assert.ok(turbo > walk * 2, `Shift turbo: ${walk} -> ${turbo}`);
});

const countDraws = page => page.evaluate(() => {
  const gl = WebGL2RenderingContext.prototype;
  const clear = gl.clear;
  window.draws = 0;
  gl.clear = function (...args) { window.draws++; return clear.apply(this, args); };
});

test('a still view is redrawn about 10 times per second, a moving camera on every frame', async t => {
  const page = await fixture.open(t);
  await countDraws(page);
  const watch = ms => page.evaluate(ms => new Promise(done => {
    const from = window.draws; const t0 = performance.now(); let frames = 0;
    const tick = () => (performance.now() - t0 < ms ? (frames++, requestAnimationFrame(tick)) : done({ frames, draws: window.draws - from }));
    requestAnimationFrame(tick);
  }), ms);

  const still = await watch(2000);
  assert.ok(still.draws > 0 && still.draws <= 22, `still: ${JSON.stringify(still)}`);

  await page.keyboard.down('KeyW');
  const flying = await watch(1000);
  await page.keyboard.up('KeyW');
  assert.ok(flying.frames > 0 && flying.draws >= flying.frames - 1, `flying: ${JSON.stringify(flying)}`);
});

test('a still view is redrawn at once for a click, new or removed blocks and a camera jump', async t => {
  let server;
  const page = await fixture.open(t, { onSocket: socket => { server = socket; } });
  await countDraws(page);
  // With the clock stopped the periodic redraw never comes due, so only a change can draw.
  await page.evaluate(() => { const now = performance.now(); performance.now = () => now; });
  const settled = () => page.evaluate(() => new Promise(done => {
    let frames = 4;
    const tick = () => (frames-- > 0 ? requestAnimationFrame(tick) : done(window.draws));
    tick();
  }));
  await settled();
  const chunk = Buffer.alloc(24 + 3 * 16);
  chunk.write('OCH3');
  chunk.writeUInt32LE(3, 16);
  for (const [change, act] of [
    ['click', () => page.locator('#btnShadow').click()],
    ['new blocks', () => server.send(chunk)],
    ['removed blocks', () => server.send(JSON.stringify({ type: 'evict_chunks', chunks: [[0, 0]] }))],
    ['camera jump', () => server.send(JSON.stringify({ type: 'focus_camera', cam: [9, 99, 9], look_at: [0, 90, 0] }))],
  ]) {
    const before = await settled();
    assert.equal(await settled(), before, `nothing changed before: ${change}`);
    await act();
    await page.waitForFunction(n => window.draws > n, before, { timeout: 3000 }).catch(() => assert.fail(`not redrawn after: ${change}`));
  }
});
