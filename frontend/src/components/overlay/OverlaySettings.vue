<script setup lang="ts">
import { computed, onUnmounted, ref, useId, useTemplateRef, watch } from 'vue'
import { OVERLAY_PLACES, type Settings } from '../../api'
import { config, saveSettings } from '../../config'
import { t } from '../../i18n'
import { usePostedHeight } from '../../overlayHeight'
import { applyOverlayOpacity } from '../../overlayOpacity'
import { overlayPanelView } from '../../overlayPanelView'
import { sendToShell } from '../../overlayShell'
import { keepRefusal } from '../../refusal'
import { store } from '../../store'
import OverlayButton from './OverlayButton.vue'
import OverlayShortcut from './OverlayShortcut.vue'
import OverlaySurface from './OverlaySurface.vue'

/** Settings of the overlay, in the place of the search. Each one is saved as soon as it is chosen, without a button. */

type Choice = Partial<
  Pick<Settings, 'overlayOpacity' | 'overlayPlace' | 'overlayShortcut' | 'overlayStartWithGame'>
>

const id = useId()
/** values chosen and not saved yet: shown in place of the saved ones */
const chosen = ref<Choice>({})
/** values to show, null as long as the settings are not read */
const shown = computed(() => config.settings && { ...config.settings, ...chosen.value })
const refusal = ref<string | null>(null)
/** the last save carried the shortcut: its refusal shows under the field of the shortcut */
const shortcutSent = ref(false)

/** opacity that the other windows have: the one read, then the last one told */
let told = config.settings?.overlayOpacity
/** draws the page at this opacity, and tells it to the other windows. Reading the settings changes nothing for them */
function applyOpacity(percent: number | undefined) {
  applyOverlayOpacity(percent)
  // settings read once are never lost
  if (told !== undefined && percent !== told) sendToShell({ type: 'opacity', percent: percent! })
  told = percent
}
// the opacity shown, saved or not; the view gone, the saved one
watch(() => shown.value?.overlayOpacity, applyOpacity)
onUnmounted(() => applyOpacity(config.settings?.overlayOpacity))

const choose = (choice: Choice) => (chosen.value = { ...chosen.value, ...choice })

/** values to send, null when there is none */
let waiting: Choice | null = null
let saving = false

/** sends the values that wait, one save at a time: each one carries the version that the previous one answered */
async function sendWaiting() {
  while (waiting) {
    const sent: Choice = waiting
    waiting = null
    shortcutSent.value = 'overlayShortcut' in sent
    const saved = await saveSettings(sent)
    // the overlay reads its settings again at once
    sendToShell({ type: 'settingsSaved' })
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

/** the button names the search: the panel shows it, not the tab left */
function openSearch() {
  overlayPanelView.tab = 'search'
  sendToShell({ type: 'openSearch' })
}

const surface = useTemplateRef('surface')
usePostedHeight(computed(() => surface.value!.$el as HTMLElement))
</script>

<template>
  <OverlaySurface ref="surface" kind="panel" :title="t('settings')">
    <template #tools>
      <OverlayButton icon="search" :label="t('items.searchLabel')" @click="openSearch" />
    </template>
    <template v-if="shown">
      <div class="setting field opacity">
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
      <div class="setting field">
        <span :id="`${id}-place`">{{ t('overlay.place') }}</span>
        <div class="places" role="radiogroup" :aria-labelledby="`${id}-place`">
          <template v-for="place in OVERLAY_PLACES" :key="place">
            <input
              :id="`${id}-${place}`"
              type="radio"
              :name="`${id}-place`"
              :checked="shown.overlayPlace === place"
              @change="save({ overlayPlace: place })"
            />
            <label :for="`${id}-${place}`">{{ t(`overlay.place.${place}`) }}</label>
          </template>
        </div>
      </div>
      <OverlayShortcut
        class="setting field"
        :shortcut="shown.overlayShortcut"
        :saved="config.settings!.overlayShortcut"
        :refusal="shortcutSent ? refusal : null"
        @capture="refusal = null"
        @choose="save({ overlayShortcut: $event })"
      />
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
    <p v-if="refusal && !shortcutSent" class="error-text">{{ refusal }}</p>
  </OverlaySurface>
</template>

<style scoped>
.setting {
  padding: 12px 8px;
}
.setting + .setting {
  border-top: 1px solid var(--border);
}
/* its name on the left, what the user changes on the right */
.field {
  display: grid;
  grid-template-columns: 200px minmax(0, 1fr);
  align-items: center;
  gap: 14px;
}
.opacity {
  grid-template-columns: 200px minmax(0, 1fr) 48px;
}
input {
  accent-color: var(--gold);
}
.percent {
  text-align: right;
}
/* side by side, without a gap: one choice among three. The look of a quick filter of the search */
.places {
  display: flex;
}
/* not drawn, but still reached by the keyboard: the label shows its state */
.places input {
  position: absolute;
  opacity: 0;
  pointer-events: none;
}
.places label {
  position: relative;
  padding: 5px 16px;
  border: 1px solid var(--gold-deep);
  background: var(--overlay-veil);
  cursor: pointer;
}
.places label + input + label {
  margin-left: -1px;
}
/* its whole outline shows, over the neighbours */
.places label:hover,
.places input:checked + label,
.places input:focus-visible + label {
  z-index: 1;
  border-color: var(--gold);
}
.places input:checked + label {
  background: color-mix(in srgb, var(--gold) 28%, transparent);
  color: var(--gold-pale);
}
.places input:focus-visible + label {
  outline: 2px solid var(--gold);
  outline-offset: 1px;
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
