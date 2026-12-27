<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import type { AuraOption, AuraSource, GameMode } from '../../../api'
import { auraChoice, chooseOwnAura, chosenAuras, countedAuras, switchAura } from '../../../auraChoice'
import { SLOTS } from '../../../dollSlots'
import { formatNumber, locale, t } from '../../../i18n'

/**
 * Choice of the auras that count in the values with the skills of a character: a radio button per own aura, one active
 * at most, and a box per aura from elsewhere (its items, its mercenary, the items of its mercenary). The browser
 * remembers the choice (`auraChoice.ts`). A line tells where the aura comes from, then in parentheses who carries it
 * and, for an item, its place. An aura that the weapon set shown does not give is greyed and keeps its tick.
 * Nothing drawn without an aura.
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

function choose(key: string | null) {
  chooseOwnAura(props.mode, props.characterId, key)
  writes.value++
}
function switchTo(key: string, event: Event) {
  switchAura(props.mode, props.characterId, key, (event.target as HTMLInputElement).checked)
  writes.value++
}

/** the radio buttons of a block are a group of their own */
const group = useId()
const own = computed(() => props.options.filter((o) => o.origin === 'own'))
const others = computed(() => props.options.filter((o) => o.origin !== 'own'))

const SETS = ['I', 'II']
/** a text of the equipment inside a line: its first letter only is lowered, the number of a weapon set keeps its own */
const inLine = (text: string) => text[0]!.toLocaleLowerCase(locale.value) + text.slice(1)
/** weapon set I (0) or II (1), named as in the rest of the interface */
const setName = (set: number) => inLine(t('layout.weaponSet', { n: SETS[set]! }))
const levelText = (n: number) => t('chars.level', { n: formatNumber(n) })
/** level of an aura: one per weapon set when they give two levels, otherwise a single one */
const level = (o: AuraOption): string => {
  const [first, second] = o.levels
  return first && second && first !== second
    ? [first, second].map((n, i) => `${levelText(n)} (${setName(i)})`).join(' · ')
    : levelText((first ?? second)!)
}
/** only the other weapon set gives this aura: no value shown counts it */
const away = (o: AuraOption) => o.levels[props.weaponSet] === null

/** place of a worn item, in the words of the equipment doll; with its weapon set for a hand of the character */
const place = (slot: number, ofCharacter: boolean): string[] => {
  const { key, locations } = SLOTS.find((s) => s.locations.includes(slot))!
  const name = inLine(t(`layout.slot.${key}` as Parameters<typeof t>[0]))
  return ofCharacter && locations.length > 1 ? [name, setName(locations.indexOf(slot))] : [name]
}
/** item that gives an aura: its name, then who wears it and where */
const item = ({ name, slot }: AuraSource, carrier: string | undefined, ofCharacter: boolean) =>
  `${name} (${[carrier, ...(slot === null ? [] : place(slot, ofCharacter))].join(', ')})`
/** where an aura comes from: a skill, the mercenary or items, each with who carries it */
const source = (o: AuraOption): string => {
  if (o.origin === 'own') return `${t('auras.skill')} (${props.characterName})`
  if (o.origin === 'mercenary') return `${t('auras.mercenary')} (${props.mercenaryName})`
  const ofCharacter = o.origin === 'item'
  const carrier = ofCharacter ? props.characterName : props.mercenaryName
  return o.sources.map((s) => item(s, carrier, ofCharacter)).join(', ')
}
</script>

<template>
  <div v-if="options.length" class="aura-choice">
    <fieldset v-if="own.length">
      <legend>{{ t('auras.own') }}</legend>
      <label>
        <input
          type="radio"
          :name="group"
          :checked="!own.some((o) => counted.has(o.key))"
          @change="choose(null)"
        />
        {{ t('auras.none') }}
      </label>
      <label v-for="o in own" :key="o.key">
        <input type="radio" :name="group" :checked="counted.has(o.key)" @change="choose(o.key)" />
        <span
          >{{ o.name
          }}<span class="muted"> · <span class="level">{{ level(o) }}</span> · {{ source(o) }}</span></span
        >
      </label>
    </fieldset>
    <fieldset v-if="others.length">
      <legend>{{ t('auras.others') }}</legend>
      <label
        v-for="o in others"
        :key="o.key"
        :class="{ away: away(o) }"
        :title="away(o) ? t('auras.otherSet', { set: SETS[1 - weaponSet] }) : undefined"
      >
        <input
          type="checkbox"
          :checked="counted.has(o.key)"
          :disabled="away(o)"
          @change="switchTo(o.key, $event)"
        />
        <span
          >{{ o.name
          }}<span class="muted">
            · <span class="level" :class="{ 'from-item': o.origin !== 'mercenary' }">{{ level(o) }}</span> ·
            {{ source(o) }}</span
          ></span
        >
      </label>
    </fieldset>
  </div>
</template>

<style scoped>
.aura-choice {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-top: 10px;
  font-size: 12.5px;
}
fieldset {
  min-width: 0;
  margin: 0;
  padding: 0;
  border: 0;
}
/* title of a part, like the header of a table of statistics */
legend {
  padding: 0 4px 2px;
  font-size: 11px;
  color: var(--muted);
}
/* level given by an item: blue, like a level that the items raise */
.from-item {
  color: var(--blue);
}
/* a long line goes on under its name, not under its box */
label {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  padding: 2px 4px;
  cursor: pointer;
}
/* greyed like a button that cannot be clicked */
.away {
  opacity: 0.45;
  cursor: default;
}
input {
  flex: none;
  width: 14px;
  height: 14px;
  margin: 2px 0 0;
  accent-color: var(--gold);
}
</style>
