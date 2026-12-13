<script setup lang="ts">
import type { SourceLine } from '../api'
import { formatNumber, t } from '../i18n'

/**
 * Infobulle du détail d'une valeur avec objets : une ligne par source, dans l'ordre reçu (libellé puis part signée ;
 * la base sans signe), puis le total, égal à la valeur. Les noms d'objets et de sets arrivent dans la langue des
 * objets.
 */
const props = defineProps<{
  lines: SourceLine[]
  total: number
  /** statistique en pour cent : chaque part et le total suivis de « % » */
  percent?: boolean
}>()

const show = (n: number) => (props.percent ? t('stats.percent', { n: formatNumber(n) }) : formatNumber(n))
const label = (l: SourceLine) => t(`stats.source.${l.kind}`, { name: l.name, pieces: l.pieces })
/** part signée ; la base, point de départ, sans signe */
const value = (l: SourceLine) => (l.kind !== 'base' && l.value > 0 ? '+' : '') + show(l.value)
/** bonus d'un set (propre à un objet ou d'un set complet) : en vert de set */
const set = (l: SourceLine) => ({ 'q-set': l.kind === 'ownSetBonus' || l.kind === 'setBonus' })
</script>

<template>
  <div class="sources" role="tooltip">
    <table>
      <tbody>
        <tr v-for="(l, i) in lines" :key="i" :class="set(l)">
          <th>{{ label(l) }}</th>
          <td>{{ value(l) }}</td>
        </tr>
        <tr class="total">
          <th>{{ t('stats.source.total') }}</th>
          <td>{{ show(total) }}</td>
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
/* total : sous un filet, en gras */
.total > * {
  padding-top: 3px;
  border-top: 1px solid var(--border);
  font-weight: 600;
}
</style>
