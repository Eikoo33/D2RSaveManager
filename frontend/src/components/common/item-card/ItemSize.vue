<script setup lang="ts">
import type { DescribedItem } from '../../../api'
import { t } from '../../../i18n'

/** Size of the item in the inventory, in the top band of its card (`ItemCardColumn`). */
defineProps<{ item: DescribedItem }>()
</script>

<template>
  <div v-if="item.invWidth && item.invHeight" class="item-size">
    <span class="muted">{{ t('items.sizeLabel') }}</span>{{ ' ' }}<span
      class="size"
    >{{ t('items.sizeValue', { w: item.invWidth, h: item.invHeight }) }}</span>
  </div>
</template>
