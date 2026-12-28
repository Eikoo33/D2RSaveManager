<script setup lang="ts">
import { t } from '../../../i18n'
import { outcomeLines, spareSending } from '../../../spareCopies'

/** Result of "Put all in the buffer" on the spare copies, one line per outcome, until its ✕ or the next sending. */
</script>

<template>
  <div v-if="spareSending.outcome" class="spare-outcome" role="status">
    <div class="lines">
      <p v-for="{ kind, text } in outcomeLines(spareSending.outcome)" :key="text" :class="kind">{{ text }}</p>
    </div>
    <button
      type="button"
      class="ghost small"
      :title="t('toast.close')"
      :aria-label="t('toast.close')"
      @click="spareSending.outcome = null"
    >
      ✕
    </button>
  </div>
</template>

<style scoped>
/* a long result scrolls: the items keep their room */
.spare-outcome {
  flex: none;
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 5px 6px 5px 10px;
  border: 1px solid var(--ok-border);
  font-size: 13.5px;
}
.lines {
  flex: 1;
  min-width: 0;
  max-height: 80px;
  overflow-y: auto;
  overflow-wrap: anywhere;
}
p {
  margin: 0;
}
.added {
  color: var(--ok);
}
.gone,
.refused {
  color: var(--warn);
}
</style>
