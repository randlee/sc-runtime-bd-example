import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { fakeClient, type AppClient, type Envelope } from 'sc-runtime-ui';
import type { components } from '../src/api/types';
import IssueDetail from '../src/IssueDetail.vue';
import IssueReadyList from '../src/IssueReadyList.vue';

type IssueDetailResponse = components['schemas']['IssueDetail'];
function success(data: unknown): Envelope<unknown> {
  return { version: '1', ok: true, data, error: null };
}
function failure(message: string): Envelope<unknown> {
  return {
    version: '1',
    ok: false,
    data: null,
    error: { kind: 'internal', code: 'TEST.FAILURE', message, details: null, suggested_action: null },
  };
}
function controlledClient(handler: (op: string, input: unknown) => Envelope<unknown>): AppClient {
  return fakeClient({
    'issue.ready': input => handler('issue.ready', input),
    'issue.get': input => handler('issue.get', input),
  });
}

const summary = (id: string) => ({
  id,
  title: `Issue ${id}`,
  priority: 2,
  status: 'open',
  assignee: null,
  labels: ['phase-j'],
});

describe('IssueReadyList', () => {
  it('passes the returned cursor when advancing and appends the next page', async () => {
    const calls: unknown[] = [];
    const client = controlledClient((op, input) => {
      calls.push([op, input]);
      if (calls.length === 1) return success({ items: [summary('J-1')], next_cursor: 'cursor-2' });
      return success({ items: [summary('J-2')], next_cursor: null });
    });
    const wrapper = mount(IssueReadyList, { props: { client } });
    await flushPromises();
    await wrapper.get('[data-testid="next-page"]').trigger('click');
    await flushPromises();

    expect(calls).toEqual([
      ['issue.ready', { limit: 50 }],
      ['issue.ready', { limit: 50, cursor: 'cursor-2' }],
    ]);
    expect(wrapper.text()).toContain('Issue J-1');
    expect(wrapper.text()).toContain('Issue J-2');
  });

  it('shows an operation error envelope', async () => {
    const wrapper = mount(IssueReadyList, {
      props: { client: controlledClient(() => failure('snapshot unavailable')) },
    });
    await flushPromises();
    expect(wrapper.get('[role="alert"]').text()).toBe('snapshot unavailable');
  });
  it('treats an omitted next cursor as the final page', async () => {
    const wrapper = mount(IssueReadyList, {
      props: { client: controlledClient(() => success({ items: [summary('J-1')] })) },
    });
    await flushPromises();
    expect(wrapper.text()).toContain('Issue J-1');
    expect(wrapper.find('[data-testid="next-page"]').exists()).toBe(false);
  });

  it('keeps the existing page and retries the same cursor after a paging error', async () => {
    const calls: unknown[] = [];
    const client = controlledClient((op, input) => {
      calls.push([op, input]);
      if (calls.length === 1) return success({ items: [summary('J-1')], next_cursor: 'cursor-2' });
      if (calls.length === 2) return failure('page unavailable');
      return success({ items: [summary('J-2')], next_cursor: null });
    });
    const wrapper = mount(IssueReadyList, { props: { client } });
    await flushPromises();
    await wrapper.get('[data-testid="next-page"]').trigger('click');
    await flushPromises();
    expect(wrapper.get('[role="alert"]').text()).toBe('page unavailable');
    expect(wrapper.text()).toContain('Issue J-1');
    await wrapper.get('[data-testid="next-page"]').trigger('click');
    await flushPromises();
    expect(calls.slice(1)).toEqual([
      ['issue.ready', { limit: 50, cursor: 'cursor-2' }],
      ['issue.ready', { limit: 50, cursor: 'cursor-2' }],
    ]);
    expect(wrapper.text()).toContain('Issue J-1');
    expect(wrapper.text()).toContain('Issue J-2');
    expect(wrapper.find('[role="alert"]').exists()).toBe(false);
  });

  it('shows a rejected client call without fabricating an empty result', async () => {
    const client = fakeClient({ 'issue.ready': () => Promise.reject(new Error('connection lost')) });
    const wrapper = mount(IssueReadyList, { props: { client } });
    await flushPromises();
    expect(wrapper.get('[role="alert"]').text()).toBe('connection lost');
    expect(wrapper.find('[data-testid="empty"]').exists()).toBe(false);
  });

});

describe('IssueDetail', () => {
  it('renders issue fields, outgoing and incoming dependencies, and comments', async () => {
    const detail: IssueDetailResponse = {
      issue: {
        ...summary('J-1'),
        created_at: '2026-12-19T00:00:00Z',
        updated_at: '2026-12-19T00:00:00Z',
        description: 'Review the generated UI.',
        dependencies: [{ issue_id: 'J-1', depends_on_id: 'J-2', type: 'blocks', created_at: '2026-12-19T00:00:00Z' }],
        comments: [{ id: 'c1', issue_id: 'J-1', author: 'user-1', text: 'Check desktop too.', created_at: '2026-12-19T00:00:00Z' }],
      },
      incoming_dependencies: [{ issue_id: 'J-3', depends_on_id: 'J-1', type: 'blocks', created_at: '2026-12-19T00:00:00Z' }],
    };
    const wrapper = mount(IssueDetail, {
      props: { client: controlledClient(() => success(detail)), id: 'J-1' },
    });
    await flushPromises();

    expect(wrapper.get('h2').text()).toBe('Issue J-1');
    expect(wrapper.text()).toContain('Review the generated UI.');
    expect(wrapper.get('[data-testid="dependencies"]').text()).toContain('blocks J-2');
    expect(wrapper.get('[data-testid="dependencies"]').text()).toContain('J-3 blocks this issue');
    expect(wrapper.get('[data-testid="comments"]').text()).toContain('Check desktop too.');
  });

  it('keeps the newest selected issue when replies arrive out of order', async () => {
    let resolveFirst!: (envelope: unknown) => void;
    let resolveSecond!: (envelope: unknown) => void;
    const client = fakeClient({
      'issue.get': input => new Promise<Envelope<unknown>>(resolve => {
        const finish = (envelope: unknown) => resolve(envelope as Envelope<unknown>);
        if ((input as { id: string }).id === 'J-1') resolveFirst = finish;
        else resolveSecond = finish;
      }),
    });
    const issueDetail = (id: string): IssueDetailResponse => ({
      issue: {
        ...summary(id),
        created_at: '2026-12-19T00:00:00Z',
        updated_at: '2026-12-19T00:00:00Z',
        dependencies: [],
        comments: [],
      },
      incoming_dependencies: [],
    });
    const wrapper = mount(IssueDetail, { props: { client, id: 'J-1' } });
    await wrapper.setProps({ id: 'J-2' });
    resolveSecond(success(issueDetail('J-2')));
    await flushPromises();
    resolveFirst(success(issueDetail('J-1')));
    await flushPromises();

    expect(wrapper.get('h2').text()).toBe('Issue J-2');
  });
  it('renders a detail error envelope', async () => {
    const wrapper = mount(IssueDetail, {
      props: { client: controlledClient(() => failure('issue not found')), id: 'missing' },
    });
    await flushPromises();
    expect(wrapper.get('[role="alert"]').text()).toBe('issue not found');
    expect(wrapper.find('h2').exists()).toBe(false);
  });

});
