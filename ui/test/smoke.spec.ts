import { expect, test } from '@playwright/test';
import { startDaemon, stopDaemon } from './daemon';

let daemon: Awaited<ReturnType<typeof startDaemon>>;
test.beforeAll(async ({}, info) => { info.setTimeout(720_000); daemon = await startDaemon(); });
test.afterAll(async () => { if (daemon) await stopDaemon(daemon); });

test('web UI browses a seeded issue and API routes keep priority', async ({ page, request }) => {
  await page.goto(`${daemon.url}/`);
  await expect(page.getByRole('heading', { name: 'Ready issues' })).toBeVisible();
  const issue = page.getByTestId('issue-list').locator('[data-issue-id="run-phase-j.10"]');
  await expect(issue).toContainText('phase-j wave 4 (release 0.7.0)');
  await issue.click();
  await expect(page.getByTestId('issue-detail').locator('h2')).toHaveText('phase-j wave 4 (release 0.7.0)');
  await expect(page.getByTestId('issue-detail')).toContainText('run-phase-j.10');
  await page.goto(`${daemon.url}/no-such-screen`);
  await expect(page.getByRole('heading', { name: 'Ready issues' })).toBeVisible();
  const health = await request.get(`${daemon.url}/health`);
  expect(await health.text()).toContain('ok');
});
