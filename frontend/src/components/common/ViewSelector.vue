<script setup lang="ts" generic="T extends string | number">
import { formatNumber } from '../../i18n'

/**
 * Choice among a few views, one open at a time: joined buttons, each with its count when the parent has it, over its
 * total if there is one. The open one is gold, its count too. The buttons are a group named by `label`, the open one is
 * pressed (`aria-pressed`).
 */
defineProps<{
  /** name of the choice, for a screen reader; also written above the buttons with `showLabel` */
  label: string
  /** the views, in the order of the buttons; `title`: full name of a view whose label is short */
  options: { value: T; label: string; count?: number; total?: number; title?: string }[]
  showLabel?: boolean
  /** the buttons share the full width of the column */
  wide?: boolean
  /** low buttons, that hold in the line of a title */
  compact?: boolean
  /** the buttons one under the other, for long labels in a narrow place */
  stacked?: boolean
}>()
/** the open view */
const open = defineModel<T>({ required: true })
</script>

<template>
  <div class="view-selector">
    <span v-if="showLabel" class="selector-label" aria-hidden="true">{{ label }}</span>
    <div class="views" :class="{ wide, compact, stacked }" role="group" :aria-label="label">
      <button
        v-for="o in options"
        :key="o.value"
        type="button"
        class="small"
        :class="{ on: open === o.value }"
        :title="o.title"
        :aria-pressed="open === o.value"
        @click="open = o.value"
      >
        {{ o.label }}<template v-if="o.count !== undefined"
          >{{ ' ' }}<span class="count"
            >{{ formatNumber(o.count) }}{{ o.total === undefined ? '' : ` / ${formatNumber(o.total)}` }}</span
          ></template
        >
      </button>
    </div>
  </div>
</template>

<style scoped>
/* the text of the page, also inside a title */
.view-selector {
  display: grid;
  gap: 2px;
  font-family: var(--body);
  font-weight: 400;
  letter-spacing: normal;
  color: var(--text);
}
.selector-label {
  font-size: 12px;
  color: var(--muted);
}
.views {
  display: inline-flex;
}
/* joined buttons: each one covers the edge of the previous one */
.views button {
  height: 31px;
  margin-left: -1px;
  white-space: nowrap;
}
.views button:first-child {
  margin-left: 0;
}
/* above its neighbours: its gold edge shows on both sides, like the outline of the focus */
.views button:is(.on, :hover, :focus-visible) {
  position: relative;
  z-index: 1;
}
.views button.on {
  background: var(--chosen-bg);
  border-color: var(--gold);
  color: var(--gold-pale);
}
.count {
  color: var(--muted);
}
.on .count {
  color: var(--gold);
}
.views.wide {
  display: flex;
}
.wide button {
  flex: 1;
  padding-left: 4px;
  padding-right: 4px;
}
.compact button {
  height: 20px;
  padding: 0 8px;
  font-size: 11px;
}
.views.stacked {
  display: grid;
}
.stacked button {
  margin: -1px 0 0;
}
.stacked button:first-child {
  margin-top: 0;
}
</style>
