import assert from 'node:assert/strict';
import { access } from 'node:fs/promises';
import { constants } from 'node:fs';
import { isAbsolute, resolve } from 'node:path';
import process from 'node:process';
import { test } from 'node:test';

const driverPort = process.env.SC_WEBDRIVER_PORT;
assert.ok(driverPort, 'SC_WEBDRIVER_PORT must name the harness driver port');
const driverUrl = new URL(`http://127.0.0.1:${driverPort}/`);
const elementKey = 'element-6066-11e4-a52e-4f735466cecf';

async function driverRequest(method: string, route: string, body?: unknown) {
  const response = await fetch(new URL(route.replace(/^\/+/, ''), driverUrl), {
    method,
    signal: AbortSignal.timeout(30_000),
    headers: body === undefined ? undefined : { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const payload = response.status === 204 ? {} : await response.json();
  const value = payload.value;
  if (!response.ok || value?.error) {
    throw new Error(
      `WebDriver ${method} ${route} failed (${response.status}): ${JSON.stringify(payload)}`,
    );
  }
  return value;
}

async function findElement(sessionId: string, selector: string) {
  const result = await driverRequest('POST', `/session/${sessionId}/element`, {
    using: 'css selector',
    value: selector,
  });
  const id = result[elementKey];
  assert.equal(typeof id, 'string', `WebDriver did not return an element for ${selector}`);
  return id as string;
}

async function waitFor(sessionId: string, selector: string, text = '') {
  await driverRequest('POST', `/session/${sessionId}/execute/async`, {
    script: `const [selector, text, done] = arguments;
      const ready = () => { const node = document.querySelector(selector); return node && node.textContent.includes(text); };
      if (ready()) return done(true);
      const observer = new MutationObserver(() => { if (ready()) { observer.disconnect(); done(true); } });
      observer.observe(document.documentElement, { childList: true, subtree: true, characterData: true, attributes: true });`,
    args: [selector, text],
  });
}

test(
  'desktop browses a seeded issue through the Tauri bridge',
  { timeout: 90_000 },
  async () => {
    const application = process.env.SC_DESKTOP_BINARY;
    assert.ok(application, 'SC_DESKTOP_BINARY must name the built desktop executable');
    assert.ok(isAbsolute(application), 'SC_DESKTOP_BINARY must be an absolute path');
    await access(resolve(application), constants.X_OK);

    const session = await driverRequest('POST', '/session', {
      capabilities: {
        alwaysMatch: {
          browserName: 'wry',
          'tauri:options': { application: resolve(application) },
        },
      },
    });
    const sessionId = session.sessionId;
    assert.equal(typeof sessionId, 'string', 'WebDriver did not return a session ID');

    try {
      await waitFor(sessionId, '[data-ready="true"]');
      const heading = await findElement(sessionId, 'h1');
      assert.equal(await driverRequest('GET', `/session/${sessionId}/element/${heading}/text`), 'Ready issues');

      const selector = '[data-testid="issue-list"] button[data-issue-id="run-phase-j.10"]';
      await waitFor(sessionId, selector, 'phase-j wave 4 (release 0.7.0)');
      const issue = await findElement(sessionId, selector);
      await driverRequest('POST', `/session/${sessionId}/element/${issue}/click`, {});
      await waitFor(sessionId, '[data-testid="issue-detail"] h2', 'phase-j wave 4 (release 0.7.0)');
      const detail = await findElement(sessionId, '[data-testid="issue-detail"] h2');
      assert.equal(
        await driverRequest('GET', `/session/${sessionId}/element/${detail}/text`),
        'phase-j wave 4 (release 0.7.0)',
      );
    } finally {
      await driverRequest('DELETE', `/session/${sessionId}`);
    }
  },
);
