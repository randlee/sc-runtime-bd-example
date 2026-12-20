<script setup lang="ts">
import { ref } from 'vue';
import type { AppClient } from 'sc-runtime-ui';
import IssueDetail from './IssueDetail.vue';
import IssueReadyList from './IssueReadyList.vue';

defineProps<{ client: AppClient }>();
const selectedId = ref<string>();
</script>

<template>
  <main data-ready="true">
    <h1>Ready issues</h1>
    <div class="browser">
      <IssueReadyList :client="client" @select="selectedId = $event" />
      <IssueDetail v-if="selectedId" :client="client" :id="selectedId" />
      <p v-else data-testid="detail-placeholder">Select an issue to see its details.</p>
    </div>
  </main>
</template>

<style scoped>
.browser { display: grid; grid-template-columns: minmax(16rem, 1fr) minmax(20rem, 2fr); gap: 1.5rem; }
</style>
