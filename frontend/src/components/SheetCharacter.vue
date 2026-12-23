<script setup lang="ts">
import type { CharacterExperience, CharacterInfo, CharacterStats, ItemRecord } from '../api'
import { t } from '../i18n'
import { STAT_ROW } from '../statRow'
import CharacterLayout from './CharacterLayout.vue'
import ExperienceBar from './ExperienceBar.vue'
import StatsPanel from './StatsPanel.vue'

/**
 * Character tab of the sheet: the level and the experience bar, then the doll (none for a mule) and the main
 * statistics, then below the resistances and the others side by side.
 */
defineProps<{
  character: CharacterInfo
  /** character whose name matches the mule pattern */
  mule: boolean
  experience: CharacterExperience | null
  /** none when the sheet could not be read */
  stats: CharacterStats | null
  items: ItemRecord[]
  /** hidden items of the equipment */
  hiddenItems: ItemRecord[]
  selectedId?: string
  /** sheet of a backup copy */
  readOnly?: boolean
}>()
const emit = defineEmits<{ select: [item: ItemRecord] }>()
/** weapon set of the doll and of the statistics (0 = I, 1 = II) */
const weaponSet = defineModel<number>('weaponSet', { required: true })
</script>

<template>
  <div class="tab-panel" role="tabpanel">
    <div v-if="experience" class="character-xp">
      <ExperienceBar
        :level="character.level"
        :experience="experience.experience"
        :level-experience="experience.levelExperience"
        :next-level-experience="experience.nextLevelExperience"
      />
    </div>
    <section v-if="stats" class="wearer character">
      <div class="wearer-body">
        <CharacterLayout
          v-if="!mule"
          class="wearer-doll"
          part="equipment"
          :name="character.name"
          :items="items"
          :hidden-items="hiddenItems"
          v-model:weapon-set="weaponSet"
          :selected-id="selectedId"
          :unusable="stats.unusableItems"
          :read-only="readOnly"
          @select="emit('select', $event)"
        />
        <div class="stats-columns">
          <div class="stats-column panel stats-main">
            <h4 class="panel-title">{{ t('stats.main') }}</h4>
            <StatsPanel
              only="main"
              :base="stats.base"
              :equipped="stats.equipped[weaponSet]"
              :sources="stats.equippedSources[weaponSet]"
              :points="{ stat: stats.unusedStatPoints, skill: stats.unusedSkillPoints }"
            />
          </div>
        </div>
      </div>
      <div class="stats-columns stats-row">
        <div v-for="part in STAT_ROW" :key="part" :class="['stats-column', 'panel', `stats-${part}`]">
          <h4 class="panel-title">{{ t(`stats.${part}`) }}</h4>
          <StatsPanel
            :only="part"
            :base="stats.base"
            :equipped="stats.equipped[weaponSet]"
            :sources="stats.equippedSources[weaponSet]"
            :points="{ stat: stats.unusedStatPoints, skill: stats.unusedSkillPoints }"
          />
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped src="./wearer.css"></style>
<style scoped>
/* level and experience bar of the character, at the top of its tab: at the width and in the font of the card of the
   mercenary */
.character-xp {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-width: 460px;
  margin-bottom: 10px;
  font-size: 13px;
}
</style>
