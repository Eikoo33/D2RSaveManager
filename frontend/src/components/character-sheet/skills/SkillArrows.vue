<script setup lang="ts">
import { onMounted, onUnmounted, ref, useTemplateRef, watch } from 'vue'
import type { SkillTree } from '../../../api'
import { cssZoom } from '../../../draggableCard'

/**
 * Arrows of a skill tree, under its cells: from under the name of each prerequisite to the edge of the icon of the
 * skill. The columns and the rows of the grid follow the free room of the tab, and a name takes one to three lines: the
 * places are measured on the page, again each time the grid changes size or the tree changes.
 */
const props = defineProps<{
  tree: SkillTree
  /** number of the tree on the page: the identifiers of its arrow heads carry it */
  index: number
}>()

/** icon of 40 px, at 4 px from the top of its cell */
const HALF_ICON = 20
const ICON_CENTER = 24
/** space between a name and the arrow that starts under it */
const NAME_GAP = 2
/** height, over the row of the skill, where an arrow to another column turns */
const TURN = 10

/** sizes of a cell and bottom of the name of each skill (by its id), once they are measured */
const cells = ref({ column: 0, row: 0, nameBottoms: new Map<number, number>() })
const svg = useTemplateRef<SVGSVGElement>('svg')

function measure() {
  const el = svg.value!
  const zoom = cssZoom(el)
  const box = el.getBoundingClientRect()
  const names = [...el.parentElement!.querySelectorAll('.name')]
  cells.value = {
    column: box.width / zoom / 3,
    row: box.height / zoom / 6,
    nameBottoms: new Map(
      props.tree.skills.map((s, i) => [s.id, (names[i].getBoundingClientRect().bottom - box.top) / zoom]),
    ),
  }
}

let observer: ResizeObserver
onMounted(() => {
  measure()
  observer = new ResizeObserver(measure)
  observer.observe(svg.value!)
})
onUnmounted(() => observer.disconnect())
watch(() => props.tree, measure, { flush: 'post' })

const centerX = (column: number) => (column - 0.5) * cells.value.column
const centerY = (row: number) => (row - 1) * cells.value.row + ICON_CENTER

/**
 * An arrow stops where its line, aimed at the centre of the icon of the skill, enters the square of that icon: its
 * head stays visible. To another column more than one row lower, it first goes down to just above the row of the
 * skill: a skill between the two is not crossed, nor the one beside the skill. Between two skills of the same row, it
 * goes from icon to icon. An arrow to a skill without a point spent is greyed (`inactive`, line and head), even if the
 * items give it a level: its colour does not depend on the weapon set shown. A prerequisite missing from the tree
 * gives no arrow
 */
const arrows = () =>
  props.tree.skills.flatMap((s) =>
    s.requires.flatMap((id) => {
      const from = props.tree.skills.find((p) => p.id === id)
      if (!from) return []
      const [x1, x2, y2] = [centerX(from.column), centerX(s.column), centerY(s.row)]
      const y1 = from.row === s.row ? y2 : cells.value.nameBottoms.get(id)! + NAME_GAP
      const turns = x1 !== x2 && s.row - from.row > 1
      const turnY = turns ? (s.row - 1) * cells.value.row - TURN : y1
      const ratio = HALF_ICON / Math.max(Math.abs(x1 - x2), Math.abs(turnY - y2))
      const end = [x2 + (x1 - x2) * ratio, y2 + (turnY - y2) * ratio]
      const points = [[x1, y1], ...(turns ? [[x1, turnY]] : []), end].join(' ')
      return [{ key: `${id}-${s.id}`, points, inactive: !s.base }]
    }),
  )
</script>

<template>
  <svg ref="svg" class="arrows" aria-hidden="true">
    <defs>
      <!-- arrow heads, normal and greyed, one pair per tree (identifiers unique in the page) -->
      <marker
        v-for="suffix in ['', '-inactive']"
        :id="`skill-arrow-${index}${suffix}`"
        :key="suffix"
        :class="{ inactive: suffix }"
        viewBox="0 0 8 8"
        refX="8"
        refY="4"
        markerWidth="6"
        markerHeight="6"
        orient="auto"
      >
        <path d="M0,0 L8,4 L0,8 z" />
      </marker>
    </defs>
    <polyline
      v-for="a in arrows()"
      :key="a.key"
      class="arrow"
      :class="{ inactive: a.inactive }"
      :points="a.points"
      :marker-end="`url(#skill-arrow-${index}${a.inactive ? '-inactive' : ''})`"
    />
  </svg>
</template>

<style scoped>
.arrows {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}
.arrow {
  fill: none;
  stroke: var(--gold-dim);
  stroke-width: 2;
}
marker path {
  fill: var(--gold-dim);
}
/* arrow to a skill without a point spent: greyed, its head (second marker) too */
.arrow.inactive {
  stroke: var(--faint);
}
marker.inactive path {
  fill: var(--faint);
}
</style>
