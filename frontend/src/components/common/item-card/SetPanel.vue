<script setup lang="ts">
import type { DescribedItem } from '../../../api'
import { t, tCount } from '../../../i18n'
import { ownedPieces, useSetInfo } from '../../../setInfo'
import { toastError } from '../../../store'
import CopyList from './CopyList.vue'
import ItemTypeIcon from '../item-list/ItemTypeIcon.vue'

/**
 * Block of the items of the set of the item shown, under its card, and who owns them (characters and stashes, active
 * and archived). With `readOnly` (read-only sheet of a backup copy), the owners as plain text, without a link.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

const { info, loading } = useSetInfo(() => props.item.setKey, toastError)
// the owners of the piece shown are its copies
defineExpose({ info })
</script>

<template>
  <section v-if="item.setKey" class="set-panel card-block">
    <div v-if="loading && !info" class="none faint">{{ t('loading') }}</div>
    <template v-else-if="info">
      <div class="title card-band">
        <span class="q-set">{{ info.name }}</span>
        <span class="faint">{{
          tCount('set.owned', ownedPieces(info), { n: ownedPieces(info), total: info.members.length })
        }}</span>
      </div>
      <ul class="members">
        <li v-for="m in info.members" :key="m.id" class="member" :class="{ current: m.id === item.setItemId }">
          <div class="m-head">
            <ItemTypeIcon
              small
              :code="m.code"
              :category="m.category"
              :category-label="m.categoryLabel"
              quality="set"
            />
            <span class="q-set m-name">{{ m.name }}</span>
            <span class="faint base">{{ m.baseName }}</span>
          </div>
          <CopyList v-if="m.owners.length" :owners="m.owners" :item-id="itemId" :read-only="readOnly" />
          <div v-else class="none faint">{{ t('set.none') }}</div>
        </li>
      </ul>
    </template>
  </section>
</template>

<style scoped>
.members {
  list-style: none;
  margin: 0;
  padding: 2px 0 4px;
}
.member {
  padding: 7px 0 3px;
  border-left: 3px solid transparent;
}
.member + .member {
  border-top: 1px solid var(--border);
}
/* the piece whose card is shown */
.member.current {
  border-left-color: var(--q-set);
  background: color-mix(in srgb, var(--q-set) 7%, transparent);
}
.m-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0 7px;
  padding: 0 12px 0 9px;
}
.m-name {
  font-size: 13.5px;
  font-weight: 600;
}
.base,
.none {
  font-size: 12px;
}
/* under the name of the piece, after its image */
.member .owners {
  margin: 3px 12px 3px 40px;
}
.none {
  padding: 7px 12px;
}
.member .none {
  padding: 2px 12px 3px 40px;
  font-style: italic;
}
</style>
