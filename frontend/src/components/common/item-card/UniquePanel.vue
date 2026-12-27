<script setup lang="ts">
import { api, type DescribedItem } from '../../../api'
import { t, tCount } from '../../../i18n'
import ItemTypeIcon from '../item-list/ItemTypeIcon.vue'
import CopiesPanel from './CopiesPanel.vue'
import { useCopiesLoading } from '../../../copiesLoading'

/**
 * Every copy of the unique item shown, and where it is (characters and stashes, active and archived). With `readOnly`
 * (read-only sheet of a backup copy), the owners as plain text, without a link.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

const { info, loading } = useCopiesLoading(() => props.item.uniqueId, (id) => api.unique(id))
</script>

<template>
  <CopiesPanel
    v-if="item.uniqueId != null"
    class="unique-panel"
    :loading="loading"
    :info="info"
    :count="info ? tCount('unique.copies', info.owners.length, { n: info.owners.length }) : ''"
    :only="t('unique.only')"
    tone="unique"
    :item-id="itemId"
    :read-only="readOnly"
  >
    <ItemTypeIcon small :item="item" />
  </CopiesPanel>
</template>
