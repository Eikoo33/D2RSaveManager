<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../../../i18n'

/**
 * Badge of a character present in several folders (`CharacterInfo.homonymFolders`): "⧉ n copies" in orange, the other
 * folders in a tooltip ('': the active characters, named as in the sidebar). With `compact` (row of a list), the sign
 * alone. The parent only places it when the list is not empty.
 */
const props = defineProps<{
  /** the other folders that hold a character of the same name */
  folders: string[]
  compact?: boolean
}>()

const copies = computed(() => t('badge.homonymCopies', { n: props.folders.length + 1 }))
const also = computed(() =>
  t('badge.homonymFolders', { folders: props.folders.map((f) => f || t('activeCharacters')).join(', ') }),
)
</script>

<template>
  <span class="badge homonym" role="img" :title="also" :aria-label="`${copies}. ${also}`"
    >⧉<template v-if="!compact">{{ ' ' }}{{ copies }}</template></span
  >
</template>

<style scoped>
.homonym {
  color: var(--duplicate);
  border-color: var(--duplicate);
}
</style>
