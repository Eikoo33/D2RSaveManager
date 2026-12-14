<script setup lang="ts">
import { computed, ref } from 'vue'
import type { DamageKind, DamageLine, MercenaryStats, SourceLine, StatBreakdown, StatValues } from '../api'
import { formatNumber, formatRange, t } from '../i18n'
import StatSources from './StatSources.vue'

/**
 * Statistiques d'un porteur (personnage ou mercenaire), dans l'ordre de l'écran du jeu : base (sauvegarde, sans
 * objets) et avec ses objets. Une valeur montée par les objets ressort en bleu, baissée en rouge, comme dans le jeu ;
 * une résistance à son maximum en or. Les résistances, dans leur propre tableau, montrent les trois difficultés côte à
 * côte : « avec objets (base) ». `only` ne montre qu'une des trois parties (un sous-titre du bloc des statistiques de la
 * fiche) ; sans lui, les trois tableaux s'empilent (mercenaire). Seules, les autres statistiques n'ont pas de colonne
 * de base, toujours 0.
 */
const props = withDefaults(
  defineProps<{
    base: StatValues
    equipped: StatValues
    /** points non dépensés, personnage seulement */
    points?: { stat: number; skill: number }
    /** partie seule : statistiques principales, résistances ou autres (vitesses, découvertes, réductions) */
    only?: 'main' | 'resistances' | 'others'
    /** détail par source des valeurs avec objets, montré au survol d'une valeur */
    sources?: StatBreakdown
    /** défense du mercenaire, dans un tableau entre les statistiques principales et les résistances */
    defense?: MercenaryStats['defense']
    /** dégâts du mercenaire, sous sa défense ; aucun pour un personnage */
    damage?: DamageLine[]
  }>(),
  { damage: () => [] },
)

/** valeur survolée, dont le détail est montré */
const hovered = ref<string | null>(null)

/** partie montrée : toutes sans `only` */
const shows = (part: 'main' | 'resistances' | 'others') => !props.only || props.only === part

/** colonnes des résistances, dans l'ordre de leurs valeurs : normal, cauchemar, enfer */
const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const

/** valeur sans et avec objets */
type Values = { base: number; equipped: number }
/** valeur d'une cellule de résistance, avec son détail */
type Cell = Values & { sources: SourceLine[] }
type Row = Values & { key: string; label: string; percent?: boolean; sources: SourceLine[] }
/** résistance : son maximum, montré sous le libellé, et ses valeurs par difficulté (normal, cauchemar, enfer) */
type Resistance = { key: string; label: string; max: number; cells: Cell[] }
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
  return base === null || equipped === null
    ? []
    : [{ key, label: t(`stats.${key}`), base, equipped, sources: props.sources?.[key] ?? [] }]
}
/** points non dépensés : les objets n'y changent rien */
const points = (key: 'statPoints' | 'skillPoints', n: number): Row => ({
  key,
  label: t(`stats.${key}`),
  base: n,
  equipped: n,
  sources: [],
})
const resistance = (key: Element): Resistance => ({
  key,
  label: t(`stats.${key}`),
  max: props.equipped.maxResistances[key],
  cells: DIFFICULTIES.map((_, i) => ({
    base: props.base.resistances[key][i],
    equipped: props.equipped.resistances[key][i],
    sources: props.sources?.resistances[key][i] ?? [],
  })),
})
/** vitesses, découvertes et réductions : une ligne nulle avec et sans objets est cachée */
const bonus = (key: Bonus, percent: boolean): Row[] =>
  props.base[key] || props.equipped[key]
    ? [
        {
          key,
          label: t(`stats.${key}`),
          base: props.base[key],
          equipped: props.equipped[key],
          percent,
          sources: props.sources?.[key] ?? [],
        },
      ]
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
/** défense du mercenaire, comme une statistique principale */
const defense = computed((): Row[] =>
  props.defense
    ? [
        {
          key: 'defense',
          label: t('stats.defense'),
          base: props.defense.base,
          equipped: props.defense.withItems,
          sources: props.defense.sources,
        },
      ]
    : [],
)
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

/** dégâts de tous les types additionnés, le poison pour son total sur sa durée */
const damageTotal = computed(() =>
  props.damage.reduce((sum, d) => ({ min: sum.min + d.min, max: sum.max + d.max }), { min: 0, max: 0 }),
)
const damageRange = computed(() => formatRange(damageTotal.value.min, damageTotal.value.max))
/** types élémentaires, dans l'ordre qui départage une égalité (ni les dégâts physiques, ni la magie) */
const ELEMENTS: DamageKind[] = ['fire', 'cold', 'lightning', 'poison']
/** couleur de la ligne des dégâts, comme dans le jeu : celle de la part élémentaire de plus grande moyenne (le poison
 *  pour son total), aucune sans part élémentaire */
const damageColor = computed(() => {
  const parts = props.damage.filter((d) => ELEMENTS.includes(d.kind))
  parts.sort((a, b) => b.min + b.max - (a.min + a.max) || ELEMENTS.indexOf(a.kind) - ELEMENTS.indexOf(b.kind))
  return parts.length ? ['damage', parts[0].kind] : []
})

const show = (r: Row, n: number) => (r.percent ? t('stats.percent', { n: formatNumber(n) }) : formatNumber(n))
const change = (r: Values) => ({ raised: r.equipped > r.base, lowered: r.equipped < r.base })
/** résistance à son maximum (les valeurs reçues sont déjà plafonnées) */
const capped = (r: Resistance, n: number) => ({ capped: n >= r.max })
const maxLabel = (r: Resistance) => t('stats.max', { n: t('stats.percent', { n: formatNumber(r.max) }) })
</script>

<template>
  <table v-if="shows('main')" class="stats">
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
        <td
          class="equipped"
          :class="[change(r), { detailed: r.sources.length }]"
          @mouseenter="hovered = r.key"
          @mouseleave="hovered = null"
        >
          {{ show(r, r.equipped) }}
          <StatSources
            v-if="hovered === r.key && r.sources.length"
            :lines="r.sources"
            :total="r.equipped"
            :percent="r.percent"
          />
        </td>
      </tr>
    </tbody>
  </table>
  <!-- défense et dégâts du mercenaire : mêmes colonnes que les statistiques principales, sans en-tête -->
  <table v-if="defense.length" class="stats combat">
    <tbody>
      <tr v-for="r in defense" :key="r.key">
        <th>{{ r.label }}</th>
        <td class="base">{{ show(r, r.base) }}</td>
        <td
          class="equipped"
          :class="[change(r), { detailed: r.sources.length }]"
          @mouseenter="hovered = r.key"
          @mouseleave="hovered = null"
        >
          {{ show(r, r.equipped) }}
          <StatSources
            v-if="hovered === r.key && r.sources.length"
            :lines="r.sources"
            :total="r.equipped"
            enhanced="defense"
          />
        </td>
      </tr>
      <!-- dégâts : une seule ligne, sans base, la valeur (somme de tous les types) prend les deux colonnes ; son détail
           montre chaque type dans sa couleur, comme dans le jeu -->
      <tr v-if="damage.length">
        <th>{{ t('stats.damage.physical') }}</th>
        <td
          colspan="2"
          class="detailed"
          :class="damageColor"
          @mouseenter="hovered = 'damage'"
          @mouseleave="hovered = null"
        >
          {{ damageRange }}
          <StatSources v-if="hovered === 'damage'" :damage="damage" :total="damageTotal" enhanced="damage" />
        </td>
      </tr>
    </tbody>
  </table>
  <!-- résistances : une colonne par difficulté, chaque cellule « avec objets (base) » -->
  <table v-if="shows('resistances')" class="resistances">
    <thead>
      <tr>
        <th />
        <th v-for="d in DIFFICULTIES" :key="d">{{ t(`stats.${d}`) }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="r in resistances" :key="r.key">
        <th>
          <span class="label">{{ r.label }}</span>
          <span class="max faint">{{ maxLabel(r) }}</span>
        </th>
        <td
          v-for="(c, i) in r.cells"
          :key="i"
          :class="{ detailed: c.sources.length }"
          @mouseenter="hovered = `${r.key}.${i}`"
          @mouseleave="hovered = null"
        >
          <span class="equipped" :class="[change(c), capped(r, c.equipped)]">{{ formatNumber(c.equipped) }}</span
          >{{ ' ' }}<span class="base">({{ formatNumber(c.base) }})</span>
          <StatSources v-if="hovered === `${r.key}.${i}` && c.sources.length" :lines="c.sources" :total="c.equipped" />
        </td>
      </tr>
    </tbody>
  </table>
  <!-- autres statistiques : seules (colonne du personnage), leur base, toujours 0, n'est pas montrée et elles ont leur
       propre titre de colonne, ou un tiret si aucune n'a de valeur ; empilées (mercenaire), elles gardent leur base -->
  <table v-if="shows('others') && bonuses.length" class="stats">
    <thead v-if="only">
      <tr>
        <th />
        <th>{{ t('stats.equipped') }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="r in bonuses" :key="r.key">
        <th>{{ r.label }}</th>
        <td v-if="!only" class="base">{{ show(r, r.base) }}</td>
        <td
          class="equipped"
          :class="[change(r), { detailed: r.sources.length }]"
          @mouseenter="hovered = r.key"
          @mouseleave="hovered = null"
        >
          {{ show(r, r.equipped) }}
          <StatSources
            v-if="hovered === r.key && r.sources.length"
            :lines="r.sources"
            :total="r.equipped"
            :percent="r.percent"
          />
        </td>
      </tr>
    </tbody>
  </table>
  <p v-else-if="only === 'others'" class="none faint">—</p>
</template>

<style scoped>
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
  font-variant-numeric: tabular-nums;
}
/* largeurs fixes : les colonnes « Base » et « Avec objets » s'alignent d'un tableau de statistiques à l'autre */
.stats {
  table-layout: fixed;
}
.stats tr > :not(:first-child) {
  width: 24%;
}
.resistances {
  margin: 6px 0;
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
/* colonne étroite (230 px au moins) : maximum sous le libellé, base entre parenthèses plus petite, marges de 2 px */
.resistances tbody th {
  line-height: 1.2;
}
.resistances .max {
  display: block;
  font-size: 11px;
}
.resistances th,
.resistances td {
  padding: 2px;
}
.resistances td .base {
  font-size: 11px;
}
.none {
  margin: 2px 4px;
}
.base {
  color: var(--muted);
}
/* valeur montée par les objets : bleu, comme les statistiques augmentées de l'écran du jeu ; baissée : rouge */
.raised {
  color: var(--blue);
}
.lowered {
  color: var(--red);
}
/* valeur dont le détail par source s'ouvre au survol */
.detailed {
  position: relative;
  cursor: help;
}
/* résistance à son maximum : or, prime sur le bleu */
.capped {
  color: var(--gold);
  font-weight: 600;
}
</style>
