<script setup lang="ts">
import { computed, useId } from 'vue'
import type { CollectionCopy, CollectionEntry, FindOrigin } from '../api'
import { entryTone, groupCopies } from '../collectionWall'
import { formatDate, t, tCount } from '../i18n'
import FolderBadge from './FolderBadge.vue'
import OwnerLink from './OwnerLink.vue'

/**
 * Détail d'une entrée trouvée du mur de la collection : sa trouvaille (date, origine, source), puis où sont ses
 * exemplaires d'après le dernier scan, ceux sertis dans le même objet sur une ligne suivie de « ×n » (`groupCopies`).
 * Chaque ligne ouvre la fiche de son propriétaire sur l'objet (`OwnerLink`) ;
 * une entrée plus possédée dit qu'il n'en reste aucun. Le panneau prend le focus (`tabindex="-1"`) ; ✕ émet `close`.
 */
const props = defineProps<{ entry: CollectionEntry; originLabels: Record<FindOrigin, string> }>()
const emit = defineEmits<{ close: [] }>()

const titleId = useId()
const find = computed(() => props.entry.find!)
const lines = computed(() => groupCopies(props.entry.copies))

/** emplacement d'un exemplaire ; celui d'un objet serti nomme l'objet qui le sertit */
const place = (c: CollectionCopy) =>
  c.socketedIn ? `${c.locationLabel} · ${t('collection.detail.socketedIn', { item: c.socketedIn })}` : c.locationLabel
</script>

<template>
  <section class="entry-detail" tabindex="-1" :aria-labelledby="titleId">
    <header class="head">
      <h3 :id="titleId" :class="entryTone(entry.key)">{{ entry.name }}</h3>
      <button class="ghost close" type="button" :title="t('close')" :aria-label="t('close')" @click="emit('close')">
        ✕
      </button>
    </header>
    <dl class="facts">
      <div>
        <dt>{{ t('collection.detail.foundAt') }}</dt>
        <dd>{{ formatDate(find.foundAt) }}</dd>
      </div>
      <div>
        <dt>{{ t('collection.detail.origin') }}</dt>
        <dd>{{ originLabels[find.origin] }}</dd>
      </div>
      <div v-if="find.source">
        <dt>{{ t('collection.detail.source') }}</dt>
        <dd>{{ find.source }}</dd>
      </div>
    </dl>
    <template v-if="entry.copies.length > 0">
      <h4 class="copies-title">{{
        tCount('collection.detail.copies', entry.copies.length, { n: entry.copies.length })
      }}</h4>
      <ul class="copies">
        <li v-for="{ copy: c, count } in lines" :key="c.itemId">
          <OwnerLink
            :owner-type="c.ownerType"
            :owner-id="c.ownerId"
            :name="c.ownerName"
            :item-id="c.itemId"
            :detail="place(c)"
          />
          <span v-if="count > 1" class="times faint">{{ ' ' }}×{{ count }}</span>
          <span v-if="c.ownerClass" class="class faint">{{ ' ' }}({{ c.ownerClass }})</span>
          <FolderBadge v-if="c.archived">{{ c.folder }}</FolderBadge>
        </li>
      </ul>
    </template>
    <p v-else class="no-copy muted">{{ t('collection.detail.noCopy') }}</p>
  </section>
</template>

<style scoped>
/* bloc encadré de la colonne de la fiche, comme celle de l'onglet Objets */
.entry-detail {
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 14px 16px;
  background: rgba(8, 7, 6, 0.5);
  font-size: 13px;
}
.entry-detail:focus-visible {
  outline: 2px solid var(--gold);
  outline-offset: 1px;
}
.head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
}
h3 {
  margin: 0;
  font-family: Georgia, serif;
  font-size: 15px;
  font-weight: 600;
}
.facts {
  margin: 10px 0 0;
  display: grid;
  gap: 4px;
}
.facts > div {
  display: flex;
  gap: 6px;
}
dt {
  color: var(--muted);
}
dd {
  margin: 0;
}
.copies-title {
  margin: 14px 0 6px;
  font-size: 11px;
  font-weight: normal;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: var(--faint);
}
.copies {
  list-style: none;
  margin: 0;
  padding: 0 0 0 8px;
  border-left: 2px solid var(--border-strong);
  display: grid;
  gap: 4px;
  font-size: 12.5px;
}
.copies .badge {
  margin-left: 6px;
}
.no-copy {
  margin: 14px 0 0;
}
</style>
