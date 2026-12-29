<script setup lang="ts">
import { computed } from 'vue'
import type { CharacterInfo, ItemRecord, MercenaryInfo, MercenaryStats } from '../../api'
import { t } from '../../i18n'
import AdvancedStats from './statistics/AdvancedStats.vue'
import CharacterLayout from '../common/item-layout/CharacterLayout.vue'
import MercenaryCard from './MercenaryCard.vue'
import StatsPanel from './statistics/StatsPanel.vue'

/**
 * Mercenary tab of the sheet: its card, then three blocks, as on the Character tab: its doll with its skills under it
 * (none for a mule), its main statistics (with its defence, its attack rating and its damage), then its resistances and
 * its advanced statistics, under the first two or, in a wide tab, beside them (wearer.css). Each block also shows the
 * values that its passive skill and the auras change. With two swords, each sword has its attack rating and its damage.
 * The auras of its items are in the side window of the sheet.
 */
const props = defineProps<{
  character: CharacterInfo
  /** character whose name matches the mule pattern */
  mule: boolean
  /** weapon set of the character (0 = I, 1 = II), chosen in the sheet: the auras of the character depend on it */
  weaponSet: number
  /** identity of the mercenary (name, type, experience), null when it is not known */
  mercenary: MercenaryInfo | null
  /** statistics of the mercenary */
  stats: MercenaryStats | null
  items: ItemRecord[]
  selectedId?: string
  /** sheet of a backup copy */
  readOnly?: boolean
}>()
const emit = defineEmits<{
  /** item clicked on the doll */
  select: [item: ItemRecord]
  /** id of the item clicked in the detail of a value or of the level of its skill */
  pick: [itemId: string]
}>()
/**
 * - `skills`: its skills, under the doll, so not for a mule;
 * - `counted`: the choices of what counts, the auras and the active skills, under the main statistics.
 */
defineSlots<{ skills?(): unknown; counted?(): unknown }>()

/** values that its passive skill and the auras change, with the weapon set shown */
const withSkills = computed(() => props.stats?.withSkills[props.weaponSet])
const weapons = computed(() =>
  props.stats?.twoWeapons?.map((w) => ({ ...w, withSkills: w.withSkills[props.weaponSet] })),
)
</script>

<template>
  <div class="tab-panel" role="tabpanel">
    <section class="wearer mercenary">
      <MercenaryCard v-if="mercenary" :mercenary="mercenary" @pick="emit('pick', $event)" />
      <p v-if="stats" class="help-line">{{ t('stats.help') }}</p>
      <div class="wearer-body">
        <div v-if="!mule" class="equipment-column">
          <CharacterLayout
            class="wearer-doll"
            part="mercenary"
            :name="character.name"
            :items="items"
            :has-mercenary="character.hasMercenary"
            :selected-id="selectedId"
            :mercenary-unusable="stats?.unusableItems"
            :read-only="readOnly"
            @select="emit('select', $event)"
          />
          <slot name="skills" />
        </div>
        <template v-if="stats">
          <div class="stats-column panel stats-main">
            <h4 class="panel-title">{{ t('stats.main') }}</h4>
            <StatsPanel
              only="main"
              :base="stats.base"
              :equipped="stats.equipped"
              :sources="stats.equippedSources"
              :defense="stats.defense"
              :attack-rating="stats.attackRating"
              :damage="stats.damage ?? []"
              :with-skills="withSkills"
              :weapons="weapons"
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
                :equipped="stats.equipped"
                :sources="stats.equippedSources"
                :with-skills="withSkills"
                @pick="emit('pick', $event)"
              />
            </div>
            <div class="stats-column panel stats-advanced">
              <h4 class="panel-title">{{ t('stats.advanced') }}</h4>
              <AdvancedStats
                :lines="stats.advanced"
                :with-skills="withSkills?.advanced"
                @pick="emit('pick', $event)"
              />
            </div>
          </div>
        </template>
      </div>
    </section>
  </div>
</template>

<style scoped src="./wearer.css"></style>
<style scoped>
.help-line {
  margin-bottom: 10px;
}
/* its basis is a doll of 6 columns with cells of 34 px: the statistics stay beside it as long as this doll fits. It
   takes the free room of its line before the resistances, up to the width of the Character tab */
.mercenary .equipment-column {
  flex: 999 1 204px;
  max-width: 272px;
}
</style>
