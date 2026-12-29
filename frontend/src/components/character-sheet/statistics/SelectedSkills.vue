<script setup lang="ts" generic="K extends string">
import type { DamageLine } from '../../../api'
import type { SkillCard } from '../../../skillCards'
import { t } from '../../../i18n'
import SelectedSkillCard from './SelectedSkillCard.vue'

/**
 * Skills block of a wearer: one card per selected skill (`SelectedSkillCard`), and the way back to the first
 * skills when one was changed. Pure component: the parent makes the cards (`skillCards.ts`) and keeps the choices.
 */
defineProps<{
  cards: SkillCard<K>[]
  /** words of the way back, null when no skill was changed */
  back: string | null
  /** tooltip of the way back: what else it does */
  backHint?: string
  /** Enchant is active (`isEnchanted`): it gives its colour to the damage of the hits with the weapon */
  enchanted?: boolean
  /** damage of the normal attack (`attackDamage`): it gives its colour to some skills */
  attack?: DamageLine[]
}>()
const emit = defineEmits<{
  /** skill chosen on the card `key` */
  choose: [key: K, skillId: number]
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
        :base-hint="card.baseHint"
        :groups="card.groups"
        :note="card.note"
        :counted="card.counted"
        :enchanted="enchanted"
        :attack="attack"
        @choose="emit('choose', card.key, $event)"
        @pick="emit('pick', $event)"
      />
    </div>
    <button v-if="back" type="button" class="link reset" :title="backHint" @click="emit('reset')">
      <span aria-hidden="true">↺</span>{{ ' ' }}{{ back }}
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
