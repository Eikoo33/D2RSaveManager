<script setup lang="ts">
import { computed } from 'vue'
import type { ItemSkillLine, SkillCell, SkillTrees } from '../../../api'
import { t, tItem } from '../../../i18n'
import { skillIcon } from '../../../skillIcons'
import { skillKey } from '../../../skillKeys'
import SkillArrows from './SkillArrows.vue'
import SkillLevel from './SkillLevel.vue'

/**
 * Skills tab of the sheet: the three trees of the class side by side (wrapping when the tab is too narrow), each in
 * its grid of 6 rows × 3 columns as in the game, an arrow from each prerequisite to the skill; under each icon the
 * name of the skill, on its corner its level for the weapon set shown (nothing at 0, in blue when the items raise it,
 * in a dashed square when it comes from the items only). Under the trees, in a frame like theirs, the skills given by
 * the items outside the class that have a level for the weapon set shown (the frame disappears when none has one),
 * each as in a tree; an aura given by an item is there too, at its level, with the mention "Aura" under its name. The
 * texts of the tab follow the language of the items (`tItem`), except the mention "Aura", which follows the interface.
 * The icon of a skill is a button: it chooses the skill, detailed at the side with the composition of its level
 * (`SkillDetails`). The level shows this composition under the pointer too (`SkillLevel`). The choice is a key
 * (`skillKey`): a skill and the aura of the same id are chosen separately.
 */
const props = defineProps<{
  skills: SkillTrees
  /** weapon set shown (0 = I, 1 = II), chosen in the sheet */
  weaponSet: number
  selectedId?: string | null
}>()
/** key of the chosen skill; null when the one already chosen is chosen again */
const emit = defineEmits<{ select: [key: string | null] }>()
const choose = (key: string) => emit('select', key === props.selectedId ? null : key)

/**
 * level of the weapon set shown, true if the items raise it above the points spent, and true if it comes from the items
 * only (no point spent)
 */
const level = (s: SkillCell | ItemSkillLine) => s.levels[props.weaponSet]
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
    <!-- the skills of the items under the trees do not go past them -->
    <div class="trees-block">
      <div class="trees">
        <section v-for="(tree, k) in skills.trees" :key="k" class="tree panel">
          <h4 class="panel-title">{{ tree.name }}</h4>
          <div class="grid">
            <!-- the arrows first: the cells of the skills, positioned, are painted over them -->
            <SkillArrows :tree="tree" :index="k" />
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
              <SkillLevel
                v-if="level(s)"
                :level="level(s)"
                :lines="s.sources[weaponSet]"
                :raised="raised(s)"
                @choose="choose(skillKey(s))"
              />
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
            <SkillLevel
              :level="level(s)"
              :lines="s.sources[weaponSet]"
              raised
              @choose="choose(skillKey(s))"
            />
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
  flex: 1 0 auto;
  display: flex;
  flex-direction: column;
}
/* block of the trees and of the skills of the items: the whole free width and height of the tab. The trees stop growing
   at columns and rows of about 110 px: further, the arrows would only get longer */
.trees-block {
  flex: 1 0 auto;
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: 1030px;
}
/* three trees of the same width side by side, wrapping when the tab is too narrow: 182 px at least for each one, three
   columns of 60 px and its transparent border. Two neighbours share a border: a column has 1 px less than its tree, which
   goes past it, the last one into the padding. A row of trees is two rows of the grid, the titles then the skills */
.trees {
  flex: 1 0 auto;
  display: grid;
  grid-template-columns: repeat(3, minmax(181px, 1fr));
  grid-auto-rows: auto 1fr;
  padding-right: 1px;
  max-height: 722px;
}
.tree {
  position: relative;
  display: grid;
  grid-row: span 2;
  grid-template-rows: subgrid;
  margin-right: -1px;
  --side: 6px;
  padding-inline: var(--side);
}
/* gold line between two neighbours, over the border they share: from their gold strip, it fades out at the bottom */
.tree + .tree::before {
  content: '';
  position: absolute;
  inset: 0 auto 0 -1px;
  width: 2px;
  background: linear-gradient(var(--gold) 85%, transparent);
}
/* the middle tree is a little lighter than the two others */
.tree:nth-child(2) {
  background-color: color-mix(in srgb, var(--gold) 4.5%, transparent);
}
/* no room for a margin inside the trees */
@container skill-trees (width < 580px) {
  .tree {
    --side: 0px;
  }
}
/* columns under 62 px: the letters of the names are a little closer, so that two long words side by side do not touch */
@container skill-trees (width < 562px) {
  .tree .name {
    letter-spacing: -0.2px;
  }
}
/* the trees wrap: they keep their smallest size, the block the width of those that hold on a line */
@container skill-trees (width < 544px) {
  .trees-block {
    max-width: 363px;
  }
  .trees {
    grid-template-columns: repeat(2, 181px);
    max-height: none;
  }
  /* two trees on a row: the third one starts the next row */
  .tree:nth-child(3)::before {
    content: none;
  }
}
@container skill-trees (width < 363px) {
  .trees-block {
    max-width: 182px;
  }
  .trees {
    grid-template-columns: 181px;
  }
  .tree + .tree::before {
    content: none;
  }
}
/* title on a band as wide as the tree: a light gold gradient on a dark veil, closed by a thin line. It starts under the
   gold strip of the block. The bands of a row have the height of the highest one, their title in the middle */
.tree .panel-title {
  display: grid;
  align-content: center;
  margin: -10px calc(-1 * var(--side)) 10px;
  padding: 9px 4px 8px;
  background:
    linear-gradient(90deg, transparent, color-mix(in srgb, var(--gold) 20%, transparent), transparent),
    color-mix(in srgb, var(--black) 35%, transparent);
  border-bottom: 1px solid var(--gold-dim);
  color: var(--gold-pale);
  text-align: center;
}
/* grid of 6 rows × 3 columns, over the whole tree; the arrows under it */
.grid {
  position: relative;
  display: grid;
  grid-template: repeat(6, minmax(84px, 1fr)) / repeat(3, minmax(0, 1fr));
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
.pick:hover .skill-icon,
.skill:has(> .level:hover) .skill-icon {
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
.from-items :deep(.level) {
  border-style: dashed;
}
/* name: small, on several lines when needed, never against the names of the next columns; a word
   is not cut: the longest ones take their whole column. No background: the one of the block fades, and no arrow passes
   behind a name */
.name {
  position: relative;
  min-width: min-content;
  max-width: calc(100% - 8px);
  color: var(--text);
  font-size: 10px;
  line-height: 1.15;
  text-align: center;
}
.unlearned .name {
  color: var(--faint);
}
.selected .name {
  color: var(--gold);
}
/* skills of the items outside the class: a frame like a tree, as wide as the block of the trees */
.item-skills {
  padding-inline: 0;
}
.item-skills .panel-title {
  text-align: center;
}
.cells {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(60px, 1fr));
  row-gap: 8px;
}
/* mention "Aura" of an aura of an item, under its name: smaller, faded, in small capitals */
.aura {
  font-size: 9px;
  line-height: 1.1;
  font-variant: small-caps;
}
</style>
