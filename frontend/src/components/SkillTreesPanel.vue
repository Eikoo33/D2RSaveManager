<script setup lang="ts">
import { computed } from 'vue'
import type { ItemSkillLine, SkillCell, SkillTree, SkillTrees } from '../api'
import { t, tItem } from '../i18n'
import { skillIcon } from '../skillIcons'
import { skillKey } from '../skillKeys'
import { weaponSetOptions } from '../weaponSets'
import ViewSelector from './ViewSelector.vue'

/**
 * Skills tab of the sheet: the three trees of the class side by side (wrapping when the tab is too narrow), each in its
 * grid of 6 rows × 3 columns as in the game, an arrow from each prerequisite to the skill, the choice of the weapon set
 * above their right edge; under each icon the name of the skill, on its corner its level for the weapon set shown
 * (nothing at 0, in blue when the items raise it, in a dashed square when it comes from the items only). Under the
 * trees, in a frame like theirs, the skills given by the items outside the class that have a level for the weapon set
 * shown (the frame disappears when none has one), each as in a tree; an aura given by an item is there too, at its
 * level, with the mention "Aura" under its name. The texts of the tab follow the language of the items (`tItem`),
 * except the choice of the weapon set and the mention "Aura", which follow the interface. The icon of a skill is a
 * button: it chooses the skill, detailed at the side with the composition of its level (`SkillDetails`). The choice is
 * a key (`skillKey`): a skill and the aura of the same id are chosen separately.
 */
const props = defineProps<{ skills: SkillTrees; selectedId?: string | null }>()
/** key of the chosen skill; null when the one already chosen is chosen again */
const emit = defineEmits<{ select: [key: string | null] }>()
const choose = (key: string) => emit('select', key === props.selectedId ? null : key)
/** weapon set shown (0 = I, 1 = II), shared with the other tabs of the sheet */
const weaponSet = defineModel<number>('weaponSet', { required: true })

/**
 * grid of a tree, in pixels: columns of 60, so that the three trees hold beside the summary; rows of 84; icon of 40 at
 * 4 from the top of its cell. The name below takes one to three lines of 11.5: the rest of the row lets the arrow to the
 * next row show
 */
const COLUMN = 60
const ROW = 84
const ICON = 40
const ICON_TOP = 4
const WIDTH = 3 * COLUMN
const HEIGHT = 6 * ROW

/** centre of an icon: the one of its column, at mid-height of the icon of its row */
const centerX = (column: number) => (column - 0.5) * COLUMN
const centerY = (row: number) => (row - 1) * ROW + ICON_TOP + ICON / 2

/**
 * arrows of a tree: from the centre of the icon of each prerequisite (the line passes under the icons, it seems to come
 * out of them) to the edge of the icon of the skill, where the segment between the two centres enters its square: its
 * head stays visible. The segment is pulled back towards the centre of arrival by the ratio half-side / largest gap. An
 * arrow to a skill without a point spent is greyed (`inactive`, line and head), even if the items give it a level: its
 * colour does not depend on the weapon set shown. A prerequisite missing from the tree gives no arrow
 */
const arrows = (tree: SkillTree) =>
  tree.skills.flatMap((s) =>
    s.requires.flatMap((id) => {
      const from = tree.skills.find((p) => p.id === id)
      if (!from) return []
      const [x1, y1, x2, y2] = [centerX(from.column), centerY(from.row), centerX(s.column), centerY(s.row)]
      const ratio = ICON / 2 / Math.max(Math.abs(x1 - x2), Math.abs(y1 - y2))
      const inactive = !s.base
      return [{ key: `${id}-${s.id}`, x1, y1, x2: x2 + (x1 - x2) * ratio, y2: y2 + (y1 - y2) * ratio, inactive }]
    }),
  )

/**
 * level of the weapon set shown, true if the items raise it above the points spent, and true if it comes from the items
 * only (no point spent)
 */
const level = (s: SkillCell | ItemSkillLine) => s.levels[weaponSet.value]
const raised = (s: SkillCell) => level(s) > s.base
const fromItems = (s: SkillCell) => !s.base && raised(s)

/**
 * skills of the items outside the class that are shown: those that have a level for the weapon set shown (user request,
 * 2026-12-15: a skill given by an item of the other set does not appear). Their level comes from the items only: each
 * one is shown like a skill of a tree whose level comes from the items only
 */
const itemSkills = computed(() => props.skills.itemSkills.filter((s) => level(s)))
</script>

<template>
  <div class="skill-trees">
    <!-- the choice of the weapon set and the trees in a block as wide as the trees: the choice stays above the right
         edge of the trees of the first line, whatever the width of the tab -->
    <div class="trees-block">
      <div class="swap">
        <ViewSelector
          v-model="weaponSet"
          :label="t('layout.weaponSets')"
          show-label
          :options="weaponSetOptions()"
        />
      </div>
      <div class="trees">
        <section v-for="(tree, k) in skills.trees" :key="k" class="tree panel">
          <h4 class="panel-title">{{ tree.name }}</h4>
          <div
            class="grid"
            :style="{
              width: `${WIDTH}px`,
              height: `${HEIGHT}px`,
              '--column': `${COLUMN}px`,
              '--row': `${ROW}px`,
            }"
          >
            <!-- the arrows first: the cells of the skills, positioned, are painted over them -->
            <svg class="arrows" :width="WIDTH" :height="HEIGHT" aria-hidden="true">
              <defs>
                <!-- arrow heads, normal and greyed, one pair per tree (identifiers unique in the page) -->
                <marker
                  v-for="suffix in ['', '-inactive']"
                  :id="`skill-arrow-${k}${suffix}`"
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
              <line
                v-for="a in arrows(tree)"
                :key="a.key"
                class="arrow"
                :class="{ inactive: a.inactive }"
                :x1="a.x1"
                :y1="a.y1"
                :x2="a.x2"
                :y2="a.y2"
                :marker-end="`url(#skill-arrow-${k}${a.inactive ? '-inactive' : ''})`"
              />
            </svg>
            <div
              v-for="s in tree.skills"
              :key="s.id"
              class="skill"
              :class="{ unlearned: !level(s), 'from-items': fromItems(s), selected: skillKey(s) === selectedId }"
              :style="{ gridArea: `${s.row} / ${s.column}` }"
            >
              <button
                type="button"
                class="pick"
                :aria-pressed="skillKey(s) === selectedId"
                @click="choose(skillKey(s))"
              >
                <img
                  v-if="skillIcon(s.icon)"
                  class="skill-icon"
                  :src="skillIcon(s.icon)"
                  :alt="s.name"
                  :title="s.name"
                  draggable="false"
                />
                <span v-else class="skill-icon no-image">{{ s.name }}</span>
              </button>
              <span v-if="level(s)" class="level" :class="{ raised: raised(s) }">{{ level(s) }}</span>
              <span class="name">{{ s.name }}</span>
            </div>
          </div>
        </section>
      </div>
      <!-- skills given by the items outside the class, for the weapon set shown: a frame like a tree, each one as in a
           tree; for an aura of an item, the mention "Aura" under its name -->
      <section v-if="itemSkills.length" class="item-skills panel">
        <h4 class="panel-title">{{ tItem('skills.fromItems') }}</h4>
        <div class="cells">
          <div
            v-for="s in itemSkills"
            :key="skillKey(s)"
            class="skill item-skill from-items"
            :class="{ selected: skillKey(s) === selectedId, 'item-aura': s.aura }"
          >
            <button
              type="button"
              class="pick"
              :aria-pressed="skillKey(s) === selectedId"
              @click="choose(skillKey(s))"
            >
              <img
                v-if="skillIcon(s.icon)"
                class="skill-icon"
                :src="skillIcon(s.icon)"
                :alt="s.name"
                :title="s.name"
                draggable="false"
              />
              <span v-else class="skill-icon no-image">{{ s.name }}</span>
            </button>
            <span class="level raised">{{ level(s) }}</span>
            <span class="name">{{ s.name }}</span>
            <span v-if="s.aura" class="aura faint">{{ t('skills.aura') }}</span>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.skill-trees {
  container: skill-trees / inline-size;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
/* block of the choice of the weapon set and of the trees, as wide as the trees: the choice stays near them. A block
   whose trees wrap would take the whole width of the tab: its width is limited to the one of the trees that fit on a
   line (tree of 182 px: grid of 180 and its frame, which two neighbours share) */
.trees-block {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: fit-content;
}
@container skill-trees (width < 544px) {
  .trees-block {
    max-width: 363px;
  }
}
@container skill-trees (width < 363px) {
  .trees-block {
    max-width: 182px;
  }
}
/* choice of the weapon set, as on the doll of the Character tab, aligned on the right above the trees */
.swap {
  display: flex;
  justify-content: flex-end;
}
/* three trees of fixed width (the grid of the game), side by side, wrapping when the tab is too narrow */
.trees {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
}
/* width of the grid (a longer title wraps): the one the limit of the block relies on */
.tree {
  flex: none;
  width: min-content;
  padding-inline: 0;
}
/* a single line between two trees */
.tree + .tree {
  margin-left: -1px;
}
.tree .panel-title {
  text-align: center;
}
/* grid of 6 rows × 3 columns; the arrows under it, in an SVG of the size of the grid: each line starts from the centre
   of the icon of the prerequisite, hidden by it (opaque), and stops at the edge of the icon of the skill */
.grid {
  position: relative;
  display: grid;
  grid-template-columns: repeat(3, var(--column));
  grid-template-rows: repeat(6, var(--row)); /* sizes given by COLUMN and ROW */
}
.arrows {
  position: absolute;
  inset: 0;
  pointer-events: none;
}
.arrow {
  stroke: var(--gold-dim);
  stroke-width: 2;
}
marker path {
  fill: var(--gold-dim);
}
/* arrow to a skill without a level for the weapon set shown: greyed, its head (second marker) too */
.arrow.inactive {
  stroke: var(--faint);
}
marker.inactive path {
  fill: var(--faint);
}
/* cell of a skill: its icon at 4 px from the top, its name below */
.skill {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  padding-top: 4px;
}
/* square icon; without an image, the name written in the same frame */
.skill-icon {
  width: 40px;
  height: 40px;
  flex: none;
  border: 1px solid var(--border);
  background: var(--panel-2);
}
.no-image {
  display: grid;
  place-items: center;
  overflow: hidden;
  font-size: 9px;
  line-height: 1.1;
  text-align: center;
  color: var(--muted);
}
/* clickable icon: a button without frame nor background, the icon being the visual;
   hovered, its frame turns dim gold; chosen (detailed on the right), gold frame and halo, like a chosen quest */
.pick {
  display: flex;
  padding: 0;
  border: 0;
  background: none;
}
.pick:hover:not(:disabled) {
  background: none;
}
.pick:hover .skill-icon {
  border-color: var(--gold-dim);
}
.selected .skill-icon {
  border-color: var(--gold);
  box-shadow: 0 0 0 1px var(--gold);
}
/* skill without a level: faded, as in the game, darkened rather than transparent so that the arrows stay hidden under
   it */
.unlearned .skill-icon {
  filter: grayscale(0.7) brightness(0.45);
}
/* level that comes from the items only, without a point spent (user decision, 2026-12-15): half-faded icon, between the
   normal icon and the one of a skill of level 0, and dashed level square */
.from-items .skill-icon {
  filter: grayscale(0.35) brightness(0.72);
}
/* level: small opaque square on the bottom right corner of the icon, framed in dim gold; a click goes through it to the
   icon */
.level {
  position: absolute;
  top: 30px;
  left: calc(50% + 9px);
  z-index: 1;
  display: grid;
  place-items: center;
  min-width: 18px;
  height: 16px;
  padding: 0 2px;
  border: 1px solid var(--gold-dim);
  background: var(--panel-3);
  color: var(--text);
  font-size: 11px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 1;
  pointer-events: none;
}
/* in blue when the items raise it, like the statistics */
.raised {
  color: var(--blue);
}
.from-items .level {
  border-style: dashed;
}
/* name: small, as wide as the cell; its background hides the arrows that pass behind it */
.name {
  position: relative;
  max-width: 100%;
  background: var(--panel);
  color: var(--text);
  font-size: 10px;
  line-height: 1.15;
  text-align: center;
  overflow-wrap: anywhere;
}
.unlearned .name {
  color: var(--faint);
}
.selected .name {
  color: var(--gold);
}
/* skills of the items outside the class: a frame like a tree, as wide as the block of the trees, its cells of the width
   of those of a tree */
.item-skills {
  padding-inline: 0;
}
.item-skills .panel-title {
  text-align: center;
}
.cells {
  display: grid;
  grid-template-columns: repeat(auto-fill, 60px);
  row-gap: 8px;
}
/* mention "Aura" of an aura of an item, under its name: smaller, faded, in small capitals */
.aura {
  font-size: 9px;
  line-height: 1.1;
  font-variant: small-caps;
}
</style>
