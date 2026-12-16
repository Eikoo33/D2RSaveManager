<script setup lang="ts">
import { computed } from 'vue'
import type { ItemSkillLine, MercenaryAura, SkillCell, SkillTree } from '../api'
import { t, tItem } from '../i18n'
import { skillIcon } from '../skillIcons'
import StatSources from './StatSources.vue'

/**
 * colonne de droite de l'onglet Compétences : le détail de la compétence choisie, son arbre (ou « donnée par les
 * objets », `tree` nul, ou « aura donnée par un objet » pour une aura d'un objet), puis son type (l'élément de ses
 * dégâts, dans sa couleur du jeu, s'il en a un), pour une compétence d'arbre, son niveau requis, ses prérequis et ses
 * points investis, enfin son niveau avec chaque jeu d'armes, celui affiché distingué, et la composition de ce niveau
 * (`StatSources`, comme l'infobulle de l'arbre, ici dans la colonne). Ses libellés (« Fermer », « Type », « Niveau requis »…, le titre de la composition) suivent la
 * langue de l'interface (`t`, demande de l'utilisateur, 2026-12-15) ; ce qui vient du jeu suit celle des objets : noms
 * de la compétence, de son arbre et de ses prérequis (du serveur), valeur de l'élément (`tItem`) et lignes de la
 * composition (`item-texts`). Le nom d'un objet de la composition est cliquable : `pick` demande à montrer l'objet
 * dans la fiche.
 *
 * Sert aussi à la colonne de droite de l'onglet Mercenaire pour une aura de ses objets (`MercenaryAura`, sans arbre ni
 * jeu d'armes : le mercenaire n'en a qu'un) : « aura donnée par un objet », son type, son seul niveau et sa
 * composition.
 */
const props = withDefaults(
  defineProps<{ skill: SkillCell | ItemSkillLine | MercenaryAura; tree?: SkillTree | null; weaponSet?: number }>(),
  { tree: null, weaponSet: 0 },
)
/** retour au résumé des compétences ; objet à montrer (son `ItemRecord.id`) */
const emit = defineEmits<{ back: []; pick: [itemId: string] }>()

const SETS = ['I', 'II']

/** identifiant de l'icône : `skill` pour une aura du mercenaire, `icon` sinon */
const icon = computed(() => ('skill' in props.skill ? props.skill.skill : props.skill.icon))

/** origine sous le nom : l'arbre d'une compétence d'arbre, sinon compétence ou aura des objets */
const origin = computed(() => {
  const s = props.skill
  if ('base' in s) return props.tree!.name
  return t('skill' in s || s.aura ? 'skills.detail.aura' : 'skills.detail.fromItems')
})

/**
 * lignes du niveau : une par jeu d'armes, celui affiché distingué ; une seule, sans jeu d'armes, pour une aura du
 * mercenaire
 */
const levels = computed(() => {
  const s = props.skill
  if ('skill' in s) return [{ label: t('skills.detail.levelNoSet'), value: s.level, shown: false }]
  return s.levels.map((n, i) => ({
    label: t('skills.detail.level', { set: SETS[i] }),
    value: n,
    shown: i === props.weaponSet,
  }))
})

/** composition du niveau montré (celui du jeu d'armes affiché) : montrée seulement s'il n'est pas nul */
const composition = computed(() => {
  const s = props.skill
  if ('skill' in s) return { title: t('skills.detail.compositionNoSet'), lines: s.sources, total: s.level }
  return {
    title: t('skills.detail.composition', { set: SETS[props.weaponSet] }),
    lines: s.sources[props.weaponSet],
    total: s.levels[props.weaponSet],
  }
})

/** compétence d'un arbre : ses lignes propres (prérequis seulement s'il y en a) ; aucune pour celle des objets */
const treeRows = computed(() => {
  const s = props.skill
  if (!('base' in s)) return []
  const names = s.requires.map((id) => props.tree!.skills.find((c) => c.id === id)!.name)
  return [
    { label: t('skills.detail.requiredLevel'), value: String(s.requiredLevel) },
    ...(names.length ? [{ label: t('skills.detail.requires'), value: names.join(', ') }] : []),
    { label: t('skills.detail.base'), value: String(s.base) },
  ]
})
</script>

<template>
  <section class="skill-detail panel">
    <button type="button" class="small close" @click="emit('back')">{{ t('skills.detail.close') }}</button>
    <div class="skill-title">
      <img v-if="skillIcon(icon)" class="skill-icon" :src="skillIcon(icon)" :alt="skill.name" draggable="false" />
      <span v-else class="skill-icon no-image">{{ skill.name }}</span>
      <div>
        <h4>{{ skill.name }}</h4>
        <div class="origin muted">{{ origin }}</div>
      </div>
    </div>
    <table class="facts">
      <tr v-if="skill.element">
        <th>{{ t('skills.detail.element') }}</th>
        <td class="damage" :class="skill.element">{{ tItem(`skills.element.${skill.element}`) }}</td>
      </tr>
      <tr v-for="r in treeRows" :key="r.label">
        <th>{{ r.label }}</th>
        <td>{{ r.value }}</td>
      </tr>
      <tr v-for="r in levels" :key="r.label" class="level" :class="{ shown: r.shown }">
        <th>{{ r.label }}</th>
        <td>{{ r.value }}</td>
      </tr>
    </table>
    <div v-if="composition.total" class="composition">
      <h5>{{ composition.title }}</h5>
      <StatSources
        :lines="composition.lines"
        :total="composition.total"
        item-texts
        pickable
        @pick="emit('pick', $event)"
      />
    </div>
  </section>
</template>

<style scoped>
/* comme le détail d'une quête : « Fermer », l'icône agrandie à côté du nom et de l'arbre, puis un tableau de lignes
   sous un filet ; le jeu d'armes affiché distingué comme une quête choisie (fond, filet d'or à gauche) */
.close {
  margin-bottom: 10px;
}
.skill-title {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 10px;
}
.skill-icon {
  width: 64px;
  height: 64px;
  flex: none;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--panel-2);
}
.no-image {
  display: grid;
  place-items: center;
  overflow: hidden;
  font-size: 11px;
  line-height: 1.1;
  text-align: center;
  color: var(--muted);
}
.skill-title h4 {
  margin: 0;
  font-family: Georgia, serif;
  font-size: 16px;
  font-weight: normal;
  color: var(--gold);
}
table.facts {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
}
.facts th,
.facts td {
  padding: 3px 4px;
  text-align: left;
  vertical-align: top;
  border-top: 1px solid var(--border);
}
.facts th {
  width: 55%;
  font-weight: normal;
  color: var(--muted);
}
.facts td {
  font-variant-numeric: tabular-nums;
}
.facts tr.shown {
  background: var(--panel-3);
}
.facts tr.shown > :first-child {
  box-shadow: inset 2px 0 0 var(--gold);
}
/* composition : sous un petit titre or, le bloc de l'infobulle posé dans la colonne (ni flottant ni ombré), à la
   largeur de son texte, aligné à gauche (retour de l'utilisateur, 2026-12-15 : il prenait toute la colonne) ; il
   capte la souris, pour ses noms d'objets cliquables */
h5 {
  margin: 12px 0 4px;
  font-family: Georgia, serif;
  font-size: 12.5px;
  font-weight: normal;
  color: var(--gold);
}
.composition :deep(.sources) {
  position: static;
  width: fit-content;
  margin: 0;
  box-shadow: none;
  pointer-events: auto;
}
</style>
