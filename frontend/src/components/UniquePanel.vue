<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type DescribedItem, type UniqueInfo } from '../api'
import { store, toastError } from '../store'
import { t } from '../i18n'
import OwnerLink from './OwnerLink.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'
import FolderBadge from './FolderBadge.vue'

/**
 * Tous les exemplaires de l'objet unique affiché, et où ils se trouvent (personnages et coffres, actifs et archivés).
 * Avec `readOnly` (fiche en lecture seule d'une copie de sauvegarde), les propriétaires en simple texte, sans lien.
 */
const props = defineProps<{ item: DescribedItem; itemId?: string; readOnly?: boolean }>()

const info = ref<UniqueInfo | null>(null)
const loading = ref(false)

async function load() {
  const id = props.item.uniqueId
  info.value = null
  if (id == null) return
  loading.value = true
  try {
    const res = await api.unique(id)
    if (props.item.uniqueId === id) info.value = res
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}
watch(() => [props.item.uniqueId, store.revision], load, { immediate: true })
</script>

<template>
  <section v-if="item.uniqueId != null" class="unique-panel">
    <div v-if="loading && !info" class="faint small">{{ t('loading') }}</div>
    <template v-else-if="info">
      <div class="title">
        <span class="name">
          <ItemTypeIcon small :item="item" />
          <span class="q-unique">{{ info.name }}</span>
        </span>
        <span class="faint">{{ t('unique.copies', { n: info.owners.length }) }}</span>
      </div>
      <div v-if="info.owners.length === 1" class="faint small">{{ t('unique.only') }}</div>
      <ul class="owners">
        <li v-for="o in info.owners" :key="o.itemId" :class="{ self: o.itemId === itemId }">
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
    </template>
  </section>
</template>

<style scoped>
.unique-panel {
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
  align-items: center;
  gap: 8px;
  font-family: Georgia, serif;
  font-size: 14.5px;
  font-weight: 600;
  margin-bottom: 8px;
}
.name {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}
.title .faint {
  font-size: 11.5px;
  font-weight: normal;
}
.owners {
  list-style: none;
  margin: 0;
  padding: 0 0 0 8px;
  border-left: 2px solid var(--q-unique);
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
</style>
