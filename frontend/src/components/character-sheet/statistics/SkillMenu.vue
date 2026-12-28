<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, useTemplateRef } from 'vue'
import type { UsableSkill } from '../../../api'
import { trapFocus } from '../../../focusTrap'
import { formatNumber, t, tItem } from '../../../i18n'
import SkillPicture from './SkillPicture.vue'

/**
 * Menu of the skills that a button can hold, opened under its card; the parent shows and closes it. Pure component: it
 * receives the skills and emits the one chosen.
 * - icons with their level, in groups: Attack and the throws, each tree of the class, then the skills that the items
 *   give outside the class. The chosen one is outlined;
 * - a line at the bottom names the icon under the pointer or with the focus;
 * - the arrows and Tab go from icon to icon, Enter chooses, Escape emits `escape`. The other keys do not reach the
 *   sheet behind.
 * When it opens, it comes whole into view and the chosen skill takes the focus. It keeps the focus, and gives it back
 * to the card when it closes (focusTrap.ts).
 */
const props = defineProps<{
  /** name of the menu, for a screen reader */
  label: string
  options: UsableSkill[]
  /** names of the trees of the class, in their order */
  trees: string[]
  /** skill that the button holds, one of `options` */
  selectedId: number
}>()
const emit = defineEmits<{ choose: [skillId: number]; escape: [] }>()

/** groups that hold a skill; `name`: none for Attack and the throws */
const groups = computed(() =>
  [
    { name: null, skills: props.options.filter((s) => s.level === null) },
    ...props.trees.map((name, i) => ({
      name,
      skills: props.options
        .flatMap((s) => (s.cell?.tree === i + 1 ? [{ ...s, cell: s.cell }] : []))
        .sort((a, b) => a.cell.row - b.cell.row || a.cell.column - b.cell.column),
    })),
    { name: tItem('skills.fromItems'), skills: props.options.filter((s) => s.level !== null && !s.cell) },
  ].filter((group) => group.skills.length),
)

const describe = (s: UsableSkill) =>
  [
    s.name,
    ...(s.level === null ? [] : [t('chars.level', { n: formatNumber(s.level) })]),
    ...(s.aura ? [t('selectedSkills.aura')] : []),
  ].join(' · ')
/** skill named at the bottom: the chosen one until another one is pointed */
const pointed = ref(props.options.find((s) => s.id === props.selectedId)!)

const menu = useTemplateRef('menu')
const icons = () => [...menu.value!.querySelectorAll('button')]
let release: () => void
onMounted(() => {
  release = trapFocus(menu.value!, menu.value!.querySelector<HTMLElement>('.selected')!, false)
  menu.value!.scrollIntoView({ block: 'nearest' })
})
onUnmounted(() => release())

const STEPS: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }
/** Tab goes on to the page, where trapFocus listens to it */
function onKey(e: KeyboardEvent) {
  if (e.key === 'Tab') return
  e.stopPropagation()
  if (e.key === 'Escape') return emit('escape')
  const step = STEPS[e.key]
  if (!step) return
  // an arrow would scroll the sheet
  e.preventDefault()
  const all = icons()
  all.at((all.indexOf(e.target as HTMLButtonElement) + step) % all.length)!.focus()
}
</script>

<template>
  <div ref="menu" class="menu floats" role="menu" tabindex="-1" :aria-label="label" @keydown="onKey">
    <div v-for="group in groups" :key="group.name ?? ''" role="group" :aria-label="group.name ?? undefined">
      <h5 v-if="group.name" class="tree-name">{{ group.name }}</h5>
      <div class="icons">
        <button
          v-for="s in group.skills"
          :key="s.id"
          type="button"
          role="menuitemradio"
          class="pick"
          :class="{ selected: s.id === selectedId }"
          :aria-checked="s.id === selectedId"
          :aria-label="describe(s)"
          @click="emit('choose', s.id)"
          @mouseenter="pointed = s"
          @focus="pointed = s"
        >
          <SkillPicture :icon="s.icon" :name="s.name" />
          <span v-if="s.level !== null" class="level" :class="{ raised: s.level > s.base }">{{
            formatNumber(s.level)
          }}</span>
        </button>
      </div>
    </div>
    <p class="pointed muted" aria-hidden="true">{{ describe(pointed) }}</p>
  </div>
</template>

<style scoped>
/* under its card, over the statistics beside it; never larger than the visible part of the sheet (its container) */
.menu {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  z-index: 30;
  width: 330px;
  max-width: calc(100cqw - 48px);
  max-height: calc(100cqh - 24px);
  overflow-y: auto;
  padding: 10px 12px 0;
}
.tree-name {
  margin: 8px 0 5px;
  font-size: 12px;
  color: var(--gold);
}
.icons {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
/* clickable icon, without frame nor background of its own, like those of the trees */
.pick {
  position: relative;
  padding: 0;
  border: 0;
  background: none;
}
.pick:hover:not(:disabled) {
  background: none;
}
.pick:hover .picture {
  border-color: var(--gold-dim);
}
.selected .picture,
.selected:hover .picture {
  border-color: var(--gold);
  box-shadow: 0 0 0 1px var(--gold);
}
/* level on the corner of the icon */
.level {
  position: absolute;
  right: 1px;
  bottom: 1px;
  padding: 0 3px;
  background: var(--mark-bg);
  font-size: 11px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 1.3;
}
.raised {
  color: var(--blue);
}
/* stays in view when the menu scrolls */
.pointed {
  position: sticky;
  bottom: 0;
  margin: 8px -12px 0;
  padding: 5px 12px 7px;
  background: var(--panel);
  font-size: 12px;
}
</style>
