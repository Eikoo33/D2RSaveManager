<script setup lang="ts">
import { nextTick, useTemplateRef } from 'vue'
import { type Key, t } from '../../i18n'
import type { OverlayTab } from '../../overlayPanelView'

/**
 * Tab bar of the panel of the overlay. The Tab key reaches the open tab only. ← and →, Home and End then open another
 * one, which gets the keyboard. ↑ and ↓ do nothing here: they are for the results, in the field.
 */
const props = defineProps<{ tabs: { id: OverlayTab; label: Key }[] }>()
const open = defineModel<OverlayTab>({ required: true })

const bar = useTemplateRef('bar')

/** place of the tab that each key opens, from the open one; it goes round at both ends */
const MOVES: Partial<Record<string, (place: number) => number>> = {
  ArrowLeft: (place) => place - 1,
  ArrowRight: (place) => place + 1,
  Home: () => 0,
  End: () => -1,
}
async function onKey(e: KeyboardEvent) {
  const move = MOVES[e.key]
  if (!move) return
  e.preventDefault()
  const count = props.tabs.length
  const place = move(props.tabs.findIndex(({ id }) => id === open.value))
  open.value = props.tabs[(place + count) % count].id
  await nextTick()
  bar.value!.querySelector<HTMLElement>('[aria-selected="true"]')!.focus()
}
</script>

<template>
  <div ref="bar" class="subtabs" role="tablist" :aria-label="t('overlay.tabs')" @keydown="onKey">
    <button
      v-for="{ id, label } in tabs"
      :key="id"
      type="button"
      role="tab"
      :aria-selected="id === open"
      :tabindex="id === open ? 0 : -1"
      @click="open = id"
    >
      {{ t(label) }}
    </button>
  </div>
</template>

<style scoped>
/* right under the head: the tabs share its width */
.subtabs {
  --tab-spacing: 0.03em;
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: 1fr;
  margin: -10px 0 10px;
}
</style>
