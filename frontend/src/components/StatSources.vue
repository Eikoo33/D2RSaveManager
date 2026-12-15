<script setup lang="ts">
import { computed } from 'vue'
import type { DamageLine, DamageSourceLine, SourceLine } from '../api'
import { formatNumber, t, tItem } from '../i18n'
import { useSourceTone } from '../charmTones'

/**
 * Infobulle du détail d'une valeur avec objets : une ligne par source, dans l'ordre reçu (libellé puis part signée ;
 * la base sans signe), puis le total, égal à la valeur. Les noms d'objets et de sets arrivent dans la langue des
 * objets. Pour des dégâts, deux colonnes de parts, le minimum et le maximum, sous leur en-tête ; avec `damage`, une
 * section par type : son titre (nom, avec la durée du poison, puis minimum et maximum dans leurs colonnes, dans la
 * couleur du type), les sources du seul physique (classe `sub` : libellé en retrait, estompé), puis le total de tous.
 * Ses libellés sont dans la langue de l'interface, ou dans celle des objets avec `itemTexts` (onglet Compétences).
 * Avec `pickable` (colonne de droite de l'onglet Compétences), le nom d'un objet est un bouton en lien qui émet `pick`
 * avec son identifiant ; une ligne sans objet (base, set complet) reste du texte. La ligne entière d'un charme prend
 * sa couleur (`useSourceTone` : charme, Torche de l'Enfer, Annihilus), d'après les objets fournis par la fiche.
 */
const props = withDefaults(
  defineProps<{
    lines?: (SourceLine | DamageSourceLine)[]
    /** dégâts du mercenaire, par type : remplacent `lines` */
    damage?: DamageLine[]
    /** valeur, ou minimum et maximum de dégâts */
    total: number | { min: number; max: number }
    /** statistique en pour cent : chaque part et le total suivis de « % » */
    percent?: boolean
    /** défense ou dégâts : la ligne `percent` est la défense ou les dégâts améliorés, pas un pourcentage du maximum */
    enhanced?: 'defense' | 'damage'
    /** libellés dans la langue des objets (`tItem`) au lieu de celle de l'interface */
    itemTexts?: boolean
    /** noms d'objets cliquables : `pick` demande à montrer l'objet */
    pickable?: boolean
  }>(),
  { lines: () => [] },
)
/** objet d'une ligne à montrer (son `ItemRecord.id`) */
const emit = defineEmits<{ pick: [itemId: string] }>()

/** texte d'un libellé, dans la langue choisie par `itemTexts` */
const tr: typeof t = (key, params) => (props.itemTexts ? tItem : t)(key, params)

/** section d'un type de dégâts : son titre ; seul le physique détaille ses sources */
const section = (d: DamageLine) => ({ head: d, lines: d.kind === 'physical' ? d.sources : [] })
/** sections du détail : une par type de dégâts ; sinon une seule, sans titre */
const sections = computed(() => props.damage?.map(section) ?? [{ head: null, lines: props.lines }])
/** titre d'un type de dégâts : son nom, avec la durée du poison */
const heading = (d: DamageLine) =>
  d.seconds === null
    ? tr(`stats.damage.${d.kind}`)
    : tr('stats.damage.poisonLength', { seconds: formatNumber(d.seconds) })

/** deux colonnes de parts (minimum, maximum) pour des dégâts */
const ranged = computed(() => typeof props.total !== 'number')
const show = (n: number) => (props.percent ? tr('stats.percent', { n: formatNumber(n) }) : formatNumber(n))
const label = (l: SourceLine | DamageSourceLine) =>
  l.kind === 'percent' && props.enhanced
    ? tr(`stats.source.enhanced.${props.enhanced}`)
    : tr(`stats.source.${l.kind}`, { name: l.name, pieces: l.pieces })
/** parts d'une ligne : sa valeur, ou son minimum et son maximum */
const parts = (l: SourceLine | DamageSourceLine) => ('value' in l ? [l.value] : [l.min, l.max])
const totals = computed(() => (typeof props.total === 'number' ? [props.total] : [props.total.min, props.total.max]))
/** part signée ; la base, point de départ, sans signe */
const signed = (l: SourceLine | DamageSourceLine, n: number) => (l.kind !== 'base' && n > 0 ? '+' : '') + show(n)
/** objet d'une ligne cliquable ; null hors de `pickable` ou sans objet */
const pickId = (l: SourceLine | DamageSourceLine) => (props.pickable ? (l as SourceLine).itemId : null)
/** bonus d'un set : le bonus propre d'un objet en vert de set, celui d'un set complet en or du jeu (ÿc4) */
const set = (l: SourceLine | DamageSourceLine) => ({
  'q-set': l.kind === 'ownSetBonus',
  'q-set-bonus': l.kind === 'setBonus',
})
/** couleur d'une source charme ; une part de dégâts n'a pas d'objet */
const sourceTone = useSourceTone()
const tone = (l: SourceLine | DamageSourceLine) => sourceTone((l as SourceLine).itemId)
</script>

<template>
  <div class="sources" role="tooltip">
    <table>
      <thead v-if="ranged">
        <tr>
          <th />
          <th>{{ tr('stats.source.min') }}</th>
          <th>{{ tr('stats.source.max') }}</th>
        </tr>
      </thead>
      <tbody>
        <template v-for="(s, k) in sections" :key="k">
          <tr v-if="s.head" class="section">
            <th>{{ heading(s.head) }}</th>
            <td v-for="(n, j) in [s.head.min, s.head.max]" :key="j" class="damage" :class="s.head.kind">
              {{ formatNumber(n) }}
            </td>
          </tr>
          <tr v-for="(l, i) in s.lines" :key="i" :class="[set(l), tone(l), { sub: s.head }]">
            <th>
              <button v-if="pickId(l)" type="button" class="link" @click="emit('pick', pickId(l)!)">
                {{ label(l) }}
              </button>
              <template v-else>{{ label(l) }}</template>
            </th>
            <td v-for="(n, j) in parts(l)" :key="j">{{ signed(l, n) }}</td>
          </tr>
        </template>
        <tr class="total">
          <th>{{ tr('stats.source.total') }}</th>
          <td v-for="(n, j) in totals" :key="j">{{ show(n) }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
/* bloc flottant sous la valeur, aligné sur son bord droit ; il ne capte pas la souris, pour ne pas masquer les
   valeurs voisines, et ne prend pas la couleur de la valeur (bleu, rouge) */
.sources {
  position: absolute;
  top: 100%;
  right: 0;
  z-index: 20;
  margin-top: 2px;
  padding: 6px 10px;
  background: rgba(8, 7, 6, 0.96);
  border: 1px solid var(--border-strong);
  border-radius: 8px;
  box-shadow: var(--shadow);
  pointer-events: none;
  color: var(--text);
}
table {
  border-collapse: collapse;
  font-size: 12.5px;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
th,
td {
  padding: 1px 0;
  font-weight: normal;
}
th {
  padding-right: 16px;
  text-align: left;
}
td {
  text-align: right;
}
/* dégâts : en-tête des colonnes du minimum et du maximum, écartées l'une de l'autre */
thead th {
  padding-right: 0;
  font-size: 11px;
  color: var(--muted);
  text-align: right;
}
td + td,
thead th + th + th {
  padding-left: 12px;
}
/* dégâts : titre de chaque type en demi-gras ; les sources du physique en retrait sous lui, libellé estompé (un
   bonus de set garde sa couleur, vert ou or) */
.section > th {
  font-weight: 600;
}
.sub > th {
  padding-left: 14px;
}
.sub:not(.q-set, .q-set-bonus) > th {
  color: var(--muted);
}
/* total : sous un filet, en gras */
.total > * {
  padding-top: 3px;
  border-top: 1px solid var(--border);
  font-weight: 600;
}
</style>
