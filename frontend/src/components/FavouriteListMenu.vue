<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { t } from '../i18n'

/**
 * Menu of the favourite lists, opened under a button (+ of an item row, "Add to a list…" of the selection bar); the
 * parent shows and closes it. Pure component: it receives the lists and emits the actions.
 * - with `checked` (lists that hold the item, + of a row): one checkbox per list, ticked when the item is in it
 *   (`toggle`);
 * - without it (several items): one button per list (`add`);
 * - then "New list…", which shows a field and "Create" (`create`, name without spaces around it, empty refused);
 * - Escape emits `escape`.
 * When it opens, the keyboard takes its first element.
 */
defineProps<{ lists: string[]; checked?: string[] }>()
const emit = defineEmits<{
  toggle: [list: string, on: boolean]
  add: [list: string]
  create: [name: string]
  escape: []
}>()

const menu = ref<HTMLElement | null>(null)
const nameInput = ref<HTMLInputElement | null>(null)
/** the field of the name of a new list is shown */
const naming = ref(false)
const name = ref('')

onMounted(() => menu.value!.querySelector<HTMLElement>('input, button')!.focus())

async function startNaming() {
  naming.value = true
  await nextTick()
  nameInput.value!.focus()
}
function create() {
  const trimmed = name.value.trim()
  if (trimmed) emit('create', trimmed)
}
</script>

<template>
  <div ref="menu" class="menu" role="menu" @keydown.esc="emit('escape')">
    <template v-if="checked">
      <label v-for="list in lists" :key="list" role="menuitemcheckbox" :aria-checked="checked.includes(list)">
        <input
          type="checkbox"
          :checked="checked.includes(list)"
          @change="emit('toggle', list, ($event.target as HTMLInputElement).checked)"
        />
        {{ list }}
      </label>
    </template>
    <template v-else>
      <button
        v-for="list in lists"
        :key="list"
        type="button"
        class="ghost list"
        role="menuitem"
        @click="emit('add', list)"
      >
        {{ list }}
      </button>
    </template>
    <button v-if="!naming" type="button" class="ghost new" role="menuitem" @click="startNaming">
      {{ t('favourite.newList') }}
    </button>
    <form v-else class="create-form" @submit.prevent="create">
      <input ref="nameInput" v-model="name" type="text" :aria-label="t('favourite.newList')" />
      <button type="submit" class="small create" :disabled="!name.trim()">{{ t('favourite.create') }}</button>
    </form>
  </div>
</template>

<style scoped>
/* same frame as the lists of SizeSelect and ExportMenu, under the button, aligned with its right edge */
.menu {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  z-index: 30;
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 180px;
  padding: 4px;
  background: var(--panel);
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-float);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5);
}
.menu label,
.menu .list,
.menu .new {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 5px 8px;
  border-radius: calc(var(--radius-float) - 4px);
  white-space: nowrap;
  text-align: left;
}
.menu label:hover,
.menu label:focus-within,
.menu .list:hover,
.menu .list:focus-visible,
.menu .new:hover,
.menu .new:focus-visible {
  background: var(--panel-3);
}
.create-form {
  display: flex;
  gap: 4px;
  padding: 4px;
}
.create-form input {
  flex: 1;
  min-width: 0;
}
</style>
