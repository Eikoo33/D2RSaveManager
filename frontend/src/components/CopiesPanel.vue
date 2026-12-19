<script setup lang="ts">
import type { SetOwner } from '../api'
import { t } from '../i18n'
import OwnerLink from './OwnerLink.vue'
import FolderBadge from './FolderBadge.vue'

/**
 * Encadré des exemplaires d'un objet (unique, mot runique) : le titre (l'icône en emplacement par défaut, le nom dans la
 * couleur de qualité `tone`, `count` en discret), la phrase `only` quand il est seul, puis chaque propriétaire,
 * l'exemplaire `itemId` marqué, derrière un trait de la couleur `tone`. `info` vaut null tant que la réponse n'est pas là.
 * Avec `readOnly`, les propriétaires en simple texte, sans lien.
 */
defineProps<{
  loading: boolean
  info: { name: string; owners: SetOwner[] } | null
  count: string
  only: string
  tone: 'unique' | 'runeword'
  itemId?: string
  readOnly?: boolean
}>()
</script>

<template>
  <section class="copies-panel">
    <div v-if="loading && !info" class="faint small">{{ t('loading') }}</div>
    <template v-else-if="info">
      <div class="title">
        <span class="name">
          <slot />
          <span :class="`q-${tone}`">{{ info.name }}</span>
        </span>
        <span class="faint">{{ count }}</span>
      </div>
      <div v-if="info.owners.length === 1" class="faint small">{{ only }}</div>
      <ul class="owners" :style="{ borderLeftColor: `var(--q-${tone})` }">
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
.copies-panel {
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
  border-left: 2px solid;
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
