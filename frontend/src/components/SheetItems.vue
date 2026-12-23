<script setup lang="ts">
import { computed, ref } from 'vue'
import type { CharacterInfo, FolderInfo, ItemRecord } from '../api'
import { t } from '../i18n'
import { itemFilter } from '../itemMatch'
import { useListKeys } from '../listKeys'
import { isPickable, isPicked, togglePick } from '../selection'
import { qualityClass } from '../store'
import BufferMark from './BufferMark.vue'
import BufferToggle from './BufferToggle.vue'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'
import ItemBadges from './ItemBadges.vue'
import ItemFavourites from './ItemFavourites.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'
import MoveMenu from './MoveMenu.vue'

/**
 * Items tab of the character sheet: the action bar (move, filter) then the list of the items by group. The filter and
 * the folded groups belong to the sheet, which keeps them when the tab changes.
 */
const props = defineProps<{
  character: CharacterInfo
  folders: FolderInfo[]
  items: ItemRecord[]
  /** the items are being read */
  loading: boolean
  /** tells whether a group is folded, by its location */
  isCollapsed: (group: string) => boolean
  selected: ItemRecord | null
  /** sheet of a backup copy: no move, no picking, no buffer and no favourites */
  readOnly?: boolean
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  toggleGroup: [group: string]
  /** the character has been moved to another folder */
  moved: []
}>()
const filter = defineModel<string>('filter', { required: true })

const ORDER = ['equipped', 'mercenary', 'inventory', 'belt', 'cube', 'stash', 'corpse', 'golem', 'cursor', 'other']
const groupLabel = (k: string) => t(`group.${k}` as Parameters<typeof t>[0])

const groups = computed(() => {
  const map = new Map<string, ItemRecord[]>()
  for (const r of props.items.filter(itemFilter(filter.value))) {
    const list = map.get(r.location) ?? []
    list.push(r)
    map.set(r.location, list)
  }
  return ORDER.filter((k) => map.has(k)).map((k) => ({ key: k, label: groupLabel(k), items: map.get(k)! }))
})

/** items of the unfolded groups, in the order shown, for the keyboard navigation */
const navigable = computed(() => groups.value.flatMap((g) => (props.isCollapsed(g.key) ? [] : g.items)))
const listEl = ref<HTMLElement | null>(null)

/** up / down arrows, filter included; "Move to…" keeps its own */
const onKey = useListKeys(
  () => navigable.value,
  computed({ get: () => props.selected, set: (r) => emit('select', r!) }),
  listEl,
  '.item.sel',
)

/** true if an item of this list is chosen: all its checkboxes then stay visible */
const checking = computed(() => !props.readOnly && props.items.some((r) => isPicked(r.id)))

/** Ctrl+click on an item that can be moved: chooses it or removes it, without showing it; otherwise, shows it */
function clickItem(e: MouseEvent, r: ItemRecord) {
  if (!props.readOnly && e.ctrlKey && isPickable(r)) togglePick(r)
  else emit('select', r)
}

const refs = computed(() => [{ folder: props.character.folder, name: props.character.name }])
</script>

<template>
  <div class="tab-panel items" role="tabpanel" @keydown="onKey">
    <div class="actions">
      <template v-if="!readOnly">
        <MoveMenu
          :refs="refs"
          :folders="folders"
          :label="character.archived ? t('move.to') : t('move.archiveTo')"
          @moved="emit('moved')"
        />
      </template>
      <input v-model="filter" type="search" :placeholder="t('detail.filter')" class="filter" />
    </div>
    <div ref="listEl" class="list scroll" :class="{ checking }">
      <div v-if="loading" class="empty">{{ t('loading') }}</div>
      <div v-if="!loading && groups.length === 0" class="empty">{{ t('detail.noItems') }}</div>
      <div v-for="g in groups" :key="g.key" class="group">
        <button
          type="button"
          class="group-title"
          :class="{ folded: isCollapsed(g.key) }"
          :aria-expanded="!isCollapsed(g.key)"
          @click="emit('toggleGroup', g.key)"
        >
          <span class="chevron">▾</span>
          {{ g.label }} <span class="faint">({{ g.items.length }})</span>
        </button>
        <div
          v-for="r in isCollapsed(g.key) ? [] : g.items"
          :key="r.id"
          class="row hover-check-host"
        >
          <template v-if="!readOnly">
            <input
              v-if="isPickable(r)"
              type="checkbox"
              class="pick hover-check"
              :checked="isPicked(r.id)"
              :aria-label="t('pick.toggle')"
              :title="t('pick.toggle')"
              @click="togglePick(r)"
            />
            <span v-else class="pick" />
          </template>
          <button class="item" :class="{ sel: selected?.id === r.id }" @click="clickItem($event, r)">
            <ItemTypeIcon :item="r.item" small />
            <span class="item-text">
              <span :class="qualityClass(r.item.quality, r.item.runeword, r.item.category)"
                >{{ r.item.name }}<template v-if="!readOnly"
                  >{{ ' ' }}<BufferMark :item-id="r.id" />{{ ' ' }}<FavouriteMark :item-id="r.id" /></template
                ><template v-if="r.duplicateId">{{ ' ' }}<DuplicateMark /></template
              ></span>
              <span class="faint small">
                {{ r.item.baseName !== r.item.name ? r.item.baseName : r.item.categoryLabel }}
                <template v-if="r.location === 'equipped'">
                  · {{ r.locationLabel.replace(/^[^—]*— /, '') }}</template
                >
              </span>
            </span>
            <ItemBadges class="item-badges" :item="r.item" />
          </button>
          <template v-if="!readOnly">
            <BufferToggle :item="r" />
            <ItemFavourites :item="r" />
          </template>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}
.filter {
  flex: 1;
  min-width: 160px;
}
/* 12 px on the right: the scrollbar does not touch the buffer button; its height is the rest of the tab
   (--list-min-height at least), never the one of its content (contain: size), otherwise the sheet would grow by the
   whole list */
.list {
  flex: 1 0 var(--list-min-height);
  contain: size;
  min-height: 0;
  padding-right: 12px;
}
.group {
  margin-bottom: 12px;
}
.group-title {
  display: flex;
  align-items: center;
  gap: 5px;
  width: 100%;
  background: none;
  border: 0;
  padding: 2px 0;
  cursor: pointer;
  text-align: left;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin: 4px 0 4px;
}
.group-title:hover:not(:disabled) {
  background: none;
  border-color: transparent;
  color: var(--text);
}
.chevron {
  display: inline-block;
  width: 10px;
  font-size: 10px;
  transition: transform 0.15s;
}
.group-title.folded .chevron {
  transform: rotate(-90deg);
}
.item {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  text-align: left;
  padding: 5px 8px;
}
.item-text {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  flex: 1;
  min-width: 0;
}
.item-badges {
  flex: none;
  max-width: 45%;
}
/* the whole row (checkbox, item, buffer button) is lit: hover, item shown (gold mark of style.css). A picked item is
   told by its ticked checkbox */
.row {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0 4px;
  border: 1px solid transparent;
}
.row .item,
.row .item:hover:not(:disabled) {
  min-width: 0;
  border: 0;
  background: transparent;
}
/* selection checkbox, or its empty place to keep the rows aligned */
.pick {
  flex: none;
  width: 16px;
  margin: 0;
  accent-color: var(--gold);
}
.row:hover {
  background: var(--panel-3);
}
.small {
  font-size: 12px;
}
</style>
