<script setup lang="ts">
import type { CharacterInfo, CharacterStats, ItemRecord } from '../api'
import { t } from '../i18n'
import CharacterLayout from './CharacterLayout.vue'
import LegendRow from './LegendRow.vue'
import StatsPanel from './StatsPanel.vue'

/**
 * Character tab of the sheet, in three blocks side by side: the doll (none for a mule), the main statistics, then the
 * resistances above the others. A legend explains the colours of the values.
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

/** colours of the values, in the order of the legend */
const COLOURS = ['raised', 'lowered', 'capped'] as const
/** blocks of the third column */
const SIDE = ['resistances', 'others'] as const
</script>

<template>
  <div class="tab-panel" role="tabpanel">
    <template v-if="stats">
      <LegendRow>
        <span v-for="c in COLOURS" :key="c"
          ><span :class="['sample', c]" aria-hidden="true" />{{ t(`stats.legend.${c}`) }}</span
        >
      </LegendRow>
      <section class="wearer character">
        <CharacterLayout
          v-if="!mule"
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
        <div class="stats-column panel stats-main">
          <h4 class="panel-title">{{ t('stats.main') }}</h4>
          <StatsPanel
            only="main"
            :base="stats.base"
            :equipped="stats.equipped[weaponSet]"
            :sources="stats.equippedSources[weaponSet]"
            :points="{ stat: stats.unusedStatPoints, skill: stats.unusedSkillPoints }"
            @pick="emit('pick', $event)"
          />
        </div>
        <div class="stats-side">
          <div v-for="part in SIDE" :key="part" :class="['stats-column', 'panel', `stats-${part}`]">
            <h4 class="panel-title">{{ t(`stats.${part}`) }}</h4>
            <StatsPanel
              :only="part"
              :base="stats.base"
              :equipped="stats.equipped[weaponSet]"
              :sources="stats.equippedSources[weaponSet]"
              @pick="emit('pick', $event)"
            />
          </div>
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped>
/* the three blocks on one line in a window of 1440 px (848 px for the sheet), where each one takes its share of what is
   left; the third one goes below in a narrow window, as wide as it can be */
.character {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 12px 16px;
}
/* from cells of 24.5 px to cells of 34 px, the largest of CharacterLayout */
.wearer-doll {
  flex: 1 1 196px;
  max-width: 272px;
  margin-bottom: 0;
}
.stats-main {
  flex: 1 1 268px;
  max-width: 340px;
}
.stats-side {
  flex: 1 1 324px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: 440px;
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
