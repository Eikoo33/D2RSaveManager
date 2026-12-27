<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type DescribedItem, type SetInfo } from '../../../api'
import { store, toastError } from '../../../store'
import { t, tCount } from '../../../i18n'
import CopyList from './CopyList.vue'
import ItemTypeIcon from '../item-list/ItemTypeIcon.vue'

/**
 * Block of the items of the set of the item shown, under its card, and who owns them (characters and stashes, active
 * and archived). With `readOnly` (read-only sheet of a backup copy), the owners as plain text, without a link.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

const info = ref<SetInfo | null>(null)
const loading = ref(false)

// one answer per set, forgotten at each new scan
const cache = new Map<string, SetInfo>()
/** last request of each set since the last scan: the answer and the failure of an older one are dropped */
const requests = new Map<string, Promise<SetInfo>>()
watch(
  () => store.revision,
  () => {
    cache.clear()
    requests.clear()
  },
)

/** key of the set loaded last */
let lastKey: string | null | undefined
/**
 * loads the items of the set shown. Another set forgets at once those of the former one; an answer that comes once
 * another set is shown is kept for later
 */
async function load() {
  const key = props.item.setKey
  if (key !== lastKey) info.value = null
  lastKey = key
  if (!key) return
  const cached = cache.get(key)
  if (cached) {
    info.value = cached
    return
  }
  loading.value = true
  const request = api.set(key)
  requests.set(key, request)
  const isLast = () => requests.get(key) === request
  const isShown = () => props.item.setKey === key
  try {
    const res = await request
    if (!isLast()) return
    cache.set(key, res)
    if (isShown()) info.value = res
  } catch (e) {
    if (isLast()) toastError(e)
  } finally {
    if (isLast() && isShown()) loading.value = false
  }
}
watch(() => [props.item.setKey, store.revision], load, { immediate: true })

/** number of items of the set owned at least once */
const owned = (set: SetInfo) => set.members.filter((m) => m.owners.length > 0).length
</script>

<template>
  <section v-if="item.setKey" class="set-panel card-block">
    <div v-if="loading && !info" class="none faint">{{ t('loading') }}</div>
    <template v-else-if="info">
      <div class="title card-band">
        <span class="q-set">{{ info.name }}</span>
        <span class="faint">{{
          tCount('set.owned', owned(info), { n: owned(info), total: info.members.length })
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
