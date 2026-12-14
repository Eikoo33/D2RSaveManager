<script setup lang="ts">
import { computed, ref } from 'vue'
import type { MercenaryInfo } from '../api'
import { formatNumber, t } from '../i18n'
import { skillIcon } from '../skillIcons'
import ExperienceBar from './ExperienceBar.vue'
import StatSources from './StatSources.vue'

/**
 * Carte d'identité du mercenaire, en tête de son bloc sur la fiche du personnage : nom, type, acte et difficulté
 * d'embauche sur une ligne, puis variante (icône de sa compétence, son nom en infobulle ; son nom écrit si la
 * compétence n'a pas d'image) et niveau de cette compétence avec les objets (en bleu s'ils le montent, détail par
 * source au survol, comme les statistiques), ligne omise s'il n'y a ni l'une ni l'autre ; pastille « mort », niveau,
 * et barre de progression de l'expérience vers le niveau suivant (pleine au niveau maximum ; `ExperienceBar`).
 */
const props = defineProps<{ mercenary: MercenaryInfo }>()

/** noms des difficultés (ceux des colonnes de résistances), dans l'ordre du jeu : 1 normal, 2 cauchemar, 3 enfer */
const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const

/** icône de la compétence de variante */
const icon = computed(() => skillIcon(props.mercenary.variantSkill))

/** ligne du type : type, acte et difficulté d'embauche */
const kindLine = computed(() => {
  const { kind, act, difficulty } = props.mercenary
  return t('mercenary.kindLine', { kind, act, difficulty: t(`stats.${DIFFICULTIES[difficulty - 1]}`) })
})

/** niveau de la compétence de variante survolé : son détail par source est montré */
const hovered = ref(false)
</script>

<template>
  <div class="merc-card">
    <div class="merc-head">
      <h3 class="merc-name">{{ mercenary.name }}</h3>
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
      <!-- niveau de la compétence avec objets : bleu s'ils le montent, détail au survol comme les statistiques -->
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
  /* largeur des statistiques du mercenaire : la barre d'expérience ne traverse pas tout un bloc empilé */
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
/* nom : titre de la carte, en or comme celui de la fiche, plus petit */
.merc-name {
  margin: 0;
  font-size: 17px;
  color: var(--gold);
}
/* ligne de la variante : son icône (ou son nom), puis le niveau de sa compétence, alignés au centre */
.merc-hire {
  display: flex;
  align-items: center;
  gap: 6px;
}
/* niveau de la compétence de variante : bleu quand les objets le montent, comme les statistiques ; son détail par
   source s'ouvre au survol */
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
/* détail aligné sur le bord gauche du niveau, proche du bord gauche de la carte : il s'étend vers la droite */
.skill-level :deep(.sources) {
  right: auto;
  left: 0;
}
/* icône de la compétence de variante : carrée, coins arrondis comme dans le jeu */
.skill-icon {
  width: 32px;
  height: 32px;
  border: 1px solid var(--border);
  border-radius: 4px;
}
</style>
