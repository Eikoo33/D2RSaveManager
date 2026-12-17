<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import { useDropdown } from '../dropdown'
import { t } from '../i18n'

/**
 * Boutons des favoris au bout de la ligne d'un objet. Composant pur : il reçoit les listes et émet les actions.
 * - ★ (pleine et dorée si l'objet est dans une liste, sa bulle nomme les listes) émet `open` ;
 * - + ouvre un menu sous le bouton : une case par liste, cochée quand l'objet y est (`toggle`), puis « Nouvelle
 *   liste… », qui montre un champ et « Créer » (`create`, nom sans espaces autour, vide refusé). Le menu se ferme
 *   par Échap, par un clic ailleurs et après chaque action.
 * Les clics ne sélectionnent pas la ligne. Un objet qui ne peut pas être un favori (compact ou caché, `disabled`) garde
 * ses deux boutons, désactivés, pour qu'on découvre la fonction et sache pourquoi elle lui est fermée.
 */
const props = defineProps<{ inLists: string[]; lists: string[]; disabled?: boolean }>()
const emit = defineEmits<{ open: []; toggle: [list: string, on: boolean]; create: [name: string] }>()

const starLabel = computed(() => {
  if (props.disabled) return t('favourite.cannot')
  return props.inLists.length ? t('favourite.in', { lists: props.inLists.join(', ') }) : t('favourite.inNone')
})
const addLabel = computed(() => (props.disabled ? t('favourite.cannot') : t('favourite.add')))

const root = ref<HTMLElement | null>(null)
const menu = ref<HTMLElement | null>(null)
const addButton = ref<HTMLButtonElement | null>(null)
const nameInput = ref<HTMLInputElement | null>(null)
const dropdown = useDropdown(root)
const open = dropdown.open
/** le champ du nom d'une nouvelle liste est affiché */
const naming = ref(false)
const name = ref('')

async function show() {
  dropdown.show()
  await nextTick()
  menu.value!.querySelector<HTMLElement>('input, button')!.focus()
}
function close() {
  dropdown.close()
  naming.value = false
  name.value = ''
}
function escape() {
  close()
  addButton.value!.focus()
}
function toggle(list: string, e: Event) {
  emit('toggle', list, (e.target as HTMLInputElement).checked)
  close()
}
async function startNaming() {
  naming.value = true
  await nextTick()
  nameInput.value!.focus()
}
function create() {
  const trimmed = name.value.trim()
  if (!trimmed) return
  emit('create', trimmed)
  close()
}
</script>

<template>
  <span ref="root" class="favourite-buttons" @click.stop>
    <button
      type="button"
      class="ghost star"
      :class="{ on: inLists.length > 0 }"
      :title="starLabel"
      :aria-label="starLabel"
      :disabled="disabled"
      @click="emit('open')"
    >
      {{ inLists.length ? '★' : '☆' }}
    </button>
    <button
      ref="addButton"
      type="button"
      class="ghost add"
      :title="addLabel"
      :aria-label="addLabel"
      :disabled="disabled"
      aria-haspopup="menu"
      :aria-expanded="open"
      @click="open ? close() : show()"
    >
      +
    </button>
    <div v-if="open" ref="menu" class="menu" role="menu" @keydown.esc="escape">
      <label v-for="list in lists" :key="list" role="menuitemcheckbox" :aria-checked="inLists.includes(list)">
        <input type="checkbox" :checked="inLists.includes(list)" @change="toggle(list, $event)" />
        {{ list }}
      </label>
      <button v-if="!naming" type="button" class="ghost new" role="menuitem" @click="startNaming">
        {{ t('favourite.newList') }}
      </button>
      <form v-else class="create-form" @submit.prevent="create">
        <input ref="nameInput" v-model="name" type="text" :aria-label="t('favourite.newList')" />
        <button type="submit" class="small create" :disabled="!name.trim()">{{ t('favourite.create') }}</button>
      </form>
    </div>
  </span>
</template>

<style scoped>
.favourite-buttons {
  position: relative;
  display: inline-flex;
  flex: none;
  align-items: center;
}
.star.on {
  color: var(--gold);
}
/* même cadre que les listes de SizeSelect et ExportMenu, sous le bouton, aligné sur son bord droit */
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
  border-radius: 6px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5);
}
.menu label,
.menu .new {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 5px 8px;
  border-radius: 4px;
  white-space: nowrap;
  text-align: left;
}
.menu label:hover,
.menu label:focus-within,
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
