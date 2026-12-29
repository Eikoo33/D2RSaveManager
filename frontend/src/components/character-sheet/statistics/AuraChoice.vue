<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { AuraOption, AuraSource, GameMode } from '../../../api'
import { auraChoice, chosenAuras, countedAuras, switchAura } from '../../../auraChoice'
import { SLOTS } from '../../../dollSlots'
import { inLine, levelText, t } from '../../../i18n'
import { levelInSet, WEAPON_SETS, weaponSetName } from '../../../weaponSets'
import ChoiceList from './ChoiceList.vue'

/**
 * Choice of the auras that count in the values with the skills of a character: a box per aura of its items, of its
 * mercenary and of the items of its mercenary. The aura of the character itself is not there: it is the one of its
 * right button. The browser remembers the choice (`auraChoice.ts`). A line tells where the aura comes from, then in
 * parentheses who carries it and, for an item, its place. An aura that the weapon set shown does not give is greyed
 * and keeps its tick. Each tab only draws the auras that have an effect on its wearer; the others keep their state and
 * stay in the choice, which is the same in both tabs. Nothing drawn without an aura to show.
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

/** level of an aura: one per weapon set when they give two levels, otherwise a single one */
const level = (o: AuraOption): string => {
  const [first, second] = o.levels
  return first && second && first !== second
    ? [first, second].map(levelInSet).join(' · ')
    : levelText((first ?? second)!)
}
/** only the other weapon set gives this aura: no value shown counts it */
const away = (o: AuraOption) => o.levels[props.weaponSet] === null

/** place of a worn item, in the words of the equipment doll; with its weapon set for a hand of the character */
const place = (slot: number, ofCharacter: boolean): string[] => {
  const { key, locations } = SLOTS.find((s) => s.locations.includes(slot))!
  const name = inLine(t(`layout.slot.${key}` as Parameters<typeof t>[0]))
  return ofCharacter && locations.length > 1 ? [name, weaponSetName(locations.indexOf(slot))] : [name]
}
/** item that gives an aura: its name, then who wears it and where */
const item = ({ name, slot }: AuraSource, carrier: string | undefined, ofCharacter: boolean) =>
  `${name} (${[carrier, ...(slot === null ? [] : place(slot, ofCharacter))].join(', ')})`
/** where an aura comes from: the mercenary or items, each with who carries it */
const source = (o: AuraOption): string => {
  if (o.origin === 'mercenary') return `${t('auras.mercenary')} (${props.mercenaryName})`
  const ofCharacter = o.origin === 'item'
  const carrier = ofCharacter ? props.characterName : props.mercenaryName
  return o.sources.map((s) => item(s, carrier, ofCharacter)).join(', ')
}

const rows = computed(() =>
  props.options
    .filter((option) => (props.mercenary ? option.reachesMercenary : option.reachesCharacter))
    .map((option) => ({
      key: option.key,
      checked: counted.value.has(option.key),
      disabled: away(option),
      title: away(option) ? t('auras.otherSet', { set: WEAPON_SETS[1 - props.weaponSet]! }) : undefined,
      option,
    })),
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
