<script setup lang="ts" generic="K extends string">
import type { Shape } from '../../../api'
import type { SkillCard } from '../../../skillCards'
import { t } from '../../../i18n'
import SelectedSkillCard from './SelectedSkillCard.vue'

/**
 * Skills block of a wearer: one card per selected skill (`SelectedSkillCard`), and the way back to the skills of the
 * game when one was changed. Pure component: the parent makes the cards (`skillCards.ts`) and keeps the choices.
 */
defineProps<{
  cards: SkillCard<K>[]
  /** names of the trees of the class, in their order */
  trees: string[]
  /** the user changed a skill: there is something to go back to */
  changed: boolean
}>()
const emit = defineEmits<{
  /** skill chosen on the card `key` */
  choose: [key: K, skillId: number]
  shape: [shape: Shape]
  holyShield: [on: boolean]
  reset: []
  pick: [itemId: string]
}>()
</script>

<template>
  <section class="selected-skills panel">
    <h4 class="panel-title">{{ t('selectedSkills.title') }}</h4>
    <div class="cards">
      <SelectedSkillCard
        v-for="card in cards"
        :key="card.key"
        :side="card.side"
        :skill="card.skill"
        :button="card.button"
        :options="card.options"
        :trees="trees"
        :note="card.note"
        @choose="emit('choose', card.key, $event)"
        @shape="emit('shape', $event)"
        @holy-shield="emit('holyShield', $event)"
        @pick="emit('pick', $event)"
      />
    </div>
    <button v-if="changed" type="button" class="link reset" @click="emit('reset')">
      <span aria-hidden="true">↺</span>{{ ' ' }}{{ t('selectedSkills.reset') }}
    </button>
  </section>
</template>

<style scoped>
.cards {
  display: grid;
  gap: 10px;
}
.reset {
  margin-top: 8px;
  font-size: 12.5px;
  color: var(--gold);
}
</style>
