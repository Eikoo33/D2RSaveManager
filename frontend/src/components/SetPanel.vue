<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type DescribedItem, type SetInfo } from '../api'
import { store, toastError } from '../store'
import { t, tCount } from '../i18n'
import OwnerLink from './OwnerLink.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'
import FolderBadge from './FolderBadge.vue'

/**
 * Objets du set de l'objet affiché, et qui les possède (personnages et coffres, actifs et archivés).
 * Avec `readOnly` (fiche en lecture seule d'une copie de sauvegarde), les propriétaires en simple texte, sans lien.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

const info = ref<SetInfo | null>(null)
const loading = ref(false)

// une réponse par set, oubliée à chaque nouveau scan
const cache = new Map<string, SetInfo>()
watch(
  () => store.revision,
  () => cache.clear(),
)

async function load() {
  const key = props.item.setKey
  if (!key) {
    info.value = null
    return
  }
  const cached = cache.get(key)
  if (cached) {
    info.value = cached
    return
  }
  loading.value = true
  try {
    const res = await api.set(key)
    cache.set(key, res)
    if (props.item.setKey === key) info.value = res
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}
watch(() => [props.item.setKey, store.revision], load, { immediate: true })

/** nombre d'objets du set possédés au moins une fois */
const owned = (set: SetInfo) => set.members.filter((m) => m.owners.length > 0).length
</script>

<template>
  <section v-if="item.setKey" class="set-panel">
    <div v-if="loading && !info" class="faint small">{{ t('loading') }}</div>
    <template v-else-if="info">
      <div class="title">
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
            <span class="faint small">{{ m.baseName }}</span>
          </div>
          <ul v-if="m.owners.length" class="owners">
            <li v-for="o in m.owners" :key="o.itemId" :class="{ self: o.itemId === itemId }">
              <OwnerLink
                class="owner"
                :owner-type="o.ownerType"
                :owner-id="o.ownerId"
                :name="o.ownerName"
                :item-id="o.itemId"
                :detail="o.locationLabel"
                :plain="readOnly"
              />
              <FolderBadge v-if="o.archived">{{ o.folder }}</FolderBadge>
            </li>
          </ul>
          <div v-else class="none faint small">{{ t('set.none') }}</div>
        </li>
      </ul>
    </template>
  </section>
</template>

<style scoped>
.set-panel {
  margin-top: 12px;
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 10px 12px;
  background: rgba(8, 7, 6, 0.5);
  font-size: 13px;
}
.title {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 8px;
  font-family: Georgia, serif;
  font-size: 14.5px;
  font-weight: 600;
  margin-bottom: 8px;
}
.title .faint {
  font-family: inherit;
  font-size: 11.5px;
  font-weight: normal;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
.members {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.member {
  padding-left: 8px;
  border-left: 2px solid var(--border);
}
.member.current {
  border-left-color: var(--q-set);
}
.m-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}
.m-name {
  font-weight: 600;
}
.owners {
  margin-top: 2px;
}
.owners li {
  font-size: 12.5px;
}
.owners li.self .owner {
  color: var(--gold);
  font-weight: 600;
}
.badge {
  margin-left: 6px;
}
.small {
  font-size: 11.5px;
}
.none {
  margin-top: 2px;
}
</style>
