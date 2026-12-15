<script setup lang="ts">
import { computed } from 'vue'
import type { SkillBonus, SkillTrees } from '../api'
import { t, tItem, type Key } from '../i18n'
import { useSourceTone } from '../charmTones'

/**
 * colonne de droite de l'onglet Compétences sans compétence choisie : le résumé, comme celui des quêtes. Les points
 * investis par arbre puis leur total, enfin les bonus de compétences des objets du jeu d'armes affiché, chacun avec sa
 * source (objet, bonus de set), nommée comme les lignes du détail d'une statistique. Les libellés du site (invitation à
 * choisir une compétence, titres des panneaux, total, ligne sans bonus) suivent la langue de l'interface (`t`) ; ce qui
 * vient du jeu (arbres, textes des bonus, classes, sources) celle des objets (`tItem`). Le nom d'un objet source est
 * cliquable : `pick` demande à montrer l'objet dans la fiche ; un set complet reste du texte. La ligne entière d'un
 * bonus de set prend la couleur du jeu (bonus propre d'un objet en vert de set, set complet en or), celle d'un bonus
 * venu d'un charme sa couleur (`useSourceTone`, comme dans le détail d'une statistique).
 */
const props = defineProps<{ skills: SkillTrees; weaponSet: number; classId: number }>()
/** objet à montrer (son `ItemRecord.id`) */
const emit = defineEmits<{ pick: [itemId: string] }>()

const SETS = ['I', 'II']
/** clé du nom de chaque classe, dans l'ordre des identifiants de classe du jeu */
const CLASSES = ['amazon', 'sorceress', 'necromancer', 'paladin', 'barbarian', 'druid', 'assassin', 'warlock']

/** points investis dans chaque arbre */
const trees = computed(() =>
  props.skills.trees.map((tree) => ({ name: tree.name, points: tree.skills.reduce((n, s) => n + s.base, 0) })),
)
const total = computed(() => trees.value.reduce((n, tree) => n + tree.points, 0))
const bonuses = computed(() => props.skills.bonuses[props.weaponSet])

/** texte d'un bonus selon sa sorte ; des compétences de classe nomment la classe quand elle est connue */
const bonusText = (b: SkillBonus) => {
  if (b.kind !== 'classSkills') return tItem(`skills.bonus.${b.kind}`, { value: b.value, target: b.target })
  const cls = CLASSES[props.classId]
  return cls
    ? tItem('skills.bonus.classSkills', { value: b.value, cls: tItem(`skills.class.${cls}` as Key) })
    : tItem('skills.bonus.anyClassSkills', { value: b.value })
}
/** source d'un bonus, avec les libellés du détail d'une statistique */
const sourceText = (b: SkillBonus) => tItem(`stats.source.${b.source}`, { name: b.name, pieces: b.pieces })
/** bonus d'un set : le bonus propre d'un objet en vert de set, celui d'un set complet en or du jeu (ÿc4) */
const set = (b: SkillBonus) => ({ 'q-set': b.source === 'ownSetBonus', 'q-set-bonus': b.source === 'setBonus' })
/** couleur d'un bonus venu d'un charme */
const tone = useSourceTone()
</script>

<template>
  <div class="summary">
    <p class="hint faint">{{ t('skills.detail.pick') }}</p>
    <section class="points panel">
      <h4 class="panel-title">{{ t('skills.summary.points') }}</h4>
      <table class="points">
        <tbody>
          <tr v-for="(tree, i) in trees" :key="i">
            <th>{{ tree.name }}</th>
            <td>{{ tree.points }}</td>
          </tr>
          <tr class="total">
            <th>{{ t('skills.summary.total') }}</th>
            <td>{{ total }}</td>
          </tr>
        </tbody>
      </table>
    </section>
    <section class="bonuses panel">
      <h4 class="panel-title">{{ t('skills.summary.bonuses', { set: SETS[weaponSet] }) }}</h4>
      <table v-if="bonuses.length" class="bonuses">
        <tbody>
          <tr v-for="(b, i) in bonuses" :key="i" :class="[set(b), tone(b.itemId)]">
            <th>{{ bonusText(b) }}</th>
            <td>
              <button v-if="b.itemId" type="button" class="link" @click="emit('pick', b.itemId)">
                {{ sourceText(b) }}
              </button>
              <template v-else>{{ sourceText(b) }}</template>
            </td>
          </tr>
        </tbody>
      </table>
      <p v-else class="none muted">{{ t('skills.summary.noBonus') }}</p>
    </section>
  </div>
</template>

<style scoped>
/* comme le résumé des quêtes : des panneaux encadrés l'un sous l'autre, chacun sous son titre de panneau */
.summary {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.hint,
.none {
  margin: 2px 0;
  font-size: 12.5px;
}
/* lignes sous un filet, comme le détail d'une quête ; les points alignés à droite, le total en gras */
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
}
th,
td {
  padding: 3px 4px;
  text-align: left;
  vertical-align: top;
  border-top: 1px solid var(--border);
  font-weight: normal;
}
.points td {
  text-align: right;
  font-variant-numeric: tabular-nums;
}
.total > * {
  font-weight: 600;
}
/* bonus : le bonus au texte, sa source estompée ; un bonus propre de set en vert de set, celui d'un set complet en or
   du jeu, celui d'un charme dans sa couleur (ligne entière), comme dans le détail */
.bonuses td {
  color: var(--muted);
}
.bonuses .q-set > *,
.bonuses .q-set-bonus > *,
.bonuses [class*='tone-'] > * {
  color: inherit;
}
</style>
