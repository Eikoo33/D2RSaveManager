<script setup lang="ts">
import { api, type DescribedItem } from '../../../api'
import { t, tCount } from '../../../i18n'
import ItemTypeIcon from '../item-list/ItemTypeIcon.vue'
import CopiesPanel from './CopiesPanel.vue'
import { useCopiesLoading } from '../../../copiesLoading'

/**
 * Every copy of the runeword shown whose base is of the same family (weapon, armour, helm, shield), and where it is.
 * With `readOnly`, the owners as plain text, without a link.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

/** the runeword and the family of its base: an answer for another pair is out of date */
const { info, loading } = useCopiesLoading(
  () => (props.item.runeword ? `${props.item.name}\n${props.item.category}` : null),
  () => api.runeword(props.item.name, props.item.category),
)
</script>

<template>
  <CopiesPanel
    v-if="item.runeword"
    class="runeword-panel"
    :loading="loading"
    :info="info"
    :count="
      info ? tCount('runeword.copies', info.owners.length, { category: info.categoryLabel, n: info.owners.length }) : ''
    "
    :only="t('runeword.only')"
    tone="runeword"
    :item-id="itemId"
    :read-only="readOnly"
  >
    <ItemTypeIcon small :item="item" />
  </CopiesPanel>
</template>
