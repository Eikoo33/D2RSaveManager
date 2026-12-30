<script lang="ts">
import { BUFFER_ICON, BUFFER_TRAY } from '../../moveBuffer'
import { ACTIVE_CHARACTERS_ICON, BIN_ICON } from '../../sharedIcons'

/** thin lines with right angles */
const thin = (width: number, ...paths: string[]) =>
  ({ large: false, size: 16, width, cap: 'square', join: 'miter', paths }) as const
/** rounded lines, like the button of the buffer on the rows of the items */
const tray = (paths: string[]) => ({ large: true, size: 24, width: 1.9, cap: 'round', join: 'round', paths }) as const

const ICONS = {
  back: thin(1.6, 'M6 2.8L2.8 6L6 9.2M3.2 6H13V13H6.5'),
  move: thin(1.5, 'M0.9 5H6.2V11H0.9Z', 'M9 8H14.6M12 5.1L14.9 8L12 10.9'),
  addToList: thin(1.35, 'M8 2.8L9.6 6.3L13.4 6.7L10.5 9.4L11.4 13.1L8 11.1L4.6 13.1L5.5 9.4L2.6 6.7L6.4 6.3Z'),
  unfold: thin(1.5, 'M2 2.8H14M2 13.2H14', 'M8 5.8V10.2', 'M5.9 8.4L8 10.5L10.1 8.4'),
  fold: thin(1.5, 'M2 2.8H14M2 13.2H14', 'M8 10.2V5.8', 'M5.9 7.6L8 5.5L10.1 7.6'),
  backUp: thin(1.4, 'M2.2 2.2H11L13.8 5V13.8H2.2Z', 'M5 2.4V6H10V2.4M4.8 13.6V9.4H11.2V13.6'),
  openFolder: thin(1.4, 'M1.8 13V3H6L7.6 4.8H12.6V7', 'M1.8 13L4.2 7H15L12.6 13Z'),
  restore: thin(1.4, 'M3 5.4A5.7 5.7 0 1 1 2.3 8.6', 'M2.6 2V5.6H6.2', 'M8 5.2V8.4L10.2 9.7'),
  newDated: thin(1.3, 'M2 3.2H14V13.8H2Z', 'M2 6.2H14M5 1.6V3.6M11 1.6V3.6', 'M8 8V12M6 10H10'),
  newFolder: thin(1.4, 'M1.8 13V3H6L7.6 4.8H14.2V13Z', 'M8 6.8V11.2M5.8 9H10.2'),
  exportFile: thin(1.4, 'M3 1.8H9.4L13 5.4V14.2H3Z', 'M8 6V11.2M5.8 9.2L8 11.4L10.2 9.2'),
  importFile: thin(1.4, 'M3 1.8H9.4L13 5.4V14.2H3Z', 'M8 11.4V6.2M5.8 8.2L8 6L10.2 8.2'),
  resetFilters: thin(1.35, 'M1.8 2.6H11.8L8.2 7.2V12.6L5.6 11V7.2Z', 'M10.6 9.6L14.2 13.2M14.2 9.6L10.6 13.2'),
  openScreen: thin(1.4, 'M2.2 2.6H13.8V13.4H2.2Z', 'M5.4 8H10.2M8.2 5.8L10.4 8L8.2 10.2'),
  remove: thin(1.6, 'M3.6 3.6L12.4 12.4M12.4 3.6L3.6 12.4'),
  add: thin(1.7, 'M8 2.6V13.4M2.6 8H13.4'),
  defaultText: thin(1.5, 'M3.1 5.2A5.6 5.6 0 1 1 2.4 8.6', 'M2.6 1.9V5.4H6.1'),
  refresh: thin(1.5, 'M12.9 5.2A5.6 5.6 0 1 0 13.6 8.6', 'M13.4 1.9V5.4H9.9'),
  // the bin of BinIcon, and the crossed arrows of the active characters in the column of the folders
  delete: { ...thin(1.5, BIN_ICON), cap: 'round', join: 'round' },
  toActive: { large: true, size: 20, width: 1.7, cap: 'butt', join: 'miter', paths: [ACTIVE_CHARACTERS_ICON] },
  buffer: tray(BUFFER_ICON),
  emptyBuffer: tray([...BUFFER_TRAY, 'M8.8 3.6 15.2 10', 'M15.2 3.6 8.8 10']),
} as const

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
    :class="{ large: icon.large }"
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
.large {
  width: 17px;
  height: 17px;
}
</style>
