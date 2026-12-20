<script setup lang="ts">
import { onMounted, ref } from 'vue';
import type { AppClient } from 'sc-runtime-ui';

type IssueSummary = {
  id: string;
  title: string;
  priority: number;
  status: string | null;
  assignee: string | null;
  labels: string[];
};
type ReadyPage = { items: IssueSummary[]; next_cursor: string | null };

const props = defineProps<{ client: AppClient }>();
const emit = defineEmits<{ select: [id: string] }>();
const items = ref<IssueSummary[]>([]);
const nextCursor = ref<string | null>(null);
const error = ref('');
const loading = ref(false);

async function load(cursor?: string) {
  if (loading.value) return;
  loading.value = true;
  error.value = '';
  try {
    const result = await props.client.call<{ limit?: number; cursor?: string }, ReadyPage>(
      'issue.ready',
      cursor ? { limit: 50, cursor } : { limit: 50 },
    );
    if (!result.ok) {
      error.value = result.error.message;
      return;
    }
    items.value = cursor ? [...items.value, ...result.data.items] : result.data.items;
    nextCursor.value = result.data.next_cursor;
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Could not load ready issues.';
  } finally {
    loading.value = false;
  }
}

onMounted(() => load());
</script>

<template>
  <section aria-labelledby="ready-heading">
    <h2 id="ready-heading">Ready to work</h2>
    <p v-if="loading && items.length === 0" role="status">Loading issues…</p>
    <p v-if="error" role="alert" data-testid="error">{{ error }}</p>
    <p v-if="!loading && !error && items.length === 0" data-testid="empty">No ready issues.</p>
    <ul data-testid="issue-list">
      <li v-for="issue in items" :key="issue.id">
        <button type="button" @click="emit('select', issue.id)">
          <span>{{ issue.id }}</span> — {{ issue.title }}
        </button>
        <span>Priority {{ issue.priority }}</span>
        <span v-if="issue.assignee">Assigned to {{ issue.assignee }}</span>
        <span v-for="label in issue.labels" :key="label">{{ label }}</span>
      </li>
    </ul>
    <button
      v-if="nextCursor"
      type="button"
      data-testid="next-page"
      :disabled="loading"
      @click="load(nextCursor ?? undefined)"
    >
      {{ loading ? 'Loading…' : 'Load more' }}
    </button>
  </section>
</template>
