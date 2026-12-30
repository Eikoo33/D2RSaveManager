<script setup lang="ts">
import { ref } from 'vue'
import type { DescribedItem, FavouriteList } from '../../../api'
import { confirmDialog } from '../../../dialogs'
import { createList, deleteList, itemCount, renameList } from '../../../favourites'
import { t, tCount } from '../../../i18n'
import { keepRefusal } from '../../../refusal'
import BackButton from '../../common/BackButton.vue'
import BinIcon from '../../common/BinIcon.vue'
import ButtonIcon from '../../common/ButtonIcon.vue'
import ItemTypeIcon from '../../common/item-list/ItemTypeIcon.vue'
import SlottedText from '../../common/SlottedText.vue'
import ListRename from './ListRename.vue'

/**
 * Window of the lists of the Favourites sub-tab: the lists given, with their number of items and of items not found,
 * the chosen one marked; a click chooses one, ✎ renames it in place (`ListRename`), the bin deletes it after a
 * confirmation. For the lists of an item alone (`filter`), "Show every list" and a box that draws and names the item
 * come first. The lists scroll alone; the foot of the window stays in place, with the field that creates a list. A
 * refusal of one of these actions is shown between the lists and the foot, until the next one.
 */
const props = defineProps<{
  /** lists shown, in the order of the API */
  lists: FavouriteList[]
  current: FavouriteList | undefined
  /** only the lists of an item are given: this item, to name and to draw, and the number of all the lists */
  filter?: { item: DescribedItem; total: number }
}>()
const emit = defineEmits<{
  /** name of the list clicked */
  choose: [name: string]
  /** name to follow without a click: the list just created, or the new name of the chosen one */
  follow: [name: string]
  /** every list is asked, instead of the ones of the item */
  showAll: []
}>()

/** number of items of the list not found in the saves */
const missing = (l: FavouriteList) => l.entries.filter((e) => e.copies.length === 0).length

/** refusal of the last action (create, rename, delete) */
const refusal = ref<string | null>(null)

/** name of the new list being typed */
const draft = ref('')
async function create() {
  const name = draft.value.trim()
  if (!name) return
  if (await keepRefusal(refusal, () => createList(name))) {
    emit('follow', name)
    draft.value = ''
  }
}

/** list being renamed */
const editing = ref<string | null>(null)
/** an empty or unchanged name gives up the renaming, like ✕; a refusal keeps the field open */
async function submitRename(l: FavouriteList, text: string) {
  const name = text.trim()
  if (!name || name === l.name) return cancelRename()
  const wasCurrent = l === props.current
  if (!(await keepRefusal(refusal, () => renameList(l.name, name)))) return
  editing.value = null
  if (wasCurrent) emit('follow', name)
}
/** gives up the renaming; its refusal goes with it */
function cancelRename() {
  editing.value = null
  refusal.value = null
}

/** the lists, which scroll */
const body = ref<HTMLElement | null>(null)
/**
 * the button goes away with the asked item: the lists take its focus, and the next Tab reaches the first button of the
 * first list (✎)
 */
function showAll() {
  body.value!.focus()
  emit('showAll')
}

async function remove(l: FavouriteList) {
  const ok = await confirmDialog(
    t('favourites.deleteTitle'),
    t('favourites.deleteText', { name: l.name }),
    t('favourites.delete'),
    true,
  )
  if (ok) await keepRefusal(refusal, () => deleteList(l.name))
}
</script>

<template>
  <aside class="lists-column window side">
    <h2 class="window-title">{{ t('favourites.title') }}</h2>
    <div v-if="filter" class="item-filter">
      <BackButton class="show-all" @click="showAll">{{ t('favourites.itemFilterClear') }}</BackButton>
      <div class="asked-item">
        <ItemTypeIcon class="picture" :item="filter.item" aria-hidden="true" />
        <div class="asked-text">
          <p>
            <SlottedText :text="t('favourites.itemFilter')">
              <template #item
                ><b>{{ filter.item.name }}</b></template
              >
            </SlottedText>
          </p>
          <p class="holding muted">
            {{
              lists.length > 0
                ? tCount('favourites.holding', lists.length, { n: lists.length, total: filter.total })
                : t('favourites.itemInNoList')
            }}
          </p>
        </div>
      </div>
    </div>
    <div ref="body" class="window-body" tabindex="-1">
      <ul v-if="lists.length > 0" class="lists">
        <li v-for="l in lists" :key="l.name" :class="{ on: l === current }" @click="emit('choose', l.name)">
          <ListRename
            v-if="editing === l.name"
            :name="l.name"
            @rename="(text) => submitRename(l, text)"
            @cancel="cancelRename"
          />
          <template v-else>
            <span class="list-text">
              <span class="list-name">{{ l.name }}</span>
              <span class="count">
                {{ itemCount(l) }}
                <span v-if="missing(l) > 0" class="not-found"
                  >· {{ tCount('favourites.notFoundCount', missing(l), { n: missing(l) }) }}</span
                >
              </span>
            </span>
            <span class="tools" @click.stop>
              <button
                type="button"
                class="ghost small rename"
                :title="t('favourites.rename')"
                @click="editing = l.name"
              >
                ✎
              </button>
              <button type="button" class="ghost small delete" :title="t('favourites.deleteHint')" @click="remove(l)">
                <BinIcon class="bin" />
              </button>
            </span>
          </template>
        </li>
      </ul>
      <p v-else-if="!filter?.total" class="empty muted">{{ t('favourites.empty') }}</p>
    </div>
    <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
    <div class="window-foot">
      <form class="new-list" @submit.prevent="create">
        <label class="form-field">
          <span class="field-label">{{ t('favourites.newList') }}</span>
          <input v-model="draft" type="text" :placeholder="t('favourites.newPlaceholder')" />
        </label>
        <button type="submit" :disabled="!draft.trim()">
          <ButtonIcon name="add" />
          {{ t('favourites.create') }}
        </button>
      </form>
    </div>
  </aside>
</template>

<style scoped>
.window-body {
  padding: 10px 10px 12px;
}
.window-body:focus-visible {
  outline: 2px solid var(--gold);
  outline-offset: -2px;
}
/* item whose lists alone are shown: its button, then its box. They stay above the lists, which scroll */
.item-filter {
  flex: none;
  padding: 10px 10px 0;
}
.show-all {
  margin-bottom: 8px;
}
.asked-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 7px 10px;
  border: 1px solid var(--gold-dim);
  color: var(--gold-pale);
  overflow-wrap: anywhere;
}
/* the item alone, without the frame of ItemTypeIcon nor the height that it writes on a tall item (inline, hence
   !important): the image is whole in the same box, whatever its shape */
.asked-item .picture {
  width: 40px;
  height: 52px !important;
  border: 0;
  background: none;
}
.asked-item .picture :deep(img) {
  max-width: 100%;
  max-height: 100%;
}
.asked-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.asked-item b {
  font-weight: 600;
}
/* the feet of the lists and of the open list have the same height (FavouritesView): their top lines are level */
.window-foot {
  height: var(--foot-height);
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
  border-radius: var(--radius);
  cursor: pointer;
}
.lists li:hover {
  background: var(--panel-3);
}
.lists li.on {
  color: var(--gold);
  border-color: var(--border-strong);
  background: var(--panel-3);
  /* gold bar of the chosen location (FolderSidebar): the left border draws its first pixel, the text does not move */
  border-left: 1px solid var(--gold);
  box-shadow: inset calc(var(--selection-bar) - 1px) 0 0 var(--gold);
}
.list-text {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}
.list-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.count {
  color: var(--faint);
  font-size: 12px;
}
.count .not-found {
  color: var(--warn);
}
.tools {
  display: flex;
  gap: 2px;
}
/* ✎ and the bin at the same size, readable in the colour of the icon buttons */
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
/* new list: the field under its label, then its button beside the field */
.new-list {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: end;
  gap: 6px;
}
.new-list button {
  white-space: nowrap;
}
.new-list .form-field {
  flex: 1;
  min-width: 0;
}
.holding {
  font-size: 12.5px;
}
.refused {
  padding: 6px 14px;
}
</style>
