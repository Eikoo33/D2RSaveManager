<script setup lang="ts">
import { computed } from 'vue'
import { skillIcon, skillPaths } from '../../../skillIcons'

/**
 * Picture of a skill, in a square whose size the parent gives: its image, otherwise its pictogram (Attack and the
 * throws, which have no image), otherwise its name. The parent writes the name beside it, so an image has no text.
 */
const props = defineProps<{ icon: string; name: string }>()
const image = computed(() => skillIcon(props.icon))
const paths = computed(() => skillPaths(props.icon))
</script>

<template>
  <span class="picture">
    <img v-if="image" :src="image" alt="" draggable="false" />
    <svg v-else-if="paths" viewBox="0 0 24 24" aria-hidden="true">
      <path v-for="d in paths" :key="d" :d="d" />
    </svg>
    <template v-else>{{ name }}</template>
  </span>
</template>

<style scoped>
.picture {
  display: grid;
  place-items: center;
  flex: none;
  width: 40px;
  height: 40px;
  overflow: hidden;
  border: 1px solid var(--border);
  background: var(--panel-2);
  color: var(--muted);
  font-size: 9px;
  line-height: 1.1;
  text-align: center;
}
img {
  display: block;
  width: 100%;
  height: 100%;
}
svg {
  width: 70%;
  height: 70%;
  fill: none;
  stroke: var(--gold);
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
