<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { t } from '../i18n'

/**
 * Menu des listes de favoris, ouvert sous un bouton (+ d'une ligne d'objet, « Ajouter à une liste… » de la barre de
 * sélection) ; le parent le montre et le ferme. Composant pur : il reçoit les listes et émet les actions.
 * - avec `checked` (listes où est l'objet, + d'une ligne) : une case par liste, cochée quand l'objet y est (`toggle`) ;
 * - sans (plusieurs objets) : un bouton par liste (`add`) ;
 * - puis « Nouvelle liste… », qui montre un champ et « Créer » (`create`, nom sans espaces autour, vide refusé) ;
 * - Échap émet `escape`.
 * À son ouverture, le clavier prend son premier élément.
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
/** le champ du nom d'une nouvelle liste est affiché */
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
.menu .list,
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
