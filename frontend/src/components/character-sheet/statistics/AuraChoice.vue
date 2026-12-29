<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { AuraOption, AuraSource, GameMode } from '../../../api'
import { auraChoice, chosenAuras, countedAuras, switchAura } from '../../../auraChoice'
import { SLOTS } from '../../../dollSlots'
import { inLine, levelText, t } from '../../../i18n'
import { levelInSet } from '../../../weaponSets'
import ChoiceList from './ChoiceList.vue'

/**
 * Choice of the auras that count in the values with the skills of a character: a box per aura of its items, of its
 * mercenary and of the items of its mercenary. The aura of the character itself is not there: it is the one of its
 * right button. The browser remembers the choice (`auraChoice.ts`). A line tells the level with the weapon set shown,
 * where the aura comes from, then in parentheses who carries it and, for an item, its place. Each tab only draws the
 * auras that have an effect on its wearer with this set; the others keep their state and stay in the choice, which is
 * the same for both tabs and both sets. Nothing drawn without an aura to show.
 */
const props = defineProps<{
  options: AuraOption[]
  mode: GameMode
  characterId: string
  /** weapon set shown by the sheet (0 = I, 1 = II) */
  weaponSet: number
  characterName: string
  /** undefined without a known mercenary, which then has no aura */
  mercenaryName: string | undefined
  /** block of the tab of the mercenary */
  mercenary?: boolean
}>()
/** the auras that count, as the backend reads them (`aurasParameter`): once at first, then each time they change */
const emit = defineEmits<{ change: [auras: string] }>()

/** one more after each choice made here */
const writes = ref(0)
/** choice remembered, read again after each choice and when the character, the mode or the options change */
const choice = computed(() => {
  void [writes.value, props.options]
  return auraChoice(props.mode, props.characterId)
})
/** keys of the auras that count */
const counted = computed(() =>
  countedAuras(
    props.options.map((o) => o.key),
    choice.value,
  ),
)

watch(
  () => chosenAuras(props.options, choice.value),
  (auras) => emit('change', auras),
  { immediate: true },
)

function switchTo(key: string, on: boolean) {
  switchAura(props.mode, props.characterId, key, on)
  writes.value++
}

/** level of an aura with the weapon set shown, which is named when the other one gives another level or none */
const level = ({ levels }: AuraOption): string => {
  const shown = levels[props.weaponSet]!
  return levels[0] === levels[1] ? levelText(shown) : levelInSet(shown, props.weaponSet)
}

/** slots of the hands of a character with the weapon set I, then II */
const HANDS: AuraSource['slot'][][] = [
  [4, 5],
  [11, 12],
]
/** place of a worn item, in the words of the equipment doll */
const place = (slot: number) => {
  const { key } = SLOTS.find((s) => s.locations.includes(slot))!
  return inLine(t(`layout.slot.${key}` as Parameters<typeof t>[0]))
}
/** item that gives an aura: its name, then who wears it and where */
const item = ({ name, slot }: AuraSource, carrier: string | undefined) =>
  `${name} (${[carrier, ...(slot === null ? [] : [place(slot)])].join(', ')})`
/** where an aura comes from: the mercenary, or the items worn with the weapon set shown, each with who carries it */
const source = (o: AuraOption): string => {
  if (o.origin === 'mercenary') return `${t('auras.mercenary')} (${props.mercenaryName})`
  if (o.origin === 'mercenaryItem') return o.sources.map((s) => item(s, props.mercenaryName)).join(', ')
  const worn = o.sources.filter((s) => !HANDS[1 - props.weaponSet]!.includes(s.slot))
  return worn.map((s) => item(s, props.characterName)).join(', ')
}

const rows = computed(() =>
  props.options
    .filter((o) => (props.mercenary ? o.reachesMercenary : o.reachesCharacter) && o.levels[props.weaponSet] !== null)
    .map((option) => ({ key: option.key, checked: counted.value.has(option.key), option })),
)
</script>

<template>
  <ChoiceList class="aura-choice" :title="t('auras.others')" :rows="rows" @switch="switchTo">
    <template #default="{ row: { option: o } }"
      >{{ o.name
      }}<span class="muted">
        · <span class="level" :class="{ 'from-item': o.origin !== 'mercenary' }">{{ level(o) }}</span> ·
        {{ source(o) }}</span
      ></template
    >
  </ChoiceList>
</template>

<style scoped>
/* level given by an item: blue, like a level that the items raise */
.from-item {
  color: var(--blue);
}
</style>
