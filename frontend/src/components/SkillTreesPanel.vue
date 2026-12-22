<script setup lang="ts">
import { computed, ref } from 'vue'
import type { ItemSkillLine, SkillCell, SkillTree, SkillTrees } from '../api'
import { t, tItem } from '../i18n'
import { skillIcon } from '../skillIcons'
import { skillKey } from '../skillKeys'
import StatSources from './StatSources.vue'

/**
 * Skills tab of the sheet: the three trees of the class side by side (wrapping when the tab is narrow), each in its
 * grid of 6 rows × 3 columns as in the game, an arrow from each prerequisite to the skill, the choice of the weapon set
 * above their right edge; under each skill its level for the weapon set shown (nothing at 0, in blue when the items
 * raise it, in a dashed square when it comes from the items only), its composition on hover or focus (`StatSources`,
 * like the statistics). Under the trees, in a frame like theirs, the skills given by the items outside the class that
 * have a level for the weapon set shown (the frame disappears when none has one), each as in a tree with its name
 * below; an aura given by an item is there too, at its level, with the mention "Aura" under its name. The texts of the
 * tab follow the language of the items (`tItem`, compositions included), except the choice of the weapon set and the
 * mention "Aura", which follow the interface. The icon of a skill is a button: it chooses the skill, detailed in the
 * right column of the sheet (`SkillDetails`). The choice is a key (`skillKey`): a skill and the aura of the same id are
 * chosen separately.
 */
const props = defineProps<{ skills: SkillTrees; selectedId?: string | null }>()
/** key of the chosen skill; null when the one already chosen is chosen again */
const emit = defineEmits<{ select: [key: string | null] }>()
const choose = (key: string) => emit('select', key === props.selectedId ? null : key)
/** weapon set shown (0 = I, 1 = II), shared with the other tabs of the sheet */
const weaponSet = defineModel<number>('weaponSet', { required: true })

/**
 * grid of a tree, in pixels: columns of 64, rows of 84, icon of 40 at 4 from the top of its cell. A cell takes 58 px
 * (icon, gap of 2, level square of 16): the 26 left let the arrow to the next row show (user feedback, 2026-12-15: 72
 * too tight, 96 too stretched)
 */
const COLUMN = 64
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

/** level hovered or focused (key of its skill): its composition is shown */
const shown = ref<string | null>(null)
const hide = () => (shown.value = null)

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
        <button
          v-for="(label, i) in ['I', 'II']"
          :key="label"
          type="button"
          class="ghost small"
          :class="{ on: weaponSet === i }"
          :title="t('layout.weaponSet', { n: label })"
          @click="weaponSet = i"
        >
          {{ label }}
        </button>
      </div>
      <div class="trees">
        <section v-for="(tree, k) in skills.trees" :key="k" class="tree panel">
          <h4 class="panel-title">{{ tree.name }}</h4>
          <div class="grid" :style="{ width: `${WIDTH}px`, height: `${HEIGHT}px`, '--row': `${ROW}px` }">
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
              <span
                v-if="level(s)"
                class="level"
                :class="{ raised: raised(s), 'anchor-left': s.column === 1, 'anchor-right': s.column === 3 }"
                tabindex="0"
                @mouseenter="shown = `${k}-${s.id}`"
                @focus="shown = `${k}-${s.id}`"
                @mouseleave="hide"
                @blur="hide"
              >
                {{ level(s) }}
                <StatSources
                  v-if="shown === `${k}-${s.id}`"
                  :lines="s.sources[weaponSet]"
                  :total="level(s)"
                  item-texts
                />
              </span>
            </div>
          </div>
        </section>
      </div>
      <!-- skills given by the items outside the class, for the weapon set shown: a frame like a tree, each one as in
           a tree (icon, level square), its name written below since no tree helps to recognise it; for an aura of an item, the
           mention "Aura" under its name -->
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
            <span
              class="level raised"
              tabindex="0"
              @mouseenter="shown = skillKey(s)"
              @focus="shown = skillKey(s)"
              @mouseleave="hide"
              @blur="hide"
            >
              {{ level(s) }}
              <StatSources
                v-if="shown === skillKey(s)"
                :lines="s.sources[weaponSet]"
                :total="level(s)"
                item-texts
              />
            </span>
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
/* block of the choice of the weapon set and of the trees, as wide as the trees (user feedback, 2026-12-15: the choice,
   at the right edge of the tab, was far from the trees). A block whose trees wrap would take the whole width of the
   tab: its width is limited to the one of the trees that fit on a line (tree of 218 px: grid of 192, padding and frame
   of the panel; gap of 16) */
.trees-block {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: fit-content;
}
@container skill-trees (width < 686px) {
  .trees-block {
    max-width: 452px;
  }
}
@container skill-trees (width < 452px) {
  .trees-block {
    max-width: 218px;
  }
}
/* choice of the weapon set, as on the doll of the Character tab, aligned on the right above the trees */
.swap {
  display: flex;
  justify-content: flex-end;
  gap: 4px;
}
.swap button {
  padding: 1px 8px;
  font-size: 11px;
}
.swap button.on {
  border-color: var(--gold-dim);
  color: var(--gold);
}
/* three trees of fixed width (the grid of the game), side by side, wrapping when the tab is narrow */
.trees {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 16px;
}
/* width of the grid (a longer title wraps): the one the limit of the block relies on */
.tree {
  flex: none;
  width: min-content;
}
.tree .panel-title {
  text-align: center;
}
/* grid of 6 rows × 3 columns; the arrows under it, in an SVG of the size of the grid: each line starts from the centre
   of the icon of the prerequisite, hidden by it (opaque), and stops at the edge of the icon of the skill */
.grid {
  position: relative;
  display: grid;
  grid-template-columns: repeat(3, 64px);
  grid-template-rows: repeat(6, var(--row)); /* row height given by ROW */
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
/* cell of a skill: its icon at 4 px from the top, its level below */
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
/* level: text colour, blue when the items raise it (like the statistics); composition on hover */
.level {
  position: relative;
  font-size: 13px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: var(--text);
  cursor: help;
}
.raised {
  color: var(--blue);
}
/* level in a tree (user decision, 2026-12-15): small square in the colours of the interface, opaque, framed in dim
   gold, the number centred (blue when the items raise it); painted over the arrows, which pass behind it */
.skill .level {
  display: grid;
  place-items: center;
  min-width: 16px;
  height: 16px;
  padding: 0;
  border: 1px solid var(--gold-dim);
  background: var(--panel-3);
  font-size: 11px;
  line-height: 1;
}
.from-items .level {
  border-style: dashed;
}
/* composition centred under the level; anchored on the left in the first column, on the right in the last one, to stay
   in the tab (its column scrolls, it would cut what goes beyond it) */
.level :deep(.sources) {
  right: auto;
  left: 50%;
  transform: translateX(-50%);
}
.level.anchor-left :deep(.sources) {
  left: 0;
  transform: none;
}
.level.anchor-right :deep(.sources) {
  left: auto;
  right: 0;
  transform: none;
}
/* skills of the items outside the class: a frame like a tree, as wide as the block of the trees, its cells of the size
   of those of a tree in rows of 10, 6 or 3 (the width of one, two or three rows of trees). The composition is anchored
   on the left in the first cell of a row, on the right in the last one, as in a tree */
.item-skills .panel-title {
  text-align: center;
}
.cells {
  display: grid;
  grid-template-columns: repeat(10, 64px);
  row-gap: 8px;
}
@container skill-trees (width >= 686px) {
  .item-skill:nth-child(10n + 1) .level :deep(.sources) {
    left: 0;
    transform: none;
  }
  .item-skill:nth-child(10n) .level :deep(.sources) {
    left: auto;
    right: 0;
    transform: none;
  }
}
@container skill-trees (452px <= width < 686px) {
  .cells {
    grid-template-columns: repeat(6, 64px);
  }
  .item-skill:nth-child(6n + 1) .level :deep(.sources) {
    left: 0;
    transform: none;
  }
  .item-skill:nth-child(6n) .level :deep(.sources) {
    left: auto;
    right: 0;
    transform: none;
  }
}
@container skill-trees (width < 452px) {
  .cells {
    grid-template-columns: repeat(3, 64px);
  }
  .item-skill:nth-child(3n + 1) .level :deep(.sources) {
    left: 0;
    transform: none;
  }
  .item-skill:nth-child(3n) .level :deep(.sources) {
    left: auto;
    right: 0;
    transform: none;
  }
}
/* name under the level square, small, as wide as the cell */
.item-skill .name {
  max-width: 64px;
  font-size: 10px;
  line-height: 1.15;
  text-align: center;
  color: var(--muted);
  overflow-wrap: anywhere;
}
.item-skill.selected .name {
  color: var(--gold);
}
/* mention "Aura" of an aura of an item, under its name: smaller, faded, in small capitals */
.item-skill .aura {
  font-size: 9px;
  line-height: 1.1;
  font-variant: small-caps;
}
</style>
