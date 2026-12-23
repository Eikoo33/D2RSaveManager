<script setup lang="ts">
import type { CharacterInfo, ItemRecord, MercenaryInfo, MercenaryStats } from '../api'
import { t } from '../i18n'
import { STAT_ROW } from '../statRow'
import CharacterLayout from './CharacterLayout.vue'
import MercenaryCard from './MercenaryCard.vue'
import StatsPanel from './StatsPanel.vue'

/**
 * Mercenary tab of the sheet: its card, its doll (none for a mule) and its main statistics (with its defence and its
 * damage), below its resistances and the others. The auras of its items are in the side window of the sheet.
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
                :damage="stats.damage"
                @pick="emit('pick', $event)"
              />
            </div>
          </div>
        </div>
        <div v-if="stats" class="stats-columns stats-row">
          <div v-for="part in STAT_ROW" :key="part" :class="['stats-column', 'panel', `stats-${part}`]">
            <h4 class="panel-title">{{ t(`stats.${part}`) }}</h4>
            <StatsPanel
              :only="part"
              :base="stats.base"
              :equipped="stats.equipped"
              :sources="stats.equippedSources"
              @pick="emit('pick', $event)"
            />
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
/* Mercenary tab: its two rows of statistics, in a block at the width of the wider row. Explicit widths per
   step of the tab (a fit-content width would count the resistances, flex: 0 1 440px, at the width of their content, and
   the block, too narrow, would push the others under the resistances): by default, the second row, resistances (440 px)
   + gap (16 px) + others (340 px), that is 796 px, or the tab if it is narrower */
.mercenary {
  container: merc-wearer / inline-size;
}
.merc-body {
  width: min(100%, 796px);
}
/* narrower, the second row wraps (resistances, then the others below): the block is bounded to the first row, the doll
   at its ideal width (six columns of cells of 34 px, 204 px) + gap (16 px) + statistics (340 px), that is 560 px;
   without a doll (mule), to the resistances (440 px), wider than the statistics */
@container merc-wearer (width < 796px) {
  .merc-body {
    width: min(100%, 560px);
  }
  .merc-body:not(:has(.wearer-doll)) {
    width: min(100%, 440px);
  }
}
/* narrower still, the first row wraps too (doll, then statistics below): the widest column is then the one of the
   resistances (440 px, wider than the doll, even with eight columns: 272 px), the block is bounded to it, with or
   without a doll; narrower than 440 px, it fills the tab. After the previous rule, to win over it at equal
   specificity */
@container merc-wearer (width < 560px) {
  .merc-body {
    width: min(100%, 440px);
  }
}
</style>
