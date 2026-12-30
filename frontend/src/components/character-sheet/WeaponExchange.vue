<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../../i18n'

/**
 * Button of the Character tab that simulates the exchange of the two weapons in hand. It stands in the doll
 * (`EquipmentDoll`, slot `hands`), in the free cells between the right hand and the torso, whose size it never changes.
 */
const props = defineProps<{
  /** the simulation is on: the next click puts the weapons back */
  exchanged: boolean
}>()
const emit = defineEmits<{ toggle: [] }>()

const hint = computed(() => t(props.exchanged ? 'exchange.stop' : 'exchange.start'))
</script>

<template>
  <button
    type="button"
    class="exchange"
    :title="hint"
    :aria-label="hint"
    :aria-pressed="exchanged"
    @click="emit('toggle')"
  >
    <svg
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      stroke-width="1.8"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path d="M2 5h12M11 2l3 3-3 3M14 11H2M5 8l-3 3 3 3" />
    </svg>
  </button>
</template>

<style scoped>
/* column 3 of the doll, beside the four rows of the right hand, in their middle */
.exchange {
  grid-area: 2 / 3 / span 4 / span 1;
  align-self: center;
  display: grid;
  place-items: center;
  width: 100%;
  min-width: 0;
  aspect-ratio: 7 / 5;
  padding: 0;
}
.exchange svg {
  width: 50%;
}
/* the simulation is on: the sign alone changes */
.exchange[aria-pressed='true'] svg {
  color: var(--gold-bright);
}
</style>
