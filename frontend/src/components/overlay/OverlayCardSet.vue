<script setup lang="ts">
import { useTemplateRef } from 'vue'
import type { ItemRecord, SetInfo } from '../../api'
import { t, tCount } from '../../i18n'
import { ownedPieces } from '../../setInfo'
import CopyList from '../common/item-card/CopyList.vue'

/**
 * Tab "Set" of the card of the overlay: the pieces of the set of the copy described, each one with its owners, or not
 * owned. When they cannot be read again, those read before stay under the reason (`failure`). The owners are plain
 * text: the overlay opens the sheet of no owner. `pieces` is given to the card, which
 * watches its height.
 */
defineProps<{ item: ItemRecord; info: SetInfo | null; failure: string }>()
defineExpose({ pieces: useTemplateRef<HTMLElement>('pieces') })

/** "2 of 5 owned" */
function ownedCount(set: SetInfo) {
  const n = ownedPieces(set)
  return tCount('set.owned', n, { n, total: set.members.length })
}
</script>

<template>
  <section class="card-part set">
    <p v-if="failure" class="note error-text">{{ failure }}</p>
    <template v-if="info">
      <h3 class="sub-title">
        <span class="q-set">{{ info.name }}</span> <span class="count">{{ ownedCount(info) }}</span>
      </h3>
      <div class="scroll">
        <ul ref="pieces">
          <li
            v-for="m in info.members"
            :key="m.id"
            class="piece"
            :aria-current="m.id === item.item.setItemId || undefined"
          >
            <div class="piece-name" :class="{ 'q-set': m.owners.length }">{{ m.name }}</div>
            <CopyList v-if="m.owners.length" :owners="m.owners" :item-id="item.id" read-only />
            <div v-else class="none">{{ t('set.none') }}</div>
          </li>
        </ul>
      </div>
    </template>
    <p v-else-if="!failure" class="note faint">{{ t('loading') }}</p>
  </section>
</template>

<style scoped src="./overlayCardPart.css"></style>
<style scoped>
/* the reason of a failure, short above the pieces read before */
.note:has(+ .sub-title) {
  padding: 0 14px 4px;
}
.count {
  font-family: var(--body);
  font-weight: 400;
  letter-spacing: normal;
  color: var(--muted);
}
.piece-name {
  font-weight: 600;
  line-height: 1.35;
}
/* a piece not owned: its name loses the green of the sets, like a missing entry of the Collection */
.piece-name:not(.q-set),
.none {
  color: var(--muted);
}
.none {
  font-size: 13px;
}
.piece .owners {
  margin: 2px 0 2px 2px;
}
</style>
