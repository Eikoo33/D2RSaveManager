<script setup lang="ts">
/**
 * Count on the right of the header of a block of the item card (`.card-band`): the number alone, after a discreet
 * `note` when there is one. A screen reader reads the whole text `label` instead.
 */
defineProps<{ n: number; label: string; note?: string }>()
</script>

<template>
  <span class="faint">
    <span aria-hidden="true"><span v-if="note" class="note">{{ note }} · </span>{{ n }}</span>
    <span class="sr-only">{{ label }}</span>
  </span>
</template>

<style scoped>
.note {
  font-weight: normal;
}
</style>
