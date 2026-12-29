<script setup lang="ts">
import type { CharacterInfo, CharacterStats, ItemRecord } from '../../api'
import { isEnchanted } from '../../damageText'
import { t } from '../../i18n'
import AdvancedStats from './statistics/AdvancedStats.vue'
import CharacterLayout from '../common/item-layout/CharacterLayout.vue'
import LegendRow from '../common/LegendRow.vue'
import StatsPanel from './statistics/StatsPanel.vue'

/**
 * Character tab of the sheet, in three blocks: the doll with the skills of the buttons under it (none for a mule), the
 * main statistics (with the defence, the
 * attack rating and the damage), then the resistances and the advanced statistics, under the first two or, in a wide
 * window, beside them. Each block also shows the values that the passive skills and the auras change. With two weapons
 * in hand, each weapon has its attack rating and its damage. A legend explains the colours of the values. A save that
 * could not be read has only the doll.
 */
defineProps<{
  character: CharacterInfo
  /** character whose name matches the mule pattern */
  mule: boolean
  /** weapon set of the doll and of the statistics (0 = I, 1 = II), chosen in the sheet */
  weaponSet: number
  /** none when the sheet could not be read */
  stats: CharacterStats | null
  items: ItemRecord[]
  /** hidden items of the equipment */
  hiddenItems: ItemRecord[]
  selectedId?: string
  /** sheet of a backup copy */
  readOnly?: boolean
}>()
const emit = defineEmits<{
  /** item clicked on the doll */
  select: [item: ItemRecord]
  /** id of the item clicked in the detail of a value */
  pick: [itemId: string]
}>()

/**
 * - `skills`: the skills of the two buttons, under the doll, so not for a mule;
 * - `counted`: the choices of what counts, the auras and the active skills, under the main statistics.
 */
defineSlots<{ skills?(): unknown; counted?(): unknown }>()

/** colours of the values, in the order of the legend */
const COLOURS = ['raised', 'lowered', 'capped'] as const
</script>

<template>
  <div class="tab-panel" role="tabpanel">
    <template v-if="stats">
      <LegendRow v-if="character.classId >= 0">
        <span v-for="c in COLOURS" :key="c"
          ><span :class="['sample', c]" aria-hidden="true" />{{ t(`stats.legend.${c}`) }}</span
        >
        <template #help>{{ t('stats.help') }}</template>
      </LegendRow>
      <section class="wearer character">
        <div v-if="!mule" class="equipment-column">
          <CharacterLayout
            class="wearer-doll"
            part="equipment"
            :name="character.name"
            :items="items"
            :hidden-items="hiddenItems"
            :weapon-set="weaponSet"
            hide-weapon-sets
            :selected-id="selectedId"
            :unusable="stats.unusableItems"
            :read-only="readOnly"
            @select="emit('select', $event)"
          />
          <slot name="skills" />
        </div>
        <!-- a save that could not be read has no class: its values are unknown, the API gives zeros -->
        <template v-if="character.classId >= 0">
          <div class="stats-column panel stats-main">
            <h4 class="panel-title">{{ t('stats.main') }}</h4>
            <StatsPanel
              only="main"
              :base="stats.base"
              :equipped="stats.equipped[weaponSet]"
              :sources="stats.equippedSources[weaponSet]"
              :defense="stats.defense[weaponSet]"
              :attack-rating="stats.attackRating[weaponSet]"
              :damage="stats.damage[weaponSet] ?? []"
              :with-skills="stats.withSkills[weaponSet]"
              :weapons="stats.twoWeapons?.[weaponSet]"
              :enchanted="isEnchanted(stats.timedSkills[weaponSet])"
              :points="{ stat: stats.unusedStatPoints, skill: stats.unusedSkillPoints }"
              @pick="emit('pick', $event)"
            />
            <slot name="counted" />
          </div>
          <div class="stats-side">
            <div class="stats-column panel stats-resistances">
              <h4 class="panel-title">{{ t('stats.resistances') }}</h4>
              <StatsPanel
                only="resistances"
                :base="stats.base"
                :equipped="stats.equipped[weaponSet]"
                :sources="stats.equippedSources[weaponSet]"
                :with-skills="stats.withSkills[weaponSet]"
                @pick="emit('pick', $event)"
              />
            </div>
            <div class="stats-column panel stats-advanced">
              <h4 class="panel-title">{{ t('stats.advanced') }}</h4>
              <AdvancedStats
                :lines="stats.advanced[weaponSet]"
                :with-skills="stats.withSkills[weaponSet]?.advanced"
                :passive-chances="stats.passiveChances[weaponSet]"
                :passive-skills="stats.passiveSkills[weaponSet]"
                @pick="emit('pick', $event)"
              />
            </div>
          </div>
        </template>
      </section>
    </template>
  </div>
</template>

<style scoped>
/* the doll and the statistics on a row, the resistances and the advanced statistics on the next one; in
   a wide sheet, a single row, the resistances above the advanced statistics. A narrow window puts each block under the
   previous one */
.character {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 12px 16px;
}
/* width of the doll with cells of 34 px, the largest of CharacterLayout; the skills take the same width under it */
.equipment-column {
  flex: 0 1 272px;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.wearer-doll {
  margin-bottom: 0;
}
/* fixed widths, so that the values stay close to their labels; they only shrink when they are alone on their row */
.stats-main,
.stats-advanced {
  flex: 0 1 340px;
}
.stats-side {
  flex: 1 1 440px;
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 12px 16px;
}
.stats-resistances {
  flex: 0 1 440px;
}
/* sample of a colour of the values, before its words */
.sample {
  width: 11px;
  height: 11px;
}
.raised {
  background: var(--blue);
}
.lowered {
  background: var(--red);
}
.capped {
  background: var(--gold);
}
</style>
