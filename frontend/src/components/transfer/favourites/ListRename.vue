<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { t } from '../../../i18n'

/**
 * Renaming of a favourite list in its row (`FavouriteLists`): the field, which opens with its name selected, the keys
 * to use, the button "Rename" and ✕. Enter or the button gives the name typed (`rename`); Escape, ✕ or a press
 * elsewhere in the page gives up (`cancel`). The parent closes it. A click inside does not choose the list.
 */
const props = defineProps<{ name: string }>()
const emit = defineEmits<{ rename: [name: string]; cancel: [] }>()

const text = ref(props.name)
const root = ref<HTMLElement | null>(null)
const field = ref<HTMLInputElement | null>(null)

function onPress(e: MouseEvent) {
  if (!root.value!.contains(e.target as Node)) emit('cancel')
}
onMounted(() => {
  field.value!.select()
  field.value!.focus()
  document.addEventListener('mousedown', onPress)
})
onBeforeUnmount(() => document.removeEventListener('mousedown', onPress))
</script>

<template>
  <div ref="root" class="renaming" @click.stop @keydown.esc="emit('cancel')">
    <input ref="field" v-model="text" type="text" class="rename-input" @keydown.enter="emit('rename', text)" />
    <span class="keys">{{ t('favourites.renameKeys') }}</span>
    <button type="button" class="small confirm" @click="emit('rename', text)">{{ t('favourites.rename') }}</button>
    <button type="button" class="ghost small cancel" :title="t('cancel')" @click="emit('cancel')">✕</button>
  </div>
</template>

<style scoped>
/* the field has the whole width of the row, the keys and the buttons are under it */
.renaming {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  color: var(--text);
  cursor: default;
}
.rename-input {
  flex: 1 1 100%;
  min-width: 0;
}
.keys {
  flex: 1;
  min-width: 0;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.3;
}
</style>
