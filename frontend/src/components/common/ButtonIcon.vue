<script lang="ts">
import { BUFFER_ICON, BUFFER_TRAY } from '../../moveBuffer'

/** thin lines with right angles */
const thin = (width: number, ...paths: string[]) =>
  ({ tray: false, size: 16, width, cap: 'square', join: 'miter', paths }) as const
/** rounded lines, like the button of the buffer on the rows of the items */
const tray = (paths: string[]) => ({ tray: true, size: 24, width: 1.9, cap: 'round', join: 'round', paths }) as const

const ICONS = {
  back: thin(1.6, 'M6 2.8L2.8 6L6 9.2M3.2 6H13V13H6.5'),
  move: thin(1.5, 'M1.8 5.5H6.2V10.5H1.8Z', 'M8.6 8H13.6M11.4 5.6L13.8 8L11.4 10.4'),
  addToList: thin(1.35, 'M8 2.8L9.6 6.3L13.4 6.7L10.5 9.4L11.4 13.1L8 11.1L4.6 13.1L5.5 9.4L2.6 6.7L6.4 6.3Z'),
  unfold: thin(1.5, 'M2 2.8H14M2 13.2H14', 'M8 5.8V10.2', 'M5.9 8.4L8 10.5L10.1 8.4'),
  fold: thin(1.5, 'M2 2.8H14M2 13.2H14', 'M8 10.2V5.8', 'M5.9 7.6L8 5.5L10.1 7.6'),
  backUp: thin(1.4, 'M2.2 2.2H11L13.8 5V13.8H2.2Z', 'M5 2.4V6H10V2.4M4.8 13.6V9.4H11.2V13.6'),
  openFolder: thin(1.4, 'M1.8 13V3H6L7.6 4.8H12.6V7', 'M1.8 13L4.2 7H15L12.6 13Z'),
  buffer: tray(BUFFER_ICON),
  emptyBuffer: tray([...BUFFER_TRAY, 'M8.8 3.6 15.2 10', 'M15.2 3.6 8.8 10']),
}

export type ButtonIconName = keyof typeof ICONS
</script>

<script setup lang="ts">
import { computed } from 'vue'

/**
 * Icon before the text of a button: one name per action, so that the same action has the same drawing everywhere. It is
 * decorative and takes the colour of its button. It is a direct child of the button: a rule of style.css then sets the
 * icon and the text on one line.
 */
const props = defineProps<{ name: ButtonIconName }>()

const icon = computed(() => ICONS[props.name])
</script>

<template>
  <svg
    class="button-icon"
    :class="{ tray: icon.tray }"
    :viewBox="`0 0 ${icon.size} ${icon.size}`"
    fill="none"
    stroke="currentColor"
    :stroke-width="icon.width"
    :stroke-linecap="icon.cap"
    :stroke-linejoin="icon.join"
    aria-hidden="true"
  >
    <path v-for="d in icon.paths" :key="d" :d="d" />
  </svg>
</template>

<style scoped>
.button-icon {
  flex: none;
  width: 16px;
  height: 16px;
}
.tray {
  width: 17px;
  height: 17px;
}
</style>
