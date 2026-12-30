<script setup lang="ts">
import type { CharacterInfo, CharacterStats, ItemRecord } from '../../api'
import { isEnchanted } from '../../damageText'
import { t } from '../../i18n'
import AdvancedStats from './statistics/AdvancedStats.vue'
import CharacterLayout from '../common/item-layout/CharacterLayout.vue'
import LegendRow from '../common/LegendRow.vue'
import StatsPanel from './statistics/StatsPanel.vue'
import WeaponExchange from './WeaponExchange.vue'

/**
 * Character tab of the sheet, in three blocks: the doll with the skills of the buttons under it (none for a mule), the
 * main statistics (with the defence, the attack rating and the damage), then the resistances and the advanced
 * statistics, under the first two or, in a wide window, beside them (wearer.css). Each block also shows the values that
 * the passive skills and the auras change. With two weapons in hand, each weapon has its attack rating and its damage.
 * A button of the doll then simulates their exchange, and a notice under the doll says so. A legend explains the
 * colours of the values. A save that could not be read has only the doll.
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
  /** the two weapons of the set shown are exchanged: `stats` holds the simulated values */
  exchanged: boolean
}>()
const emit = defineEmits<{
  /** item clicked on the doll */
  select: [item: ItemRecord]
  /** id of the item clicked in the detail of a value */
  pick: [itemId: string]
  /** the simulation of the weapon set shown starts or stops */
  exchange: []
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
      <section class="wearer character wearer-body">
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
            :exchanged="exchanged"
            @select="emit('select', $event)"
          >
            <template v-if="stats.twoWeapons?.[weaponSet]" #hands>
              <WeaponExchange :exchanged="exchanged" @toggle="emit('exchange')" />
            </template>
          </CharacterLayout>
          <p v-if="exchanged" class="simulation" role="status">
            <strong>{{ t('exchange.simulation') }}</strong>
            {{ t('exchange.notice') }}
          </p>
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

<style scoped src="./wearer.css"></style>
<style scoped>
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
/* the weapons are exchanged: a dark band closed by a gold bar on its left */
.simulation {
  margin: 0;
  padding: 8px 12px;
  border-left: var(--selection-bar) solid var(--gold);
  background: color-mix(in srgb, var(--black) 34%, transparent);
}
.simulation strong {
  color: var(--gold);
}
</style>
