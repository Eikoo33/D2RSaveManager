<script setup lang="ts">
import { computed, ref } from 'vue'
import type { StatValues } from '../api'
import { formatNumber, t } from '../i18n'

/**
 * Statistiques d'un porteur (personnage ou mercenaire), dans l'ordre de l'écran du jeu : base (sauvegarde, sans
 * objets) et avec ses objets. Une valeur montée par les objets ressort en bleu, baissée en rouge, comme dans le jeu ;
 * une résistance à son maximum en or. Les résistances suivent la difficulté choisie (enfer par défaut).
 */
const props = defineProps<{
  base: StatValues
  equipped: StatValues
  /** points non dépensés, personnage seulement */
  points?: { stat: number; skill: number }
}>()

const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const
/** difficulté des résistances : 0 normal, 1 cauchemar, 2 enfer */
const difficulty = ref(2)

type Row = { key: string; label: string; base: number; equipped: number; percent?: boolean }
/** résistance : son maximum, montré à côté du libellé */
type Resistance = Row & { max: number }
type Simple = 'strength' | 'dexterity' | 'vitality' | 'energy' | 'stamina' | 'life' | 'mana'
type Bonus =
  | 'attackSpeed'
  | 'castRate'
  | 'hitRecovery'
  | 'runWalk'
  | 'blockRate'
  | 'magicFind'
  | 'goldFind'
  | 'damageReduced'
  | 'damageReducedPercent'
  | 'magicDamageReduced'
type Element = 'fire' | 'cold' | 'lightning' | 'poison'

/** ligne d'une statistique, absente quand elle n'a pas de valeur (mercenaire : ni vitalité, ni énergie…) */
const simple = (key: Simple): Row[] => {
  const base = props.base[key]
  const equipped = props.equipped[key]
  return base === null || equipped === null ? [] : [{ key, label: t(`stats.${key}`), base, equipped }]
}
/** points non dépensés : les objets n'y changent rien */
const points = (key: 'statPoints' | 'skillPoints', n: number): Row => ({
  key,
  label: t(`stats.${key}`),
  base: n,
  equipped: n,
})
const resistance = (key: Element): Resistance => ({
  key,
  label: t(`stats.${key}`),
  max: props.equipped.maxResistances[key],
  base: props.base.resistances[key][difficulty.value],
  equipped: props.equipped.resistances[key][difficulty.value],
  percent: true,
})
/** vitesses, découvertes et réductions : une ligne nulle avec et sans objets est cachée */
const bonus = (key: Bonus, percent: boolean): Row[] =>
  props.base[key] || props.equipped[key]
    ? [{ key, label: t(`stats.${key}`), base: props.base[key], equipped: props.equipped[key], percent }]
    : []

const head = computed(() => [
  ...simple('strength'),
  ...simple('dexterity'),
  ...simple('vitality'),
  ...simple('energy'),
  ...(props.points ? [points('statPoints', props.points.stat), points('skillPoints', props.points.skill)] : []),
  ...simple('stamina'),
  ...simple('life'),
  ...simple('mana'),
])
const resistances = computed(() => (['fire', 'cold', 'lightning', 'poison'] as const).map(resistance))
const bonuses = computed(() => [
  ...bonus('attackSpeed', true),
  ...bonus('castRate', true),
  ...bonus('hitRecovery', true),
  ...bonus('runWalk', true),
  ...bonus('blockRate', true),
  ...bonus('magicFind', true),
  ...bonus('goldFind', true),
  ...bonus('damageReduced', false),
  ...bonus('damageReducedPercent', true),
  ...bonus('magicDamageReduced', false),
])

const show = (r: Row, n: number) => (r.percent ? t('stats.percent', { n: formatNumber(n) }) : formatNumber(n))
const change = (r: Row) => ({ raised: r.equipped > r.base, lowered: r.equipped < r.base })
/** résistance à son maximum (les valeurs reçues sont déjà plafonnées) */
const capped = (r: Resistance, n: number) => ({ capped: n >= r.max })
</script>

<template>
  <table class="stats">
    <thead>
      <tr>
        <th />
        <th>{{ t('stats.base') }}</th>
        <th>{{ t('stats.equipped') }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="r in head" :key="r.key">
        <th>{{ r.label }}</th>
        <td class="base">{{ show(r, r.base) }}</td>
        <td class="equipped" :class="change(r)">{{ show(r, r.equipped) }}</td>
      </tr>
      <tr class="difficulty">
        <th colspan="3">
          <span class="switch" role="group" :aria-label="t('stats.difficulty')">
            <button
              v-for="(d, i) in DIFFICULTIES"
              :key="d"
              type="button"
              class="small"
              :class="{ on: difficulty === i }"
              :aria-pressed="difficulty === i"
              @click="difficulty = i"
            >
              {{ t(`stats.${d}`) }}
            </button>
          </span>
        </th>
      </tr>
      <tr v-for="r in resistances" :key="r.key">
        <th>
          {{ r.label }}{{ ' ' }}<span class="faint">{{ t('stats.max', { n: show(r, r.max) }) }}</span>
        </th>
        <td class="base" :class="capped(r, r.base)">{{ show(r, r.base) }}</td>
        <td class="equipped" :class="[change(r), capped(r, r.equipped)]">
          {{ show(r, r.equipped) }}
        </td>
      </tr>
      <tr v-for="r in bonuses" :key="r.key">
        <th>{{ r.label }}</th>
        <td class="base">{{ show(r, r.base) }}</td>
        <td class="equipped" :class="change(r)">{{ show(r, r.equipped) }}</td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
.stats {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
  font-variant-numeric: tabular-nums;
}
th,
td {
  padding: 2px 4px;
  font-weight: normal;
}
tbody th {
  text-align: left;
}
thead th {
  font-size: 11px;
  color: var(--muted);
  text-align: right;
}
td {
  text-align: right;
  white-space: nowrap;
}
td.base {
  color: var(--muted);
}
/* valeur montée par les objets : bleu, comme les statistiques augmentées de l'écran du jeu ; baissée : rouge */
td.raised {
  color: var(--blue);
}
td.lowered {
  color: var(--red);
}
/* résistance à son maximum : or, prime sur le bleu */
td.capped {
  color: var(--gold);
  font-weight: 600;
}
.difficulty th {
  padding-top: 8px;
}
.switch {
  display: inline-flex;
  gap: 4px;
}
.switch button.on {
  border-color: var(--gold-dim);
  color: var(--gold);
}
</style>
