<script setup lang="ts">
import { computed } from 'vue'

/**
 * Text of the interface with elements inside it (a link, a word in bold): each `{name}` of `text` gives its place to the
 * slot `name`. The sentence stays whole in the dictionaries, where each language orders it as it needs.
 */
const props = defineProps<{ text: string }>()

/** texts at the even places, names of slots at the odd ones */
const parts = computed(() => props.text.split(/\{(\w+)\}/))
</script>

<template>
  <template v-for="(part, i) in parts" :key="i"
    ><slot v-if="i % 2" :name="part" /><template v-else>{{ part }}</template></template
  >
</template>
