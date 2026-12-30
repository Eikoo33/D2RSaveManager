<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { ItemRecord } from '../../../api'
import { useSheetPart } from '../../../escape'
import { formatNumber, t } from '../../../i18n'
import { itemFilter } from '../../../itemMatch'
import { itemPlace } from '../../../itemPlace'
import { useListKeys } from '../../../listKeys'
import { isPickable, isPicked, togglePick } from '../../../selection'
import { qualityClass } from '../../../store'
import BufferMark from './BufferMark.vue'
import BufferToggle from './BufferToggle.vue'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'
import ItemBadges from './ItemBadges.vue'
import ItemCardColumn from '../item-card/ItemCardColumn.vue'
import ItemFavourites from './ItemFavourites.vue'
import type { Wearer } from '../item-card/ItemTooltip.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Items tab of the sheet of a character or of a shared stash: the filter then the list of the items by group and, at
 * their right, the docked card of the chosen item. The filter, shared with the Overview, and the folded groups belong
 * to the sheet, which keeps them when the tab changes.
 */
const props = withDefaults(
  defineProps<{
    items: ItemRecord[]
    /** groups of the list, in order, by the location of their items; those of a character by default */
    places?: { key: string; label: string }[]
    /** writes after its name the quantity of a stack */
    quantities?: boolean
    /** the items are being read */
    loading: boolean
    /** tells whether a group is folded, by its location */
    isCollapsed: (group: string) => boolean
    selected: ItemRecord | null
    /** wearer of the chosen item, for the requirements written on its card */
    wearer?: Wearer
    /** sheet of a backup copy: no picking, no buffer and no favourites */
    readOnly?: boolean
    /** portrait of the owner on the card of the chosen item */
    portrait?: boolean
  }>(),
  { portrait: true },
)
const emit = defineEmits<{
  select: [item: ItemRecord]
  toggleGroup: [group: string]
  /** the cross of the card */
  close: []
}>()
const filter = defineModel<string>('filter', { required: true })

const ORDER = ['equipped', 'mercenary', 'inventory', 'belt', 'cube', 'stash', 'corpse', 'golem', 'cursor', 'other']
const characterPlaces = () => ORDER.map((key) => ({ key, label: t(`group.${key}` as Parameters<typeof t>[0]) }))

const groups = computed(() => {
  const map = new Map<string, ItemRecord[]>()
  for (const r of props.items.filter(itemFilter(filter.value))) {
    const list = map.get(r.location) ?? []
    list.push(r)
    map.set(r.location, list)
  }
  return (props.places ?? characterPlaces())
    .filter(({ key }) => map.has(key))
    .map((place) => ({ ...place, items: map.get(place.key)! }))
})

/** items of a group that have a row: none when it is folded */
const shownItems = (g: { key: string; items: ItemRecord[] }) => (props.isCollapsed(g.key) ? [] : g.items)
/** items of the unfolded groups, in the order shown, for the keyboard navigation */
const navigable = computed(() => groups.value.flatMap(shownItems))
const listEl = ref<HTMLElement | null>(null)

/** group whose title was clicked last (its location): without a chosen item, the arrows go on from it */
let toggled: string | null = null
function toggle(group: string) {
  toggled = group
  emit('toggleGroup', group)
}
watch(
  () => props.selected?.id,
  (id) => {
    if (id) toggled = null
  },
)

/** position in `navigable` of the row that has the focus, or -1 */
const focusedRow = () => [...listEl.value!.querySelectorAll('.item')].indexOf(document.activeElement!)

/**
 * position in `navigable` that an arrow (`step`: 1 down, -1 up) goes on from when the chosen item has no row: around
 * the folded group that holds it. Without a chosen item: the row that has the focus, otherwise around the group whose
 * title was clicked last. -1 without such a group. Around a group, down goes to the first item shown from it on, up to
 * the last one shown before it
 */
function startOf(step: 1 | -1) {
  const chosen = props.selected
  const row = chosen ? -1 : focusedRow()
  const place = groups.value.findIndex((g) => (chosen ? g.items.some((r) => r.id === chosen.id) : g.key === toggled))
  if (row !== -1 || place === -1) return row
  const before = groups.value.slice(0, place).flatMap(shownItems).length
  return step === 1 ? before - 1 : before
}
/** up / down arrows, filter included */
const onKey = useListKeys(
  () => navigable.value,
  computed({ get: () => props.selected, set: (r) => emit('select', r!) }),
  listEl,
  '.item.sel',
  startOf,
)

/**
 * the cross leaves with the card: the row of the item takes the focus, and the group clicked before is forgotten;
 * without a row (folded group, filter), the list takes the focus
 */
function closeCard() {
  const row = listEl.value!.querySelector<HTMLElement>('.item.sel')
  if (row) toggled = null
  ;(row ?? listEl.value!).focus()
  emit('close')
}
useSheetPart({ isOpen: () => !!props.selected, close: closeCard })

/** true if an item of this list is chosen: all its checkboxes then stay visible */
const checking = computed(() => !props.readOnly && props.items.some((r) => isPicked(r.id)))

/** Ctrl+click on an item that can be moved: chooses it or removes it, without showing it; otherwise, shows it */
function clickItem(e: MouseEvent, r: ItemRecord) {
  if (!props.readOnly && e.ctrlKey && isPickable(r)) togglePick(r)
  else emit('select', r)
}
</script>

<template>
  <div class="card-beside" role="tabpanel" @keydown="onKey">
    <div class="filtered-list">
      <div class="actions">
        <input v-model="filter" type="search" :placeholder="t('detail.filter')" class="filter" />
        <p class="help-line">
          <template v-if="!readOnly">{{ t('detail.help.tick') }}{{ ' ' }}</template>{{ t('detail.help.row') }}
        </p>
      </div>
      <div ref="listEl" class="list scroll" :class="{ checking }" tabindex="-1">
        <div v-if="loading" class="empty">{{ t('loading') }}</div>
        <div v-if="!loading && groups.length === 0" class="empty">{{ t('detail.noItems') }}</div>
        <div v-for="g in groups" :key="g.key" class="group">
          <button
            type="button"
            class="group-title"
            :class="{ folded: isCollapsed(g.key) }"
            :aria-expanded="!isCollapsed(g.key)"
            @click="toggle(g.key)"
          >
            <span class="chevron">▾</span>
            {{ g.label }} <span class="faint">({{ g.items.length }})</span>
          </button>
          <div
            v-for="r in shownItems(g)"
            :key="r.id"
            class="row item-line hover-check-host"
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
                  >{{ r.item.name }}<span v-if="quantities && (r.item.quantity ?? 1) > 1" class="faint"
                    >{{ ' ' }}×{{ formatNumber(r.item.quantity!) }}</span
                  ><template v-if="!readOnly"
                    >{{ ' ' }}<BufferMark :item-id="r.id" />{{ ' ' }}<FavouriteMark :item-id="r.id" /></template
                  ><template v-if="r.duplicateId">{{ ' ' }}<DuplicateMark /></template
                ></span>
                <span class="faint small">
                  {{ r.item.baseName !== r.item.name ? r.item.baseName : r.item.categoryLabel }}
                </span>
              </span>
              <ItemBadges class="item-badges" :item="r.item" />
              <span v-if="itemPlace(r)" class="place faint small">{{ itemPlace(r) }}</span>
            </button>
            <template v-if="!readOnly">
              <BufferToggle :item="r" />
              <ItemFavourites :item="r" />
            </template>
          </div>
        </div>
      </div>
    </div>
    <!-- on a backup copy, the sets and the copies are those of the saves, without a link to them -->
    <ItemCardColumn
      v-if="selected"
      :item="selected.item"
      :item-id="selected.id"
      :place="selected"
      :wearer="wearer"
      :read-only="readOnly"
      :portrait="portrait"
      @close="closeCard"
    />
  </div>
</template>

<style scoped>
.filtered-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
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
/* it takes the height left under the filter and scrolls alone (.body.own-scroll of the sheet). 12 px on the
   right: the scroll bar does not touch the buttons of the rows */
.list {
  flex: 1 1 0;
  min-height: 0;
  padding-right: 12px;
  container: item-rows / inline-size;
}
/* the focus given to the list only serves the arrows: the selected row is the mark */
.list:focus {
  outline: none;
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
/* a longer place wraps: the status marks before it line up */
.place {
  flex: none;
  width: 84px;
  text-align: right;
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
.row .item {
  min-width: 0;
  border: 0;
}
.row .item,
.row .item:hover:not(:disabled) {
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
/* room for the words of the status marks (ItemBadges) beside a name of 180 px: from 200 px for one or two marks. The
   marks then have a column, like in the Items tab of the application; from 360 px, it holds the words of every mark */
@container item-rows (width >= 632px) {
  .item-text {
    flex-basis: 180px;
    min-width: 180px;
  }
  .item > .item-badges {
    flex: 1 1 360px;
    max-width: none;
    container: badge-words / inline-size;
  }
}
/* no room for a whole row (384 px without its place, 8 of gap, 84 of place, less the padding of the list and its scroll
   bar): the list beside the card in a narrow window. The name takes the room of the status marks, the place goes under
   it, after the width of the icon, and the buttons go under the item */
@container item-rows (width < 454px) {
  .row {
    flex-wrap: wrap;
    justify-content: flex-end;
    padding-bottom: 4px;
  }
  .row .item {
    flex: 1 1 calc(100% - 20px);
    flex-wrap: wrap;
    row-gap: 0;
  }
  .item > .item-badges {
    display: none;
  }
  .item > .place {
    flex: 0 0 100%;
    padding-left: 34px;
    text-align: left;
  }
}
</style>
