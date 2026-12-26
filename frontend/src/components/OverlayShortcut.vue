<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { t } from '../i18n'
import { sendToShell } from '../overlayShell'
import { DEFAULT_SHORTCUT, isModifier, shortcutOf, shortcutState } from '../overlayShortcut'

/**
 * Shortcut of the overlay, in its settings. A click on the field starts a capture: the field then takes every key,
 * until a combination that the overlay takes, Escape, or the loss of the keyboard. A line under it tells which shortcut
 * works, when it is not the saved one: only the overlay knows it.
 */
const props = defineProps<{
  /** shortcut to show, in the form of the setting */
  shortcut: string
  /** shortcut of the settings, which the overlay reads */
  saved: string
  /** message of the backend that refused the last one, null when it did not */
  refusal: string | null
}>()
const emit = defineEmits<{ capture: []; choose: [shortcut: string] }>()

const id = useId()
const capturing = ref(false)
/** the last keys pressed make no shortcut */
const refused = ref(false)

/** the text of a shortcut, with the names that the user reads on the keys; no-break spaces keep it on one line */
const readable = (shortcut: string) =>
  shortcut
    .replace('Shift', t('overlay.key.shift'))
    .replace('Space', t('overlay.key.space'))
    .replaceAll('+', '\u00a0+\u00a0')

const error = computed(() => (refused.value ? t('overlay.shortcutExpected') : props.refusal))

// asked again at each change: an order sent before the page was there is lost
watch(
  () => props.saved,
  () => sendToShell({ type: 'askShortcut' }),
  { immediate: true },
)
/** the shortcut that works, when it is not the saved one; null when it is, or as long as the overlay tells none */
const works = computed(() => {
  const { listened, refused } = shortcutState.value ?? { listened: null, refused: null }
  if (listened === props.saved || (!listened && !refused)) return null
  const names = { shortcut: readable(props.saved), listened: readable(listened ?? '') }
  if (refused === props.saved) {
    return { refused: true, text: t(listened ? 'overlay.shortcutRefused' : 'overlay.shortcutRefusedNone', names) }
  }
  // saved a moment ago: the overlay has not read it yet
  return { refused: false, text: t(listened ? 'overlay.shortcutWaiting' : 'overlay.shortcutWaitingNone', names) }
})

function start() {
  capturing.value = true
  refused.value = false
  emit('capture')
}
function stop() {
  capturing.value = false
  refused.value = false
}

function onKeydown(e: KeyboardEvent) {
  if (!capturing.value) return
  // neither the page nor its window acts on these keys: Escape, for example, folds the overlay (OverlayApp)
  e.preventDefault()
  e.stopPropagation()
  // a key held: the Enter that opened the capture
  if (e.repeat || isModifier(e)) return
  const alone = !(e.ctrlKey || e.altKey || e.shiftKey || e.metaKey)
  if (e.key === 'Escape' && alone) return stop()
  const shortcut = shortcutOf(e)
  if (shortcut) {
    stop()
    emit('choose', shortcut)
  } else refused.value = true
}
/** a modifier released during the capture: no key came with it */
function onKeyup(e: KeyboardEvent) {
  if (capturing.value && isModifier(e)) refused.value = true
}
</script>

<template>
  <div class="shortcut">
    <span :id="`${id}-name`">{{ t('overlay.shortcut') }}</span>
    <div>
      <div class="keys">
        <button
          :id="`${id}-keys`"
          type="button"
          :aria-labelledby="`${id}-name ${id}-keys`"
          :aria-describedby="`${id}-under`"
          @click="start"
          @keydown="onKeydown"
          @keyup="onKeyup"
          @blur="stop"
        >
          {{ capturing ? t('overlay.shortcutCapture') : readable(shortcut) }}
        </button>
        <button v-if="saved !== DEFAULT_SHORTCUT" type="button" class="small" @click="emit('choose', DEFAULT_SHORTCUT)">
          {{ t('overlay.shortcutDefault', { shortcut: readable(DEFAULT_SHORTCUT) }) }}
        </button>
      </div>
      <p :id="`${id}-under`" class="under" :class="{ 'error-text': error }" :role="error ? 'alert' : undefined">
        {{ error ?? t('overlay.shortcutHint') }}
      </p>
      <p
        v-if="works"
        class="under works"
        :class="{ 'error-text': works.refused }"
        :role="works.refused ? 'alert' : 'status'"
      >
        {{ works.text }}
      </p>
    </div>
  </div>
</template>

<style scoped>
.keys {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.under {
  margin: 6px 0 0;
  font-size: 12.5px;
  line-height: 1.4;
}
.under:not(.error-text) {
  color: var(--muted);
}
</style>
