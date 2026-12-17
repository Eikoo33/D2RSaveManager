<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { FavouriteItem, FavouriteList, ItemRecord } from '../api'
import { confirmDialog } from '../dialogs'
import {
  createFavouriteList,
  createList,
  deleteList,
  favourites,
  favouritesToBuffer,
  followFavourites,
  listNames,
  listsOf,
  removeFromList,
  renameList,
  toggleFavourite,
} from '../favourites'
import { t } from '../i18n'
import { notFoundText, recordPlace } from '../ownerLabel'
import { qualityClass, store } from '../store'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteListMenu from './FavouriteListMenu.vue'
import ItemSearchPicker from './ItemSearchPicker.vue'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemTooltip from './ItemTooltip.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Sous-onglet Favoris de l'onglet Transfert, en trois colonnes : les listes (dans l'ordre de l'API, avec leur nombre
 * d'objets), les objets de la liste choisie (image et nom de leur instantané, exemplaires trouvés au dernier scan,
 * « introuvable » grisé, avec le dernier endroit où il a été vu), et la fiche du premier exemplaire de l'objet survolé.
 * Sous les objets, la recherche « Ajouter des objets » : un clic sur un résultat ouvre le menu des listes (celui du +
 * des lignes, dont les refus sont des toasts), le résultat survolé montre sa fiche dans la colonne de droite.
 * La liste choisie est gardée tant que l'onglet reste monté. Les listes sont celles du module `favourites`, relues à
 * chaque changement des sauvegardes (un échec de leur lecture n'est que le toast du module) ; un refus d'une autre
 * action est affiché dans la colonne de l'action (les listes, ou les objets), jusqu'à l'action suivante.
 */
followFavourites()

/**
 * objet demandé par `openFavourites` (★ d'une ligne) : seules les listes qui le contiennent (un de leurs objets a un
 * exemplaire de cet id) sont montrées, et ses lignes mises en évidence, jusqu'à ce que ✕ montre toutes les listes
 */
const itemFilter = ref<string | null>(null)
watch(
  () => store.openFavourites,
  (request) => (itemFilter.value = request?.itemId ?? null),
  { immediate: true },
)
const holdsItem = (e: FavouriteItem) => e.copies.some((c) => c.id === itemFilter.value)
const shownLists = computed(() =>
  itemFilter.value === null ? favourites.lists : favourites.lists.filter((l) => l.entries.some(holdsItem)),
)

/** nom de la liste choisie ; la première montrée quand elle n'est pas (ou plus) montrée */
const chosenName = ref<string | null>(null)
const current = computed(() => shownLists.value.find((l) => l.name === chosenName.value) ?? shownLists.value[0])
function choose(l: FavouriteList) {
  chosenName.value = l.name
  entryRefusal.value = null
}

/** refus de la dernière action sur les listes (créer, renommer, supprimer), puis sur les objets de la liste choisie */
const listRefusal = ref<string | null>(null)
const entryRefusal = ref<string | null>(null)

/** lance une action du module ; vrai si elle a réussi, sinon son refus est gardé */
async function run(refusal: typeof listRefusal, action: () => Promise<void>): Promise<boolean> {
  refusal.value = null
  try {
    await action()
    return true
  } catch (e) {
    refusal.value = (e as Error).message
    return false
  }
}

/** nom de la nouvelle liste en cours de saisie */
const draft = ref('')
async function create() {
  const name = draft.value.trim()
  if (!name) return
  if (await run(listRefusal, () => createList(name))) {
    chosenName.value = name
    draft.value = ''
  }
}

/** liste en cours de renommage, et le nom saisi */
const editing = ref<string | null>(null)
const renameText = ref('')
function startRename(l: FavouriteList) {
  editing.value = l.name
  renameText.value = l.name
}
/** un nom vide ou inchangé abandonne le renommage ; un refus garde le champ ouvert */
async function submitRename(l: FavouriteList) {
  const name = renameText.value.trim()
  const wasCurrent = l === current.value
  if (name && name !== l.name && !(await run(listRefusal, () => renameList(l.name, name)))) return
  editing.value = null
  if (wasCurrent && name) chosenName.value = name
}

async function remove(l: FavouriteList) {
  const ok = await confirmDialog(
    t('favourites.deleteTitle'),
    t('favourites.deleteText', { name: l.name }),
    t('favourites.delete'),
    true,
  )
  if (ok) await run(listRefusal, () => deleteList(l.name))
}

function removeEntry(l: FavouriteList, e: FavouriteItem) {
  void run(entryRefusal, () => removeFromList(l.name, e.id))
}

/**
 * case d'une liste dans le menu d'un résultat de la recherche (comme le + d'une ligne) : ajoute l'objet à la liste ou
 * l'en retire, puis ferme le menu ; un refus est un toast d'erreur du module. Un objet peut être dans autant de listes
 * qu'on veut : un résultat n'est jamais refusé parce qu'il est déjà dans une liste, seul un objet compact l'est (la
 * règle par défaut de la recherche).
 */
function toggleResult(list: string, r: ItemRecord, on: boolean, close: () => void) {
  void toggleFavourite(list, r, on)
  close()
}
/** « Nouvelle liste… » du menu d'un résultat : crée la liste avec l'objet, puis ferme le menu */
function createForResult(name: string, r: ItemRecord, close: () => void) {
  void createFavouriteList(name, r)
  close()
}

/**
 * met les objets trouvés de la liste dans le tampon (la liste ne change pas ; proposé dès qu'un objet est trouvé, comme
 * dans le panneau des favoris) ; un refus s'affiche sur ses objets
 */
function toBuffer(l: FavouriteList) {
  void run(entryRefusal, () => favouritesToBuffer(l.name))
}

/** identifiant du jeu de l'objet survolé, dont la fiche (premier exemplaire) est montrée */
const hoveredId = ref<string | null>(null)
/** résultat de la recherche survolé ou pris par le clavier : sa fiche passe devant celle de l'objet survolé */
const hoveredResult = ref<ItemRecord | null>(null)
const hovered = computed(
  () => hoveredResult.value ?? current.value?.entries.find((e) => e.id === hoveredId.value)?.copies[0],
)
function hover(e: FavouriteItem) {
  if (e.copies.length > 0) hoveredId.value = e.id
}
</script>

<template>
  <div class="favourites-view centred-page">
    <aside class="lists-column">
      <h2>{{ t('favourites.title') }}</h2>
      <div v-if="itemFilter !== null" class="item-filter">
        {{ t('favourites.itemFilter') }}
        <button type="button" class="ghost small" :title="t('favourites.itemFilterClear')" @click="itemFilter = null">
          ✕
        </button>
      </div>
      <ul v-if="shownLists.length > 0" class="lists">
        <li v-for="l in shownLists" :key="l.name" :class="{ on: l === current }" @click="choose(l)">
          <input
            v-if="editing === l.name"
            v-model="renameText"
            type="text"
            class="rename-input"
            @click.stop
            @keydown.enter="submitRename(l)"
            @keydown.esc="editing = null"
          />
          <template v-else>
            <span class="list-name">{{ l.name }}</span>
            <span class="count">{{ l.entries.length }}</span>
            <span class="tools" @click.stop>
              <button type="button" class="ghost small rename" :title="t('favourites.rename')" @click="startRename(l)">
                ✎
              </button>
              <button type="button" class="ghost small delete" :title="t('favourites.deleteHint')" @click="remove(l)">
                <svg
                  class="bin"
                  viewBox="0 0 16 16"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="1.5"
                  stroke-linecap="round"
                  aria-hidden="true"
                >
                  <path d="M2.5 4h11M6 4V2.5h4V4M4 4l.8 9.5h6.4L12 4M6.8 6.5v4.5M9.2 6.5v4.5" />
                </svg>
              </button>
            </span>
          </template>
        </li>
      </ul>
      <p v-else-if="itemFilter !== null" class="no-list muted">{{ t('favourites.itemInNoList') }}</p>
      <p v-else class="empty muted">{{ t('favourites.empty') }}</p>
      <p v-if="listRefusal" class="refused error-text">{{ listRefusal }}</p>
      <form class="new-list" @submit.prevent="create">
        <input v-model="draft" type="text" :placeholder="t('favourites.newPlaceholder')" />
        <button type="submit" class="small" :disabled="!draft.trim()">{{ t('favourites.create') }}</button>
      </form>
    </aside>
    <section v-if="current" class="entries-column">
      <div class="entries-head">
        <h3>{{ current.name }}</h3>
        <button
          type="button"
          class="small to-buffer"
          :disabled="!current.entries.some((e) => e.copies.length > 0)"
          :title="t('favourites.toBufferHint')"
          @click="toBuffer(current)"
        >
          {{ t('buffer.put') }}
        </button>
      </div>
      <p v-if="entryRefusal" class="refused error-text">{{ entryRefusal }}</p>
      <ul v-if="current.entries.length > 0" class="entries">
        <li
          v-for="e in current.entries"
          :key="e.id"
          class="entry"
          :class="{ missing: e.copies.length === 0, target: holdsItem(e) }"
          @mouseenter="hover(e)"
        >
          <span class="icon-box">
            <ItemTypeIcon :code="e.code" :category="e.category" :quality="e.quality" :hints="e" />
            <DuplicateMark v-if="e.copies.length > 1" class="corner" />
          </span>
          <span class="text">
            <span class="title">
              <span class="name item-name" :class="qualityClass(e.quality, false)">{{ e.name }}</span>
              <span v-if="e.copies.length > 1" class="times">×{{ e.copies.length }}</span>
            </span>
            <span v-for="c in e.copies" :key="c.id" class="copy muted">{{ recordPlace(c) }}</span>
            <span v-if="e.copies.length === 0" class="not-found">{{ notFoundText(e) }}</span>
          </span>
          <button type="button" class="ghost remove" :title="t('favourites.remove')" @click="removeEntry(current, e)">
            ✕
          </button>
        </li>
      </ul>
      <p v-else class="list-empty muted">{{ t('favourites.listEmpty') }}</p>
      <div class="add-items">
        <h4>{{ t('favourites.addItems') }}</h4>
        <ItemSearchPicker @hover="(r) => (hoveredResult = r)">
          <template #menu="{ record, close }">
            <FavouriteListMenu
              :lists="listNames()"
              :checked="listsOf(record.id)"
              @toggle="(list, on) => toggleResult(list, record, on, close)"
              @create="(name) => createForResult(name, record, close)"
            />
          </template>
        </ItemSearchPicker>
      </div>
    </section>
    <aside class="item-card panel">
      <div class="sticky">
        <ItemTooltip v-if="hovered" :item="hovered.item" />
        <ItemFavouriteLists v-if="hovered" :item-id="hovered.id" />
        <p v-else class="hover-hint muted">{{ t('moveView.hoverHint') }}</p>
      </div>
    </aside>
  </div>
</template>

<style scoped>
/* l'onglet défile en entier : les listes, les objets de la liste choisie, puis la colonne de la fiche ; contenu
   centré sur la largeur des pages (.centred-page de style.css) */
.favourites-view {
  height: 100%;
  overflow: auto;
  padding-top: 14px;
  padding-bottom: 14px;
  display: grid;
  grid-template-columns: 240px minmax(0, 1fr) calc(360px + var(--panel-frame));
  gap: 16px;
  align-items: start;
}
h2 {
  margin: 0 0 12px;
}
h3,
h4 {
  margin: 0;
}
/* recherche d'objets à ajouter, sous les objets de la liste choisie */
.add-items {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 6px;
}
p {
  margin: 0;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.lists li {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 5px 8px;
  border: 1px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}
.lists li:hover {
  background: var(--panel-3);
}
.lists li.on {
  color: var(--gold);
  border-color: var(--border-strong);
  background: var(--panel-3);
}
.list-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.count {
  color: var(--faint);
  font-size: 12px;
}
.rename-input {
  flex: 1;
  min-width: 0;
}
.tools {
  display: flex;
  gap: 2px;
}
/* ✎ et la corbeille à la même taille, lisibles dans la couleur des boutons icônes */
.tools button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 14px;
  line-height: 1;
  padding: 3px 6px;
}
.bin {
  width: 14px;
  height: 14px;
}
/* nouvelle liste : le champ, puis son bouton, à la hauteur du champ */
.new-list {
  display: flex;
  align-items: stretch;
  gap: 6px;
  margin-top: 10px;
}
.new-list button {
  white-space: nowrap;
}
.new-list input {
  flex: 1;
  min-width: 0;
}
/* filtre des listes de l'objet demandé : une pastille, fermée par ✕ */
.item-filter {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-bottom: 8px;
  padding: 2px 4px 2px 10px;
  border: 1px solid var(--border-strong);
  border-radius: 999px;
  color: var(--gold);
  font-size: 12px;
}
/* objet demandé : sa ligne est entourée d'or */
.entry.target {
  border-color: var(--gold);
}
.lists-column .refused {
  margin-top: 8px;
}
.entries-column {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}
.entries-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.entry {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px;
  border: 1px solid var(--border);
  border-radius: 6px;
}
.entry:hover {
  background: var(--panel-3);
}
/* objet introuvable dans les sauvegardes : grisé */
.entry.missing {
  opacity: 0.5;
}
/* l'image, et la marque d'identifiant en double posée dans son coin haut gauche (comme ItemTile) */
.icon-box {
  position: relative;
  display: flex;
  flex: none;
}
.corner {
  position: absolute;
  top: -2px;
  left: -2px;
  padding: 1px;
  border-radius: 3px;
  background: rgba(8, 7, 6, 0.8);
}
.text {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}
.times {
  margin-left: 6px;
  color: var(--duplicate);
}
.copy,
.not-found {
  font-size: 12px;
  line-height: 1.3;
}
/* la fiche reste en vue pendant que l'onglet défile, sans sortir de sa colonne */
.item-card .sticky {
  position: sticky;
  top: 0;
}
</style>
