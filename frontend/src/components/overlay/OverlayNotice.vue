<script setup lang="ts">
/** Message on an item of the buffer, in the overlay, with a ✕ whose `label` says what it does. */
defineProps<{ text: string; label: string }>()
const emit = defineEmits<{ close: [] }>()
</script>

<template>
  <p class="notice">
    <span>{{ text }}</span>
    <button type="button" class="ghost" :title="label" :aria-label="label" @click="emit('close')">✕</button>
  </p>
</template>

<style scoped>
.notice {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin: 0;
  padding: 4px 4px 4px 8px;
  border-bottom: 1px solid var(--border);
  color: var(--warn);
}
.notice span {
  min-width: 0;
  overflow-wrap: anywhere;
}
.notice button {
  flex: none;
  width: 32px;
  height: 32px;
  padding: 0;
}
</style>
