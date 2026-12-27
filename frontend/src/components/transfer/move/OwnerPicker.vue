<script setup lang="ts">
import { computed } from 'vue'
import type { CharacterInfo, StashInfo } from '../../../api'
import { t } from '../../../i18n'
import { ownerLabel } from '../../../ownerLabel'
import { isMule } from '../../../store'

/**
 * Choice of the owner of a side of the Transfer tab, at the top of its window: the list of the active characters, the
 * list of the mules, then a button per shared stash. The model is the API id of the owner, '' for none. The control of
 * the owner shown is gold.
 */
const props = defineProps<{ characters: CharacterInfo[]; stashes: StashInfo[] }>()
const owner = defineModel<string>({ required: true })

/**
 * lists of characters, side by side: active characters, then mules, each with its prompt. An empty list is not shown;
 * only the one of the chosen owner shows it, the other stays on its prompt
 */
const lists = computed(() =>
  [
    { key: 'active', prompt: t('itemMove.chooseActive'), owners: props.characters.filter((c) => !isMule(c.name)) },
    { key: 'mules', prompt: t('itemMove.chooseMule'), owners: props.characters.filter((c) => isMule(c.name)) },
  ]
    .filter((l) => l.owners.length > 0)
    .map((l) => ({ ...l, value: l.owners.some((o) => o.id === owner.value) ? owner.value : '' })),
)
</script>

<template>
  <div class="owners">
    <select
      v-for="l in lists"
      :key="l.key"
      class="owner"
      :class="{ unset: l.value === '' }"
      :value="l.value"
      @change="owner = ($event.target as HTMLSelectElement).value"
    >
      <option value="">{{ l.prompt }}</option>
      <option v-for="o in l.owners" :key="o.id" :value="o.id">{{ ownerLabel(o) }}</option>
    </select>
    <!-- shared stashes of the mode shown: a button with their name -->
    <button
      v-for="s in stashes"
      :key="s.id"
      type="button"
      class="stash-owner"
      :class="{ on: owner === s.id }"
      :aria-pressed="owner === s.id"
      @click="owner = s.id"
    >
      {{ s.name }}
    </button>
  </div>
</template>

<style scoped>
/* the lists share the width of the row, each one wide enough for its prompt; a narrow window takes several rows. On one
   row, the band is as high as the title of the buffer: their gold lines run level */
.owners {
  flex: none;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  min-height: 46px;
  margin-bottom: 6px;
  padding: 6px 10px;
  background: var(--bg);
  border-bottom: 1px solid var(--gold);
}
.owner {
  flex: 1 1 165px;
  min-width: 0;
}
/* a list on its prompt is grey; its options stay in the colour of the text */
.owner.unset {
  color: var(--muted);
}
.owner:not(.unset) {
  color: var(--gold-pale);
  border-color: var(--gold);
  box-shadow: inset 0 -2px 0 var(--gold);
}
.owner option {
  color: var(--text);
}
/* button of a shared stash: at its own width, after the lists; chosen, in gold like an open tab */
.stash-owner {
  flex: none;
  white-space: nowrap;
  color: var(--muted);
}
.stash-owner.on {
  color: var(--gold);
  border-color: var(--gold-dim);
}
</style>
