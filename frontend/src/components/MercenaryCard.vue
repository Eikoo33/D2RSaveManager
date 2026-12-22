<script setup lang="ts">
import { computed, ref } from 'vue'
import type { MercenaryInfo } from '../api'
import { formatNumber, t } from '../i18n'
import { skillIcon } from '../skillIcons'
import ExperienceBar from './ExperienceBar.vue'
import StatSources from './StatSources.vue'

/**
 * Identity card of the mercenary, at the top of its block on the character sheet: name, then type, act and difficulty
 * of hire on one line, then variant (icon of its skill, its name as a tooltip; its name written when the skill has no
 * image) and level of this skill with the items (in blue when they raise it, detail by source on hover, like the
 * statistics), line left out when it has neither; "dead" badge, level, and progress bar of the experience towards the
 * next level (full at the maximum level; `ExperienceBar`).
 */
const props = defineProps<{ mercenary: MercenaryInfo }>()

/** names of the difficulties (those of the resistance columns), in game order: 1 normal, 2 nightmare, 3 hell */
const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const

/** icon of the skill of the variant */
const icon = computed(() => skillIcon(props.mercenary.variantSkill))

/** line of the type: type, act and difficulty of hire */
const kindLine = computed(() => {
  const { kind, act, difficulty } = props.mercenary
  return t('mercenary.kindLine', { kind, act, difficulty: t(`stats.${DIFFICULTIES[difficulty - 1]}`) })
})

/** level of the skill of the variant hovered: its detail by source is shown */
const hovered = ref(false)
</script>

<template>
  <div class="merc-card">
    <div class="merc-head">
      <h3 class="merc-name detail-name">{{ mercenary.name }}</h3>
      <span v-if="mercenary.dead" class="badge dead">{{ t('dead') }}</span>
    </div>
    <div class="merc-kind muted">{{ kindLine }}</div>
    <div v-if="icon || mercenary.variant || mercenary.variantSkillLevelWithItems" class="merc-hire muted">
      <img
        v-if="icon"
        class="skill-icon"
        :src="icon"
        :alt="mercenary.variant"
        :title="mercenary.variant"
        draggable="false"
      />
      <span v-else-if="mercenary.variant">{{ mercenary.variant }}</span>{{ ' ' }}
      <!-- level of the skill with items: blue when they raise it, detail on hover like the statistics -->
      <span
        v-if="mercenary.variantSkillLevelWithItems"
        class="skill-level detailed"
        :class="{ raised: mercenary.variantSkillLevelWithItems > mercenary.variantSkillLevel }"
        @mouseenter="hovered = true"
        @mouseleave="hovered = false"
      >
        {{ t('chars.level', { n: formatNumber(mercenary.variantSkillLevelWithItems) }) }}
        <StatSources
          v-if="hovered"
          :lines="mercenary.variantSkillLevelSources"
          :total="mercenary.variantSkillLevelWithItems"
        />
      </span>
    </div>
    <ExperienceBar
      :level="mercenary.level"
      :experience="mercenary.experience"
      :level-experience="mercenary.levelExperience"
      :next-level-experience="mercenary.nextLevelExperience"
    />
  </div>
</template>

<style scoped>
.merc-card {
  display: flex;
  flex-direction: column;
  gap: 2px;
  /* width of the statistics of the mercenary: the experience bar does not cross a whole stacked block */
  max-width: 460px;
  margin-bottom: 10px;
  font-size: 13px;
}
.merc-head {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}
/* name: title of the card, in gold like the one of the sheet, smaller */
.merc-name {
  margin: 0;
  font-size: 17px;
  color: var(--gold);
}
/* line of the variant: its icon (or its name), then the level of its skill, centred on one line */
.merc-hire {
  display: flex;
  align-items: center;
  gap: 6px;
}
/* level of the skill of the variant: blue when the items raise it, like the statistics; its detail by source opens on
   hover */
.skill-level {
  color: var(--text);
}
.raised {
  color: var(--blue);
}
.detailed {
  position: relative;
  cursor: help;
}
/* detail aligned with the left edge of the level, close to the left edge of the card: it extends to the right */
.skill-level :deep(.sources) {
  right: auto;
  left: 0;
}
/* icon of the skill of the variant: square */
.skill-icon {
  width: 32px;
  height: 32px;
  border: 1px solid var(--border);
}
</style>
