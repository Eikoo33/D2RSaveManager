<script setup lang="ts">
import type { CharacterInfo, ItemRecord, MercenaryInfo, MercenaryStats } from '../api'
import { t } from '../i18n'
import AdvancedStats from './AdvancedStats.vue'
import CharacterLayout from './CharacterLayout.vue'
import MercenaryCard from './MercenaryCard.vue'
import StatsPanel from './StatsPanel.vue'

/**
 * Mercenary tab of the sheet: its card, its doll (none for a mule) and its main statistics (with its defence, its
 * attack rating and its damage), below its resistances and its advanced statistics. With two swords, each sword has its
 * attack rating and its damage. The auras of its items are in the side window of the sheet.
 */
defineProps<{
  character: CharacterInfo
  /** character whose name matches the mule pattern */
  mule: boolean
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
</script>

<template>
  <div class="tab-panel" role="tabpanel">
    <section class="wearer mercenary">
      <MercenaryCard v-if="mercenary" :mercenary="mercenary" @pick="emit('pick', $event)" />
      <p v-if="stats" class="help-line">{{ t('stats.help') }}</p>
      <div class="merc-body">
        <div class="wearer-body">
          <CharacterLayout
            v-if="!mule"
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
          <div v-if="stats" class="stats-columns">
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
                :weapons="stats.twoWeapons"
                @pick="emit('pick', $event)"
              />
            </div>
          </div>
        </div>
        <div v-if="stats" class="stats-columns stats-row">
          <div class="stats-column panel stats-resistances">
            <h4 class="panel-title">{{ t('stats.resistances') }}</h4>
            <StatsPanel
              only="resistances"
              :base="stats.base"
              :equipped="stats.equipped"
              :sources="stats.equippedSources"
              @pick="emit('pick', $event)"
            />
          </div>
          <div class="stats-column panel stats-advanced">
            <h4 class="panel-title">{{ t('stats.advanced') }}</h4>
            <AdvancedStats :lines="stats.advanced" @pick="emit('pick', $event)" />
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped src="./wearer.css"></style>
<style scoped>
.help-line {
  margin-bottom: 10px;
}
</style>
