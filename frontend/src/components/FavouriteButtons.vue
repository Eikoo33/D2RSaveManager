<script setup lang="ts">
import { computed, ref } from 'vue'
import { useDropdown } from '../dropdown'
import { t } from '../i18n'
import FavouriteListMenu from './FavouriteListMenu.vue'

/**
 * Boutons des favoris au bout de la ligne d'un objet. Composant pur : il reçoit les listes et émet les actions.
 * - ★ (pleine et dorée si l'objet est dans une liste, sa bulle nomme les listes) émet `open` ;
 * - + ouvre un menu sous le bouton : une case par liste, cochée quand l'objet y est (`toggle`), puis « Nouvelle
 *   liste… », qui montre un champ et « Créer » (`create`, nom sans espaces autour, vide refusé) : `FavouriteListMenu`.
 *   Le menu se ferme par Échap, par un clic ailleurs et après chaque action.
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
const addButton = ref<HTMLButtonElement | null>(null)
const dropdown = useDropdown(root)
const open = dropdown.open
const close = dropdown.close

function escape() {
  close()
  addButton.value!.focus()
}
function toggle(list: string, on: boolean) {
  emit('toggle', list, on)
  close()
}
function create(name: string) {
  emit('create', name)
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
      @click="open ? close() : dropdown.show()"
    >
      +
    </button>
    <FavouriteListMenu
      v-if="open"
      :lists="lists"
      :checked="inLists"
      @toggle="toggle"
      @create="create"
      @escape="escape"
    />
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
</style>
