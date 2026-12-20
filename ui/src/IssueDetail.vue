<script setup lang="ts">
import { ref, watch } from 'vue';
import type { AppClient } from 'sc-runtime-ui';

type Dependency = {
  issue_id: string;
  depends_on_id: string;
  type: string;
  created_at: string;
  created_by?: string | null;
  metadata?: string | null;
  thread_id?: string | null;
};
type Issue = {
  id: string;
  title: string;
  priority: number;
  created_at: string;
  updated_at: string;
  description?: string;
  status?: string;
  issue_type?: string;
  assignee?: string;
  owner?: string;
  created_by?: string;
  labels: string[];
  dependencies: Dependency[];
  comments: { id: string; author: string; text: string; created_at: string }[];
};
type IssueDetailResponse = { issue: Issue; incoming_dependencies: Dependency[] };

const props = defineProps<{ client: AppClient; id: string }>();
const detail = ref<IssueDetailResponse>();
const error = ref('');
const loading = ref(false);
let requestNumber = 0;

watch(
  () => props.id,
  async id => {
    const request = ++requestNumber;
    loading.value = true;
    error.value = '';
    detail.value = undefined;
    try {
      const result = await props.client.call<{ id: string }, IssueDetailResponse>('issue.get', { id });
      if (request !== requestNumber) return;
      if (result.ok) detail.value = result.data;
      else error.value = result.error.message;
    } catch (cause) {
      if (request === requestNumber) {
        error.value = cause instanceof Error ? cause.message : 'Could not load issue details.';
      }
    } finally {
      if (request === requestNumber) loading.value = false;
    }
  },
  { immediate: true },
);
</script>

<template>
  <section aria-labelledby="detail-heading" data-testid="issue-detail">
    <p v-if="loading" role="status">Loading issue…</p>
    <p v-if="error" role="alert">{{ error }}</p>
    <template v-if="detail">
      <h2 id="detail-heading">{{ detail.issue.title }}</h2>
      <dl>
        <dt>ID</dt><dd>{{ detail.issue.id }}</dd>
        <dt>Status</dt><dd>{{ detail.issue.status ?? 'Unknown' }}</dd>
        <dt>Priority</dt><dd>{{ detail.issue.priority }}</dd>
        <dt v-if="detail.issue.assignee">Assignee</dt>
        <dd v-if="detail.issue.assignee">{{ detail.issue.assignee }}</dd>
      </dl>
      <p v-if="detail.issue.description">{{ detail.issue.description }}</p>
      <ul aria-label="Labels"><li v-for="label in detail.issue.labels" :key="label">{{ label }}</li></ul>
      <h3>Dependencies</h3>
      <ul data-testid="dependencies">
        <li v-for="edge in detail.issue.dependencies" :key="`${edge.issue_id}:${edge.depends_on_id}:${edge.type}`">
          {{ edge.type }} {{ edge.depends_on_id }}
        </li>
        <li v-for="edge in detail.incoming_dependencies" :key="`incoming:${edge.issue_id}:${edge.depends_on_id}:${edge.type}`">
          {{ edge.issue_id }} {{ edge.type }} this issue
        </li>
      </ul>
      <h3>Comments</h3>
      <ul data-testid="comments">
        <li v-for="comment in detail.issue.comments" :key="comment.id">
          <strong>{{ comment.author }}</strong>: {{ comment.text }}
        </li>
      </ul>
    </template>
  </section>
</template>
