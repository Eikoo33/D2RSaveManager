<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../i18n'

/**
 * Badge d'un personnage présent dans plusieurs dossiers (`CharacterInfo.homonymFolders`) : « ⧉ n exemplaires » en
 * orange, les autres dossiers en infobulle ('' : les personnages actifs, nommés comme dans la barre latérale).
 * Le parent ne le place que si la liste n'est pas vide.
 */
const props = defineProps<{
  /** les autres dossiers qui ont un personnage du même nom */
  folders: string[]
}>()

const copies = computed(() => t('badge.homonymCopies', { n: props.folders.length + 1 }))
const also = computed(() =>
  t('badge.homonymFolders', { folders: props.folders.map((f) => f || t('activeCharacters')).join(', ') }),
)
</script>

<template>
  <span class="badge homonym" role="img" :title="also" :aria-label="`${copies}. ${also}`">⧉ {{ copies }}</span>
</template>

<style scoped>
.homonym {
  color: var(--duplicate);
  border-color: var(--duplicate);
}
</style>
