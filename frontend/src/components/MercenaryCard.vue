<script setup lang="ts">
import { computed, ref } from 'vue'
import type { MercenaryInfo } from '../api'
import { formatNumber, t } from '../i18n'
import { skillIcon } from '../skillIcons'
import StatSources from './StatSources.vue'

/**
 * Carte d'identité du mercenaire, en tête de son bloc sur la fiche du personnage : nom, type et acte, variante
 * (icône de sa compétence, son nom en infobulle ; son nom écrit si la compétence n'a pas d'image), niveau de cette
 * compétence avec les objets (en bleu s'ils le montent, détail par source au survol, comme les statistiques) et
 * difficulté d'embauche, pastille « mort », niveau, et barre de progression de l'expérience vers le niveau suivant
 * (pleine au niveau maximum).
 */
const props = defineProps<{ mercenary: MercenaryInfo }>()

/** noms des difficultés (ceux des colonnes de résistances), dans l'ordre du jeu : 1 normal, 2 cauchemar, 3 enfer */
const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const

/** icône de la compétence de variante */
const icon = computed(() => skillIcon(props.mercenary.variantSkill))

/** difficulté d'embauche, précédée d'un séparateur après l'icône de la variante ou son nom (écrit sans icône) */
const hire = computed(() => {
  const difficulty = t(`stats.${DIFFICULTIES[props.mercenary.difficulty - 1]}`)
  return icon.value || props.mercenary.variant ? `· ${difficulty}` : difficulty
})

/** niveau de la compétence de variante survolé : son détail par source est montré */
const hovered = ref(false)

/** progression dans le niveau, en pour cent arrondis à l'inférieur ; 100 au niveau maximum */
const percent = computed(() => {
  const { experience, levelExperience, nextLevelExperience } = props.mercenary
  if (nextLevelExperience === null) return 100
  return Math.floor(((experience - levelExperience) * 100) / (nextLevelExperience - levelExperience))
})

const experience = computed(() => {
  const xp = formatNumber(props.mercenary.experience)
  return props.mercenary.nextLevelExperience === null
    ? t('mercenary.experienceMax', { xp })
    : t('mercenary.experience', { xp, percent: t('stats.percent', { n: formatNumber(percent.value) }) })
})
</script>

<template>
  <div class="merc-card">
    <div class="merc-head">
      <h3 class="merc-name">{{ mercenary.name }}</h3>
      <span v-if="mercenary.dead" class="badge dead">{{ t('dead') }}</span>
    </div>
    <div class="merc-kind muted">{{ t('mercenary.kindLine', { kind: mercenary.kind, act: mercenary.act }) }}</div>
    <div class="merc-hire muted">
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
      {{ ' ' }}<span>{{ hire }}</span>
    </div>
    <div class="merc-level">{{ t('mercenary.level', { n: mercenary.level }) }}</div>
    <div
      class="xp-bar"
      role="progressbar"
      aria-valuemin="0"
      aria-valuemax="100"
      :aria-valuenow="percent"
      :aria-label="t('mercenary.experienceBar')"
    >
      <div class="xp-fill" :style="{ width: `${percent}%` }" />
    </div>
    <div class="xp-text faint">{{ experience }}</div>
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
/* ligne d'embauche : icône de la variante, puis la difficulté, alignées au centre */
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
.merc-level {
  margin-top: 4px;
}
/* barre d'expérience : fond des pastilles, remplie en or-sombre jusqu'à la progression */
.xp-bar {
  height: 6px;
  margin-top: 3px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--panel-2);
  overflow: hidden;
}
.xp-fill {
  height: 100%;
  background: var(--gold-dim);
}
.xp-text {
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}
</style>
