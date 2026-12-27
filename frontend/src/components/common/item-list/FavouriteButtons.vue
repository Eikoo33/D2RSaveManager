<script setup lang="ts">
import { computed, ref } from 'vue'
import type { FavouriteList } from '../../../api'
import { useDropdown } from '../../../dropdown'
import { t } from '../../../i18n'
import FavouriteListMenu from './FavouriteListMenu.vue'

/**
 * Star at the end of the row of an item, filled and gold when the item is in a list (its tooltip names them). It opens
 * under it the menu of the lists (`FavouriteListMenu`), which adds the item to a list or removes it (`toggle`), or
 * creates a list (`create`); its link asks to manage the lists (`manage`). Pure component: it receives the lists and
 * emits the actions.
 * The menu closes with Escape, with a second click, with a click elsewhere and after each action. The clicks do not
 * select the row. An item that cannot be a favourite (compact, `disabled`) keeps its star, disabled, whose tooltip says
 * why.
 */
const props = defineProps<{ inLists: string[]; lists: FavouriteList[]; disabled?: boolean }>()
const emit = defineEmits<{ open: []; toggle: [list: string, on: boolean]; create: [name: string]; manage: [] }>()

const label = computed(() => {
  if (props.disabled) return t('favourite.cannot')
  return props.inLists.length ? t('favourite.in', { lists: props.inLists.join(', ') }) : t('favourite.add')
})

const root = ref<HTMLElement | null>(null)
const { open, show, close } = useDropdown(root)

function toggle(list: string, on: boolean) {
  emit('toggle', list, on)
  close()
}
function create(name: string) {
  emit('create', name)
  close()
}
function manage() {
  emit('manage')
  close()
}
</script>

<template>
  <span ref="root" class="favourite-buttons" @click.stop>
    <button
      type="button"
      class="small star"
      :class="{ on: inLists.length > 0 }"
      :title="label"
      :aria-label="label"
      :disabled="disabled"
      aria-haspopup="menu"
      :aria-expanded="open"
      @click="open ? close() : show()"
    >
      {{ inLists.length ? '★' : '☆' }}
    </button>
    <FavouriteListMenu
      v-if="open"
      :lists="lists"
      :checked="inLists"
      @toggle="toggle"
      @create="create"
      @manage="manage"
      @escape="close"
    />
  </span>
</template>

<style scoped>
.favourite-buttons {
  position: relative;
  display: inline-flex;
  flex: none;
}
/* framed, of the size of the buffer button beside it (BufferToggle) */
.star {
  display: grid;
  place-items: center;
  width: 32px;
  height: 28px;
  padding: 0;
  font-size: 15px;
  line-height: 1;
  color: var(--muted);
}
.star:where(:hover:not(:disabled)) {
  color: var(--text);
}
.star.on,
.star[aria-expanded='true'] {
  color: var(--gold);
  border-color: var(--gold);
}
.star[aria-expanded='true'] {
  background: var(--chosen-bg);
}
</style>
