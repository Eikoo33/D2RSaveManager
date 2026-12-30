<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import type { FavouriteList } from '../../../api'
import { itemCount } from '../../../favourites'
import { trapFocus } from '../../../focusTrap'
import { t } from '../../../i18n'
import ButtonIcon from '../ButtonIcon.vue'

/**
 * Menu of the favourite lists, opened under a button (star of an item row, "Add to a list…" of the selection bar); the
 * parent shows and closes it. Pure component: it receives the lists and emits the actions.
 * - a title band, then one line per list with its number of items;
 * - with `checked` (names of the lists that hold the item, star of a row): a line is a checkbox, ticked when the item
 *   is in its list (`toggle`);
 * - without it (several items): a line is a button (`add`);
 * - then the field that creates a list (`create`, name without spaces around it, empty refused);
 * - with `checked`, then the link "Manage the lists" (`manage`);
 * - `unmanaged`: neither the field nor the link, for the overlay, which only ticks lists;
 * - Escape emits `escape`. The keys typed in the menu do not reach the list behind it, and the up and down arrows do
 *   nothing. A click on its band gives it the focus, which would otherwise go to that list.
 * When it opens, it comes whole into view and its first element takes the focus. It keeps the focus, and gives it back
 * to its button when it closes (focusTrap.ts).
 */
defineProps<{ lists: FavouriteList[]; checked?: string[]; unmanaged?: boolean }>()
const emit = defineEmits<{
  toggle: [list: string, on: boolean]
  add: [list: string]
  create: [name: string]
  manage: []
  escape: []
}>()

const menu = ref<HTMLElement | null>(null)
const name = ref('')
let release: () => void

onMounted(() => {
  const box = menu.value!
  release = trapFocus(box, box.querySelector<HTMLElement>('input, button')!, false)
  box.scrollIntoView({ block: 'nearest' })
})
onUnmounted(() => release())

/** Tab goes on to the page, where trapFocus listens to it. An arrow would scroll the list behind */
function onKey(e: KeyboardEvent) {
  if (e.key === 'Tab') return
  e.stopPropagation()
  if (e.key === 'ArrowUp' || e.key === 'ArrowDown') e.preventDefault()
  else if (e.key === 'Escape') emit('escape')
}

function create() {
  const trimmed = name.value.trim()
  if (trimmed) emit('create', trimmed)
}
</script>

<template>
  <div
    ref="menu"
    class="menu floats"
    role="menu"
    tabindex="-1"
    :aria-label="t('favourite.listsTitle')"
    @keydown="onKey"
  >
    <div class="card-band">
      <span><span class="star" aria-hidden="true">★</span>{{ ' ' }}{{ t('favourite.listsTitle') }}</span>
    </div>
    <div class="lines">
      <template v-if="checked">
        <label
          v-for="list in lists"
          :key="list.name"
          class="line"
          :class="{ on: checked.includes(list.name) }"
          role="menuitemcheckbox"
          :aria-checked="checked.includes(list.name)"
        >
          <input
            type="checkbox"
            :checked="checked.includes(list.name)"
            @change="emit('toggle', list.name, ($event.target as HTMLInputElement).checked)"
          />
          <span class="name">{{ list.name }}</span>
          <span class="size">{{ itemCount(list) }}</span>
        </label>
      </template>
      <template v-else>
        <button
          v-for="list in lists"
          :key="list.name"
          type="button"
          class="ghost line"
          role="menuitem"
          @click="emit('add', list.name)"
        >
          <span class="name">{{ list.name }}</span>
          <span class="size">{{ itemCount(list) }}</span>
        </button>
      </template>
    </div>
    <form v-if="!unmanaged" class="create-form" @submit.prevent="create">
      <input
        v-model="name"
        type="text"
        :placeholder="t('favourites.newPlaceholder')"
        :aria-label="t('favourites.newPlaceholder')"
      />
      <button type="submit" class="small create" :disabled="!name.trim()">
        <ButtonIcon name="add" />
        {{ t('favourite.create') }}
      </button>
    </form>
    <div v-if="checked && !unmanaged" class="foot">
      <button type="button" class="link manage" @click="emit('manage')">{{ t('favourite.manage') }}</button>
    </div>
  </div>
</template>

<style scoped>
/* the frame is the one of what floats (.floats of style.css); under the button, aligned with its right edge. What it
   holds stays inside its rounded corners */
.menu {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  z-index: 30;
  width: 264px;
  overflow: hidden;
  font-size: 13.5px;
}
.star {
  font-size: 12px;
  color: var(--gold);
}
/* about nine lists; beyond, they scroll and the field that creates a list stays visible */
.lines {
  max-height: 300px;
  overflow-y: auto;
}
.line {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 6px 12px;
  border: 0;
  color: var(--text);
  text-align: left;
  cursor: pointer;
}
.line + .line {
  border-top: 1px solid var(--border);
}
.line.on {
  color: var(--gold-pale);
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
}
.menu .line.on,
.menu .line:hover,
.menu .line:focus-within {
  background: var(--chosen-bg);
}
/* inside its line: the menu cuts what goes over its edges */
.line:focus-visible {
  outline-offset: -2px;
}
.line input {
  flex: none;
  margin: 0;
}
.name {
  min-width: 0;
  overflow-wrap: anywhere;
}
.size {
  flex: none;
  margin-left: auto;
  font-size: 12px;
  color: var(--muted);
}
.create-form {
  display: flex;
  gap: 6px;
  padding: 8px 10px 9px;
  border-top: 1px solid var(--gold-deep);
}
.foot {
  padding: 0 12px 9px;
}
.create-form input {
  flex: 1;
  min-width: 0;
}
</style>
