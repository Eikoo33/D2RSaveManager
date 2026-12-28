<script setup lang="ts">
import { onMounted, onUnmounted, shallowRef, watch } from 'vue'
import { config } from '../../config'
import { lang } from '../../i18n'
import { applyOverlayOpacity } from '../../overlayOpacity'
import { followShell, hasNativeShell, sendToShell } from '../../overlayShell'
import { isReference, viewOf } from '../../overlayViews'
import { useStatusPolling } from '../../statusPolling'
import OverlayBand from './OverlayBand.vue'
import OverlayCard from './OverlayCard.vue'
import OverlayCopiesList from './OverlayCopiesList.vue'
import OverlayPanel from './OverlayPanel.vue'
import OverlayReferenceCard from './OverlayReferenceCard.vue'
import OverlaySettings from './OverlaySettings.vue'
import OverlayStage from './OverlayStage.vue'

/**
 * Root of the page of the overlay (overlay.html). A window of the overlay shows one view: the one of its address. An
 * ordinary browser shows them all (OverlayStage).
 */
const native = hasNativeShell()
const view = shallowRef(viewOf(location.hash))

const readAddress = () => (view.value = viewOf(location.hash))
/** the shell chooses what Escape closes: this page does not know which other windows are open */
function onEscape(e: KeyboardEvent) {
  // held down, the key that closed the list of the copies would then fold the overlay
  if (e.key === 'Escape' && !e.repeat) sendToShell({ type: 'escape' })
}

// the status carries the language of the user, and the version of the settings: each window is a page of its own, which
// learns there that another one saved the opacity. While the slider moves, an order gives it sooner (overlayOrders.ts)
useStatusPolling()
watch(() => config.settings?.overlayOpacity, (percent) => applyOverlayOpacity(percent), { immediate: true })
watch(lang, (l) => (document.documentElement.lang = l), { immediate: true })

let stopFollowing: () => void
onMounted(() => {
  stopFollowing = followShell()
  // the answer is an order, which only arrives from now on. The window of the panel would refuse the question
  if (['band', 'card'].includes(view.value.name)) sendToShell({ type: 'askPanel' })
  window.addEventListener('hashchange', readAddress)
  window.addEventListener('keydown', onEscape)
})
onUnmounted(() => {
  stopFollowing()
  window.removeEventListener('hashchange', readAddress)
  window.removeEventListener('keydown', onEscape)
})
</script>

<template>
  <OverlayStage v-if="!native" :view="view" />
  <OverlayPanel v-else-if="view.name === 'panel'" />
  <OverlaySettings v-else-if="view.name === 'settings'" />
  <OverlayReferenceCard
    v-else-if="view.name === 'card' && isReference(view.itemId)"
    :item-id="view.itemId"
    :pinned="view.pinned"
  />
  <OverlayCard
    v-else-if="view.name === 'card'"
    :item-id="view.itemId"
    :copy-id="view.copy!"
    :compared-with="view.with"
    :pinned="view.pinned"
  />
  <OverlayCopiesList v-else-if="view.name === 'copies'" :item-id="view.itemId" />
  <OverlayBand v-else />
</template>
