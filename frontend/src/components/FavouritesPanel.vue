<script setup lang="ts">
import { computed, ref } from 'vue'
import type { FavouriteItem } from '../api'
import { favourites, favouritesToBuffer, followFavourites } from '../favourites'
import { t } from '../i18n'
import { locationLabel, recordOwner } from '../ownerLabel'
import ItemTile from './ItemTile.vue'

/**
 * Panneau des favoris, sous le tampon de Transfert › Déplacer : replié par défaut, ouvert ou replié par ▸ / ▾ (état
 * mémorisé). Ouvert : le choix d'une liste (la dernière choisie est mémorisée ; la première quand elle n'existe pas ou
 * plus), ses objets en tuiles comme celles du tampon (`ItemTile` : image, nom dans la couleur de sa qualité, ×N quand
 * il a plusieurs exemplaires, puis le propriétaire et la place de son premier exemplaire, chacun sur sa ligne ; sans
 * exemplaire, la tuile est grisée et dit « Introuvable », suivi du propriétaire où il a été vu en dernier, sa place
 * dessous), et « Mettre dans le tampon ». Le survol d'un objet trouvé est signalé, pour montrer la fiche de son premier
 * exemplaire. Un refus de la mise dans le tampon reste affiché jusqu'au choix d'une autre liste ou à la mise suivante.
 */
const emit = defineEmits<{
  /** objet trouvé survolé */
  hover: [entry: FavouriteItem]
}>()

followFavourites()

const OPEN_KEY = 'favouritesPanel'
const LIST_KEY = 'favouritesPanelList'

const open = ref(localStorage.getItem(OPEN_KEY) === 'open')
function fold() {
  open.value = !open.value
  localStorage.setItem(OPEN_KEY, open.value ? 'open' : 'closed')
}

/** nom de la liste choisie ; la première quand elle n'existe pas (ou plus) */
const chosenName = ref(localStorage.getItem(LIST_KEY))
const current = computed(() => favourites.lists.find((l) => l.name === chosenName.value) ?? favourites.lists[0])
function choose(name: string) {
  chosenName.value = name
  localStorage.setItem(LIST_KEY, name)
  refusal.value = null
}

/** lignes 2 et 3 de la tuile : le propriétaire et la place du premier exemplaire, ou du dernier endroit vu */
function lines(e: FavouriteItem): [string, string] {
  const r = e.copies[0] ?? e.lastSeen
  if (!r) return [t('favourites.notFound'), '']
  const owner = recordOwner(r)
  const shown = e.copies.length > 0 ? owner : t('favourites.notFoundLastSeen', { place: owner })
  return [shown, locationLabel(r.location, r.x)]
}

/** refus de la dernière mise dans le tampon */
const refusal = ref<string | null>(null)
async function toBuffer() {
  refusal.value = null
  try {
    await favouritesToBuffer(current.value!.name)
  } catch (e) {
    refusal.value = (e as Error).message
  }
}
</script>

<template>
  <section class="favourites-panel panel">
    <div class="head">
      <button
        type="button"
        class="ghost fold"
        :title="open ? t('favourites.panelHide') : t('favourites.panelShow')"
        :aria-expanded="open"
        @click="fold"
      >
        {{ open ? '▾' : '▸' }}
      </button>
      <div class="panel-title">{{ t('favourites.panelTitle') }}</div>
    </div>
    <div v-if="open" class="body">
      <p v-if="!current" class="empty muted">{{ t('favourites.empty') }}</p>
      <template v-else>
        <div class="bar">
          <select
            class="list-select"
            :value="current.name"
            :title="t('favourites.panelList')"
            @change="choose(($event.target as HTMLSelectElement).value)"
          >
            <option v-for="l in favourites.lists" :key="l.name" :value="l.name">{{ l.name }}</option>
          </select>
          <button
            type="button"
            class="small to-buffer"
            :disabled="!current.entries.some((e) => e.copies.length > 0)"
            :title="t('favourites.toBufferHint')"
            @click="toBuffer"
          >
            {{ t('buffer.put') }}
          </button>
        </div>
        <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
        <ul v-if="current.entries.length > 0" class="entries tile-grid">
          <li
            v-for="e in current.entries"
            :key="e.id"
            class="entry"
            :class="{ missing: e.copies.length === 0 }"
            @mouseenter="e.copies.length > 0 && emit('hover', e)"
          >
            <ItemTile
              :item="e"
              :owner="lines(e)[0]"
              :place="lines(e)[1]"
              :times="e.copies.length > 1 ? e.copies.length : undefined"
            />
          </li>
        </ul>
        <p v-else class="list-empty muted">{{ t('favourites.listEmpty') }}</p>
      </template>
    </div>
  </section>
</template>

<style scoped>
.favourites-panel {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
/* ▸ / ▾ puis le titre, sur une ligne */
.head {
  display: flex;
  align-items: center;
  gap: 6px;
}
/* titre de panneau (.panel-title de style.css) dans la ligne d'en-tête, sans marge sous lui */
.panel-title {
  margin: 0;
}
.body {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
/* le choix de la liste, puis son bouton */
.bar {
  display: flex;
  align-items: center;
  gap: 8px;
}
.list-select {
  min-width: 0;
  max-width: 260px;
}
p {
  margin: 0;
}
/* objet introuvable dans les sauvegardes : tuile grisée */
.entry.missing {
  opacity: 0.5;
}
</style>
