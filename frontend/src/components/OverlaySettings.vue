<script setup lang="ts">
import { computed, onUnmounted, ref, useId, useTemplateRef, watch } from 'vue'
import type { Settings } from '../api'
import { config, saveSettings } from '../config'
import { t } from '../i18n'
import { usePostedHeight } from '../overlayHeight'
import { applyOverlayOpacity } from '../overlayOpacity'
import { sendToShell } from '../overlayShell'
import { keepRefusal } from '../refusal'
import { store } from '../store'
import OverlayButton from './OverlayButton.vue'
import OverlaySurface from './OverlaySurface.vue'

/** Settings of the overlay, in the place of the search. Each one is saved as soon as it is chosen, without a button. */

type Choice = Partial<Pick<Settings, 'overlayOpacity' | 'overlayStartWithGame'>>

const id = useId()
/** values chosen and not saved yet: shown in place of the saved ones */
const chosen = ref<Choice>({})
/** values to show, null as long as the settings are not read */
const shown = computed(() => config.settings && { ...config.settings, ...chosen.value })
const refusal = ref<string | null>(null)

// the page is drawn at the opacity shown, saved or not; the view gone, at the saved one
watch(
  () => shown.value?.overlayOpacity,
  (percent) => applyOverlayOpacity(percent),
)
onUnmounted(() => applyOverlayOpacity(config.settings?.overlayOpacity))

const choose = (choice: Choice) => (chosen.value = { ...chosen.value, ...choice })

/** values to send, null when there is none */
let waiting: Choice | null = null
let saving = false

/** sends the values that wait, one save at a time: each one carries the version that the previous one answered */
async function sendWaiting() {
  while (waiting) {
    const sent: Choice = waiting
    waiting = null
    const saved = await saveSettings(sent)
    // a value changed again during the save stays shown
    const isSaved = ([name, value]: [string, unknown]) => saved[name as keyof Choice] === value
    chosen.value = Object.fromEntries(Object.entries(chosen.value).filter((entry) => !isSaved(entry)))
  }
}

/** saves a choice; refused, the saved values show again */
async function save(choice: Choice) {
  choose(choice)
  waiting = { ...waiting, ...choice }
  if (saving) return
  saving = true
  if (!(await keepRefusal(refusal, sendWaiting))) {
    waiting = null
    chosen.value = {}
  }
  saving = false
}

const percentOf = (e: Event) => ({ overlayOpacity: (e.target as HTMLInputElement).valueAsNumber })
const startOf = (e: Event) => ({ overlayStartWithGame: (e.target as HTMLInputElement).checked })

const surface = useTemplateRef('surface')
usePostedHeight(computed(() => surface.value!.$el as HTMLElement))
</script>

<template>
  <OverlaySurface ref="surface" kind="panel" :title="t('settings')">
    <template #tools>
      <OverlayButton icon="search" :label="t('items.searchLabel')" @click="sendToShell({ type: 'openSearch' })" />
      <OverlayButton icon="fold" :label="t('overlay.fold')" @click="sendToShell({ type: 'fold' })" />
    </template>
    <template v-if="shown">
      <div class="setting opacity">
        <label :for="`${id}-opacity`">{{ t('overlay.opacity') }}</label>
        <!-- `input`: at each step of the slider; `change`: once it is released -->
        <input
          :id="`${id}-opacity`"
          type="range"
          min="10"
          max="100"
          step="5"
          :value="shown.overlayOpacity"
          :aria-valuetext="t('stats.percent', { n: shown.overlayOpacity })"
          @input="choose(percentOf($event))"
          @change="save(percentOf($event))"
        />
        <span class="percent">{{ t('stats.percent', { n: shown.overlayOpacity }) }}</span>
      </div>
      <div class="setting">
        <label class="check">
          <input
            type="checkbox"
            :checked="shown.overlayStartWithGame"
            :aria-describedby="`${id}-stop`"
            @change="save(startOf($event))"
          />
          <span>{{ t('overlay.startWithGame') }}</span>
        </label>
        <p :id="`${id}-stop`" class="field-hint">{{ t('overlay.stopsWithGame') }}</p>
      </div>
    </template>
    <p v-else-if="store.offline" class="error-text">{{ t('offline') }}</p>
    <p v-if="refusal" class="error-text">{{ refusal }}</p>
  </OverlaySurface>
</template>

<style scoped>
.setting {
  padding: 12px 8px;
}
.setting + .setting {
  border-top: 1px solid var(--border);
}
.opacity {
  display: grid;
  grid-template-columns: 200px minmax(0, 1fr) 48px;
  align-items: center;
  gap: 14px;
}
input {
  accent-color: var(--gold);
}
.percent {
  text-align: right;
}
.check {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  cursor: pointer;
}
.check input {
  width: 17px;
  height: 17px;
  margin: 0;
}
/* under the text of its checkbox */
.field-hint {
  margin: 4px 0 0 27px;
}
.error-text {
  margin: 8px;
}
</style>
