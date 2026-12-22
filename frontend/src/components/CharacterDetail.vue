<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  api,
  type CarryConflict,
  type CharacterExperience,
  type CharacterInfo,
  type CharacterStats,
  type FolderInfo,
  type ItemRecord,
  type MercenaryInfo,
  type MercenaryStats,
  type OccupiedCells,
  type QuestAct,
  type SkillTrees,
} from '../api'
import { isMule, qualityClass, toastError } from '../store'
import { formatDate, t } from '../i18n'
import { normalizeSearchText } from '../searchText'
import { moveCharacters } from '../dialogs'
import ItemCardColumn from './ItemCardColumn.vue'
import type { Wearer } from './ItemTooltip.vue'
import CharacterLayout from './CharacterLayout.vue'
import FreeSpacePanel from './FreeSpacePanel.vue'
import GoldLine from './GoldLine.vue'
import type { Spot } from '../freeSpace'
import { floatingPlace, measureFloating } from '../floatingPlace'
import ItemTypeIcon from './ItemTypeIcon.vue'
import ItemBadges from './ItemBadges.vue'
import MoveMenu from './MoveMenu.vue'
import MoveSelectionBar from './MoveSelectionBar.vue'
import { isPickable, isPicked, prunePicks, togglePick } from '../selection'
import { followBuffer } from '../moveBuffer'
import BufferMark from './BufferMark.vue'
import BufferToggle from './BufferToggle.vue'
import ItemFavourites from './ItemFavourites.vue'
import { followFavourites } from '../favourites'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'
import CarryConflicts from './CarryConflicts.vue'
import StatsPanel from './StatsPanel.vue'
import MercenaryCard from './MercenaryCard.vue'
import MercenaryAuras from './MercenaryAuras.vue'
import QuestDetails from './QuestDetails.vue'
import QuestsPanel from './QuestsPanel.vue'
import SkillDetails from './SkillDetails.vue'
import SkillTreesPanel from './SkillTreesPanel.vue'
import SkillsSummary from './SkillsSummary.vue'
import FolderBadge from './FolderBadge.vue'
import HardcoreBanner from './HardcoreBanner.vue'
import HomonymBadge from './HomonymBadge.vue'
import ExperienceBar from './ExperienceBar.vue'
import { CLASS_IMAGE, classColor } from '../classIcons'
import { useCollapsedGroups } from '../collapsedGroups'
import { useListKeys } from '../listKeys'
import { provideSourceTones } from '../charmTones'
import { skillKey } from '../skillKeys'

const props = defineProps<{
  character: CharacterInfo
  folders: FolderInfo[]
  /** item to select (navigation from another screen) */
  focus?: { itemId: string; seq: number } | null
  /**
   * day of a copy of a save backup (`YYYYMMDD`): the sheet is then the one of the character in that copy, read-only (no
   * move, no buffer, no link to the saves)
   */
  backupDay?: string
}>()
const emit = defineEmits<{ close: [] }>()

/**
 * sheet of a backup copy: nothing writes or moves, and nothing touches the selection or the buffer, whose items are
 * those of the saves (an item of the copy can have the id of an item of the character in the saves)
 */
const readOnly = !!props.backupDay

const items = ref<ItemRecord[]>([])
/** charm sources coloured in the compositions of the tabs (statistics, skills), from these items */
provideSourceTones(items)
/** cells of the grids taken by hidden items (miscellaneous items not listed) */
const hiddenCells = ref<OccupiedCells[]>([])
/** hidden items of the grids and of the equipment: in the layouts only, never in the list */
const hiddenItems = ref<ItemRecord[]>([])
/** "only one per inventory" groups that the inventory holds several times */
const carryConflicts = ref<CarryConflict[]>([])
/**
 * statistics of the character and of its mercenary (none before the first read): shown in their blocks, and their unmet
 * requirements in red on the card of an item
 */
const stats = ref<CharacterStats | null>(null)
const mercenaryStats = ref<MercenaryStats | null>(null)
/** identity of the mercenary (name, type, experience): the card at the top of its block */
const mercenary = ref<MercenaryInfo | null>(null)
/** experience of the character: its level and its bar at the top of the Character tab */
const experience = ref<CharacterExperience | null>(null)
/** quests and waypoints, by act: the Quests and waypoints tab */
const quests = ref<QuestAct[]>([])
/** skill trees and skills of the items: the Skills tab */
const skills = ref<SkillTrees>({ trees: [], itemSkills: [], bonuses: [[], []] })
/** weapon set shown by the layout (0 = I, 1 = II): its statistics with items, its strength and its dexterity */
const weaponSet = ref(0)
const loading = ref(false)
/** character whose name matches the mule pattern */
const mule = computed(() => isMule(props.character.name))
const selected = ref<ItemRecord | null>(null)
/** free spots hovered in the free space strip, shown in green in the layout */
const highlight = ref<Spot[]>([])
const filter = ref('')

// buffer button and mark, favourite buttons (★ and +) on each row; none on a backup copy
if (!readOnly) {
  followBuffer()
  followFavourites()
}

/** sheet of the character: the one of the backup copy, or the one of the saves */
const read = (folder: string, name: string) =>
  readOnly ? api.backupCharacter(props.backupDay!, folder, name) : api.character(folder, name)

async function load() {
  loading.value = true
  try {
    const res = await read(props.character.folder, props.character.name)
    items.value = res.items
    hiddenCells.value = res.hiddenCells
    hiddenItems.value = res.hiddenItems
    carryConflicts.value = res.inventoryCarryConflicts
    stats.value = res.stats
    mercenaryStats.value = res.mercenaryStats
    mercenary.value = res.mercenary
    experience.value = res.experience
    quests.value = res.quests
    skills.value = res.skills
    selected.value = null
    if (!readOnly) prunePicks(props.character.id, [...res.items, ...res.hiddenItems])
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}

// the parent replaces the character object on each reload (or closes the panel if it was moved)
watch(() => props.character, load, { immediate: true })

const ORDER = ['equipped', 'mercenary', 'inventory', 'belt', 'cube', 'stash', 'corpse', 'golem', 'cursor', 'other']
const groupLabel = (k: string) => t(`group.${k}` as Parameters<typeof t>[0])

/**
 * second row of the Character and Mercenary tabs, under the doll and the statistics: the resistances and the others
 * side by side
 */
const STAT_ROW = ['resistances', 'others'] as const

/** block of the mercenary: the character has one (identity, statistics, doll) or has mercenary items */
const showMercenary = computed(
  () =>
    !!mercenary.value ||
    !!mercenaryStats.value ||
    props.character.hasMercenary ||
    items.value.some((r) => r.location === 'mercenary'),
)

type Tab = 'overview' | 'character' | 'mercenary' | 'skills' | 'quests' | 'items'
/** chosen tab: the overview when the sheet opens and on each change of character (not remembered) */
const tab = ref<Tab>('overview')
/**
 * tabs offered: the one of the mercenary only when it has a block, those of the skills and of the quests except for a
 * mule
 */
const tabs = computed<Tab[]>(() => [
  'overview',
  'character',
  ...(showMercenary.value ? ['mercenary' as const] : []),
  ...(mule.value ? [] : ['skills' as const, 'quests' as const]),
  'items',
])
/** tab shown: the overview in place of a tab no longer offered (mercenary gone, character turned into a mule) */
const shownTab = computed(() => (tabs.value.includes(tab.value) ? tab.value : 'overview'))
/**
 * quest chosen in the Quests and waypoints tab, detailed in the right column (the summary if none); forgotten when
 * leaving the tab, so also on a change of character (back to the overview)
 */
const selectedQuest = ref<string | null>(null)
/**
 * skill chosen in the Skills tab, detailed in the right column (the summary of the skills if none), by its key
 * (`skillKey`); forgotten when leaving the tab, like the chosen quest
 */
const selectedSkill = ref<string | null>(null)
/**
 * aura of the mercenary's items chosen in its tab, detailed in the right column in place of the card of the item, by
 * its identifier (`MercenaryAura.skill`); forgotten when leaving the tab, like the chosen skill
 */
const selectedAura = ref<string | null>(null)
watch(shownTab, () => {
  selectedQuest.value = null
  selectedSkill.value = null
  selectedAura.value = null
})
/**
 * chosen skill looked up in the sheet read (a new read follows it) with its tree, null for a skill or an aura of the
 * items; none if it is no longer there: the column goes back to the summary
 */
const chosenSkill = computed(() => {
  for (const tree of skills.value.trees) {
    const skill = tree.skills.find((s) => skillKey(s) === selectedSkill.value)
    if (skill) return { skill, tree }
  }
  const skill = skills.value.itemSkills.find((s) => skillKey(s) === selectedSkill.value)
  return skill ? { skill, tree: null } : null
})

/** chosen aura looked up in the sheet read (a new read follows it); none if it or the mercenary is no longer there */
const chosenAura = computed(() => mercenary.value?.auras.find((a) => a.skill === selectedAura.value))

// folded groups, choice remembered separately for the mules: by default the belt, and also the equipment for a mule
const { isCollapsed, toggle: toggleGroup, forceOpen, clearForced } = useCollapsedGroups(
  () => (mule.value ? 'd2r.collapsedGroups.mule' : 'd2r.collapsedGroups'),
  () => (mule.value ? ['belt', 'equipped'] : ['belt']),
  () => !!filter.value.trim(),
)
watch(
  () => props.character.id,
  () => {
    clearForced()
    tab.value = 'overview'
  },
)

/**
 * shows an item of the sheet: selects it, shows the tab of the list, unfolds its group and scrolls it into view; false
 * if it is not (yet) in the list. Common path of the item requested by another screen (`focus`) and of the one clicked
 * in the column of the Skills tab
 */
function showItem(itemId: string) {
  const r = items.value.find((x) => x.id === itemId)
  if (!r) return false
  filter.value = ''
  tab.value = 'items'
  forceOpen(r.location)
  selected.value = r
  void nextTick(() => document.querySelector('.drawer .item.sel')?.scrollIntoView({ block: 'nearest' }))
  return true
}

/** shows the item requested by another screen, once per request, once the items are read */
let appliedFocus = 0
function applyFocus() {
  const f = props.focus
  if (!f || f.seq === appliedFocus || loading.value) return
  if (showItem(f.itemId)) appliedFocus = f.seq
}
watch(() => props.focus, applyFocus)
watch(items, applyFocus)

const groups = computed(() => {
  const f = normalizeSearchText(filter.value.trim())
  const map = new Map<string, ItemRecord[]>()
  for (const r of items.value) {
    if (f) {
      const text = normalizeSearchText([r.item.name, r.item.baseName, ...r.item.properties].join(' '))
      if (!f.split(/\s+/).every((t) => text.includes(t))) continue
    }
    const list = map.get(r.location) ?? []
    list.push(r)
    map.set(r.location, list)
  }
  return ORDER.filter((k) => map.has(k)).map((k) => ({ key: k, label: groupLabel(k), items: map.get(k)! }))
})

/** items of the unfolded groups, in the order shown, for the keyboard navigation */
const navigable = computed(() => groups.value.flatMap((g) => (isCollapsed(g.key) ? [] : g.items)))
const listEl = ref<HTMLElement | null>(null)

/** up / down arrows, listened to on the Items tab only, filter included; "Move to…" keeps its own */
const onKey = useListKeys(() => navigable.value, selected, listEl, '.item.sel')

/**
 * wearer of the selected item: the mercenary for its items (without a class; none without its statistics), otherwise
 * the character with the weapon set shown
 */
const wearer = computed<Wearer | undefined>(() => {
  if (selected.value!.location === 'mercenary') {
    const m = mercenaryStats.value
    if (!m) return undefined
    return { level: m.level, strength: m.equipped.strength, dexterity: m.equipped.dexterity, classId: null }
  }
  const set = stats.value!.equipped[weaponSet.value]
  return {
    level: props.character.level,
    strength: set.strength,
    dexterity: set.dexterity,
    classId: props.character.classId,
  }
})

/** what the floating card of the Overview is measured from: the tab bar, the body that places it, the layout */
const bar = ref<HTMLElement | null>(null)
const body = ref<HTMLElement | null>(null)
const layout = ref<InstanceType<typeof CharacterLayout> | null>(null)
/** floating card of the Overview, a new one for each item: the move of the previous one is forgotten */
const card = ref<InstanceType<typeof ItemCardColumn> | null>(null)
const cardPlace = ref({ left: '0px', top: '0px' })
/** gap between the card and the grid of its item, in px */
const CARD_GAP = 10
/** tile of the chosen item; none for an item that the layout does not draw (belt, weapon set not shown…) */
const chosenTile = () => (layout.value!.$el as HTMLElement).querySelector<HTMLElement>('.tile.sel')

/**
 * Card just opened: placed once, beside the grid or the doll that holds its item, otherwise beside the whole layout.
 * It takes the focus from the tile that has opened it, not from the tab that shows it again.
 */
watch(
  card,
  (opened) => {
    if (!opened) return
    const el = opened.$el as HTMLElement
    const tile = chosenTile()
    const anchor = tile?.closest('.grid') ?? layout.value!.$el
    cardPlace.value = floatingPlace({ ...measureFloating(el, anchor, body.value!, bar.value!), gap: CARD_GAP })
    if (tile && tile === document.activeElement) el.focus({ preventScroll: true })
  },
  { flush: 'post' },
)

/** closes the floating card: its item is no longer chosen, and its tile has the focus again */
function closeCard() {
  chosenTile()?.focus({ preventScroll: true })
  selected.value = null
}

/** Escape closes the card, unless it closes a window or a menu above the page */
function onEscape(e: KeyboardEvent) {
  if (card.value && e.key === 'Escape' && !(e.target as Element).closest('[aria-modal], .floats')) closeCard()
}

/** a tile chooses its item, and a tab of the sheet keeps the chosen item, which every tab shares */
const isOutside = (e: MouseEvent) => !(e.target as Element).closest('.item-card, .tile, .subtabs')
/**
 * Click outside the card: it closes, and a control that has been clicked keeps the focus. The press counts as much as
 * the click: a text selected in the card can end outside.
 */
let pressedOutside = false
function onPress(e: MouseEvent) {
  pressedOutside = isOutside(e)
}
function onPageClick(e: MouseEvent) {
  if (!card.value || !pressedOutside || !isOutside(e)) return
  if (document.activeElement === document.body) closeCard()
  else selected.value = null
}
onMounted(() => {
  document.addEventListener('keydown', onEscape)
  document.addEventListener('mousedown', onPress)
  document.addEventListener('click', onPageClick)
})
onBeforeUnmount(() => {
  document.removeEventListener('keydown', onEscape)
  document.removeEventListener('mousedown', onPress)
  document.removeEventListener('click', onPageClick)
})

/** aura chosen in the panel of the mercenary's auras (null: back): the chosen item no longer is */
function chooseAura(skill: string | null) {
  selectedAura.value = skill
  selected.value = null
}

/** item chosen on the doll of the mercenary: its card on the right, in place of the chosen aura */
function selectMercenaryItem(r: ItemRecord) {
  selected.value = r
  selectedAura.value = null
}

/** item of the mercenary clicked in the panel of its auras or in the detail of an aura: chosen on its doll */
const selectItem = (itemId: string) => selectMercenaryItem(items.value.find((r) => r.id === itemId)!)

/** true if an item of this list is chosen: all its checkboxes then stay visible */
const checking = computed(() => !readOnly && items.value.some((r) => isPicked(r.id)))

/** Ctrl+click on an item that can be moved: chooses it or removes it, without showing it; otherwise, shows it */
function clickItem(e: MouseEvent, r: ItemRecord) {
  if (!readOnly && e.ctrlKey && isPickable(r)) togglePick(r)
  else selected.value = r
}

const refs = computed(() => [{ folder: props.character.folder, name: props.character.name }])

async function restore() {
  if (await moveCharacters(refs.value, '')) emit('close')
}
</script>

<template>
  <section class="detail scroll">
    <header>
      <img
        v-if="CLASS_IMAGE[character.classId]"
        class="portrait"
        :src="CLASS_IMAGE[character.classId]"
        :alt="character.className"
        :title="character.className"
        :style="{ borderColor: classColor(character.classId) }"
        draggable="false"
      />
      <div v-else class="portrait abbr" aria-hidden="true" :style="{ color: classColor(character.classId) }">
        {{ character.className.slice(0, 2) }}
      </div>
      <div class="title">
        <h2 class="sheet-name" :style="{ color: classColor(character.classId) }">{{ character.name }}</h2>
        <div class="sub muted">
          {{ t('detail.levelLine', { cls: character.className, n: character.level }) }}
          <span v-if="character.gameVersionLabel"> · {{ character.gameVersionLabel }}</span>
        </div>
        <div
          v-if="
            mule ||
            (character.hardcore && character.dead) ||
            character.ladder ||
            character.archived ||
            character.homonymFolders.length
          "
          class="badges"
        >
          <span v-if="mule" class="badge mule">{{ t('mule.badge') }}</span>
          <span v-if="character.hardcore && character.dead" class="badge dead">{{ t('dead') }}</span>
          <span v-if="character.ladder" class="badge">{{ t('ladder') }}</span>
          <FolderBadge v-if="character.archived">{{ t('detail.archived', { folder: character.folder }) }}</FolderBadge>
          <HomonymBadge v-if="character.homonymFolders.length" :folders="character.homonymFolders" />
        </div>
        <div class="badges gold">
          <GoldLine place="character" :amount="character.gold" />
          <GoldLine place="personalStash" :amount="character.stashGold" />
        </div>
      </div>
      <!-- archived character: put it back in the active characters or mules, from each tab -->
      <button v-if="character.archived && !readOnly" class="primary restore" @click="restore">
        {{ t(mule ? 'detail.backToActiveMules' : 'detail.backToActiveCharacters') }}
      </button>
      <!-- hardcore: the red banner of the game, hung from the top edge of the sheet, on the left of ✕ -->
      <HardcoreBanner v-if="character.hardcore" />
      <button class="ghost close" :title="t('close')" @click="emit('close')">✕</button>
    </header>

    <p v-if="character.error" class="partial error-text">{{ t('detail.partial', { error: character.error }) }}</p>
    <CarryConflicts :conflicts="carryConflicts" :items="items" />

    <!-- one short line: the files of the character are in its tooltip -->
    <div class="files faint" :title="t('detail.fileList', { files: character.files.join(', ') })">
      {{ t('detail.modified', { date: formatDate(character.lastModified) }) }}
    </div>

    <!-- tab bar, across the whole sheet -->
    <div ref="bar" class="subtabs" role="tablist">
      <button
        v-for="k in tabs"
        :key="k"
        type="button"
        role="tab"
        :aria-selected="shownTab === k"
        @click="tab = k"
      >
        {{ t(`detail.tab.${k}`) }}
      </button>
    </div>

    <!-- two columns: the tab on the left; card of the item on the right, over the full height; narrow sheet: the card
         under the tab. The Overview has one column: the card of its item floats beside the grids -->
    <div ref="body" class="body" :class="{ whole: shownTab === 'overview' }">
      <div class="tabs-column">
        <!-- bar of the selection of items to move: above the tab, whatever it is -->
        <MoveSelectionBar v-if="!readOnly" />
        <!-- Items: action bar (move, filter) then the list by group -->
        <div v-if="shownTab === 'items'" class="tab-panel items" role="tabpanel" @keydown="onKey">
          <div class="actions">
            <template v-if="!readOnly">
              <MoveMenu
                :refs="refs"
                :folders="folders"
                :label="character.archived ? t('move.to') : t('move.archiveTo')"
                @moved="emit('close')"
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
                @click="toggleGroup(g.key)"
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
        <div v-else-if="loading" class="tab-panel" role="tabpanel">
          <div class="empty">{{ t('loading') }}</div>
        </div>
        <!-- Overview, in three columns like the Transfer tab: the dolls (the one of the mercenary under the one of the
             character, none for a mule), the inventory and the cube, the personal stash; the free space of a mule
             above -->
        <div v-else-if="shownTab === 'overview'" class="tab-panel" role="tabpanel">
          <FreeSpacePanel v-if="mule" :items="items" :hidden="hiddenCells" @highlight="highlight = $event" />
          <CharacterLayout
            ref="layout"
            :name="character.name"
            :items="items"
            :hidden="hiddenCells"
            :hidden-items="hiddenItems"
            :has-mercenary="character.hasMercenary"
            :highlight="highlight"
            v-model:weapon-set="weaponSet"
            :selected-id="selected?.id"
            :unusable="stats?.unusableItems"
            :read-only="readOnly"
            :mercenary-unusable="mercenaryStats?.unusableItems"
            @select="selected = $event"
          />
        </div>
        <!-- Character: its level and its experience bar, then its doll (none for a mule) and its statistics, then below
             its resistances and the others side by side -->
        <div v-else-if="shownTab === 'character'" class="tab-panel" role="tabpanel">
          <div v-if="experience" class="character-xp">
            <ExperienceBar
              :level="character.level"
              :experience="experience.experience"
              :level-experience="experience.levelExperience"
              :next-level-experience="experience.nextLevelExperience"
            />
          </div>
          <section v-if="stats" class="wearer character">
            <div class="wearer-body">
              <CharacterLayout
                v-if="!mule"
                class="wearer-doll"
                part="equipment"
                :name="character.name"
                :items="items"
                :hidden-items="hiddenItems"
                v-model:weapon-set="weaponSet"
                :selected-id="selected?.id"
                :unusable="stats.unusableItems"
                :read-only="readOnly"
                @select="selected = $event"
              />
              <div class="stats-columns">
                <div class="stats-column panel stats-main">
                  <h4 class="panel-title">{{ t('stats.main') }}</h4>
                  <StatsPanel
                    only="main"
                    :base="stats.base"
                    :equipped="stats.equipped[weaponSet]"
                    :sources="stats.equippedSources[weaponSet]"
                    :points="{ stat: stats.unusedStatPoints, skill: stats.unusedSkillPoints }"
                  />
                </div>
              </div>
            </div>
            <div class="stats-columns stats-row">
              <div v-for="part in STAT_ROW" :key="part" :class="['stats-column', 'panel', `stats-${part}`]">
                <h4 class="panel-title">{{ t(`stats.${part}`) }}</h4>
                <StatsPanel
                  :only="part"
                  :base="stats.base"
                  :equipped="stats.equipped[weaponSet]"
                  :sources="stats.equippedSources[weaponSet]"
                  :points="{ stat: stats.unusedStatPoints, skill: stats.unusedSkillPoints }"
                />
              </div>
            </div>
          </section>
        </div>
        <!-- Skills: the three trees of the class and the skills of the items, for the weapon set shown -->
        <div v-else-if="shownTab === 'skills'" class="tab-panel" role="tabpanel">
          <SkillTreesPanel
            v-model:weapon-set="weaponSet"
            :skills="skills"
            :selected-id="selectedSkill"
            @select="selectedSkill = $event"
          />
        </div>
        <!-- Quests and waypoints: the grid of the quests by act, then the one of the waypoints -->
        <div v-else-if="shownTab === 'quests'" class="tab-panel" role="tabpanel">
          <QuestsPanel :quests="quests" :selected-id="selectedQuest" @select="selectedQuest = $event" />
        </div>
        <!-- Mercenary, laid out like the Character tab: its card, its doll (none for a mule) and its main statistics
             (with its defence and its damage), below its resistances and the others, then the auras of its items -->
        <div v-else class="tab-panel" role="tabpanel">
          <section class="wearer mercenary">
            <MercenaryCard v-if="mercenary" :mercenary="mercenary" />
            <div class="merc-body">
              <div class="wearer-body">
                <CharacterLayout
                  v-if="!mule"
                  class="wearer-doll"
                  part="mercenary"
                  :name="character.name"
                  :items="items"
                  :has-mercenary="character.hasMercenary"
                  :selected-id="selected?.id"
                  :mercenary-unusable="mercenaryStats?.unusableItems"
                  :read-only="readOnly"
                  @select="selectMercenaryItem"
                />
                <div v-if="mercenaryStats" class="stats-columns">
                  <div class="stats-column panel stats-main">
                    <h4 class="panel-title">{{ t('stats.main') }}</h4>
                    <StatsPanel
                      only="main"
                      :base="mercenaryStats.base"
                      :equipped="mercenaryStats.equipped"
                      :sources="mercenaryStats.equippedSources"
                      :defense="mercenaryStats.defense"
                      :damage="mercenaryStats.damage"
                    />
                  </div>
                </div>
              </div>
              <div v-if="mercenaryStats" class="stats-columns stats-row">
                <div v-for="part in STAT_ROW" :key="part" :class="['stats-column', 'panel', `stats-${part}`]">
                  <h4 class="panel-title">{{ t(`stats.${part}`) }}</h4>
                  <StatsPanel
                    :only="part"
                    :base="mercenaryStats.base"
                    :equipped="mercenaryStats.equipped"
                    :sources="mercenaryStats.equippedSources"
                  />
                </div>
              </div>
              <!-- auras of its items under the two rows of statistics, at the width of the wider one -->
              <MercenaryAuras
                v-if="mercenary"
                class="merc-auras-row"
                :auras="mercenary.auras"
                :selected-id="selectedAura"
                @pick="selectItem"
                @select="chooseAura"
              />
            </div>
          </section>
        </div>
      </div>
      <!-- not while the sheet is read: the layout beside which it floats is not there -->
      <ItemCardColumn
        v-if="shownTab === 'overview' && selected && !loading"
        ref="card"
        :key="selected.id"
        class="item-card"
        :style="cardPlace"
        tabindex="-1"
        :item="selected.item"
        :item-id="selected.id"
        :place="selected"
        :wearer="wearer"
        :read-only="readOnly"
        floating
        @close="closeCard"
      />
      <div v-if="shownTab !== 'overview'" class="preview-column">
        <!-- on the quests tab, their summary or the chosen quest; on the skills tab, the chosen skill or their summary,
             never the card of an item; on the mercenary tab, the chosen aura; elsewhere, the card of the chosen
             item -->
        <div class="preview">
          <QuestDetails
            v-if="shownTab === 'quests'"
            :quests="quests"
            :selected-id="selectedQuest"
            @back="selectedQuest = null"
          />
          <SkillDetails
            v-else-if="shownTab === 'skills' && chosenSkill"
            :skill="chosenSkill.skill"
            :tree="chosenSkill.tree"
            :weapon-set="weaponSet"
            @back="selectedSkill = null"
            @pick="showItem"
          />
          <SkillsSummary
            v-else-if="shownTab === 'skills'"
            :skills="skills"
            :weapon-set="weaponSet"
            :class-id="character.classId"
            @pick="showItem"
          />
          <SkillDetails
            v-else-if="shownTab === 'mercenary' && chosenAura"
            :skill="chosenAura"
            @back="selectedAura = null"
            @pick="selectItem"
          />
          <!-- on a backup copy, the sets and the copies are those of the saves, without a link to them -->
          <ItemCardColumn
            v-else-if="selected"
            :item="selected.item"
            :item-id="selected.id"
            :wearer="wearer"
            :read-only="readOnly"
            size
          />
          <!-- invitation to choose an item -->
          <div v-else class="empty faint">{{ t('detail.pick') }}</div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* the whole sheet scrolls when it is taller than the window; query container (cqh): the card of the item, stuck at the
   top, never exceeds the visible part */
.detail {
  display: flex;
  flex-direction: column;
  gap: 10px;
  height: 100%;
  min-height: 0;
  padding: 16px 18px;
  container-type: size;
}
header {
  display: flex;
  align-items: flex-start;
  gap: 14px;
}
.portrait {
  width: 76px;
  height: 76px;
  flex: none;
  border: 2px solid var(--border-strong);
  object-fit: cover;
  background: var(--black);
  box-shadow: 0 4px 14px rgba(0, 0, 0, 0.45);
}
.portrait.abbr {
  display: grid;
  place-items: center;
  font-size: 26px;
  font-weight: 700;
  background: radial-gradient(circle at 30% 30%, #3a2d20, #19140f);
}
.title {
  flex: 1;
  min-width: 0;
}
/* button of an archived character, on the right of the title: in a narrow header, its label wraps on two lines rather
   than reducing the name and the badges to less than half of the width */
.restore {
  flex: 0 1 auto;
  max-width: 40%;
}
/* stuck to the top edge of the sheet (its top padding is 16 px) */
.hc-banner {
  flex: none;
  width: 26px;
  height: 37px;
  margin-top: -16px;
}
h2 {
  font-size: 22px;
  color: var(--gold);
}
.sub {
  margin-top: 2px;
}
.badges {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}
/* under the status badges, the space between the two lines stays the one of the gap */
.badges + .badges.gold {
  margin-top: 6px;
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
.files {
  font-size: 12px;
}
.partial {
  margin: 0;
}
.body {
  /* the floating card counts its place from here */
  position: relative;
  --preview-width: 360px;
  --column-gap: 32px;
  /* all the free height of the sheet, never less than its content (the list counting for --list-min-height): in a
     window that is too low, the whole sheet scrolls */
  flex: 1 0 auto;
  display: grid;
  /* on the left, the tab takes all the width left by the card of the item; the card, on the right, over the full
     height, has a bounded width like the preview of the Items tab */
  grid-template-columns: minmax(0, 1fr) var(--preview-width);
  column-gap: var(--column-gap);
}
/* Overview: no right column, the grids take its room */
.body.whole {
  grid-template-columns: minmax(0, 1fr);
}
/* floating card of the Overview, above the grids; its place is computed when it opens */
.item-card {
  position: absolute;
  z-index: 5;
  width: 300px;
}
.item-card:focus {
  outline: none;
}
/* from top to bottom: selection bar, panel of the tab (which takes the rest of the height) */
.tabs-column {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}
/* tabs at the sizes of the mockup. The letters of the six French tabs take 709 px: their twelve sides share what is left
   of the sheet, from 6 to 12 px each, so that they hold on one line (100cqi counts the 10 px of the scroll bar, hence
   724 px). Narrower than 800 px, the small size of the mockup (below): 661 px in French, then the bar wraps */
.subtabs {
  --tab-side: clamp(6px, calc((100cqi - 724px) / 12), 12px);
}
.tab-panel {
  flex: 1 0 auto;
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}
/* ideal width of the doll of each wearer: each column of panels at its maximum width (cells of 34 px:
   max-width of CharacterLayout). The columns have a flex-basis of 0, so this width only counts
   for the max-content width of the doll (flex-basis: auto in .wearer-body and the overview); without it, it would be
   the minimum width of the columns (cells of 18 px) */
.wearer-doll :deep(.column) {
  width: var(--screen-width);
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
/* the whole row (checkbox, item, buffer button) is lit: hover, item shown (gold mark of style.css). A picked item is told
   by its ticked checkbox */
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
/* the column of the item card takes the height of its rows without enlarging them (contain: size); the card sticks to
   the top of the visible part when the whole sheet scrolls, and scrolls in itself if it is longer */
.preview-column {
  contain: size;
  min-height: 0;
}
.preview {
  position: sticky;
  top: 0;
  max-height: min(100%, 100cqh);
  overflow: auto;
}
/* narrow sheet: one column, the card or the detail under the tab, over the full width, as in the mockup. A row of the
   item list, the widest content of the left column, needs 384 px (narrower, its status values and its buttons cover
   its name): 384 + 32 (--column-gap) + 360 (--preview-width) + 10 px of scroll bar, which the query counts, = 786 px,
   rounded up to the width under which the tabs take their small size. The rows keep their own height, so that choosing
   an item does not resize the list */
@container (width < 800px) {
  .subtabs {
    --tab-side: 7px;
    --tab-size: 12px;
    --tab-spacing: 0.04em;
  }
  .body {
    grid-template-columns: minmax(0, 1fr);
    align-content: start;
    row-gap: 14px;
  }
  .preview-column {
    contain: none;
  }
  .preview {
    position: static;
    max-height: none;
  }
}
/* doll then statistics, side by side when the block allows it; the doll at its ideal width (cells of 34 px), reduced
   down to cells of 18 px before the statistics go below */
.wearer-body {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 12px 16px;
}
.wearer-doll {
  flex: 0 1 auto;
  min-width: 0;
}
.wearer-body > .stats-columns {
  flex: 0 1 340px;
  min-width: 0;
}
/* Mercenary tab: its two rows of statistics and the auras of its items below, in a block at the width of the wider row:
   the auras go from the left edge of the doll to the right edge of the statistics, never beyond. Explicit widths per
   step of the tab (a fit-content width would count the resistances, flex: 0 1 440px, at the width of their content, and
   the block, too narrow, would push the others under the resistances): by default, the second row, resistances (440 px)
   + gap (16 px) + others (340 px), that is 796 px, or the tab if it is narrower */
.mercenary {
  container: merc-wearer / inline-size;
}
.merc-body {
  width: min(100%, 796px);
}
/* narrower, the second row wraps (resistances, then the others below): the block is bounded to the first row, the doll
   at its ideal width (six columns of cells of 34 px, 204 px) + gap (16 px) + statistics (340 px), that is 560 px;
   without a doll (mule), to the resistances (440 px), wider than the statistics */
@container merc-wearer (width < 796px) {
  .merc-body {
    width: min(100%, 560px);
  }
  .merc-body:not(:has(.wearer-doll)) {
    width: min(100%, 440px);
  }
}
/* narrower still, the first row wraps too (doll, then statistics below): the widest column is then the one of the
   resistances (440 px, wider than the doll, even with eight columns: 272 px), the block is bounded to it, with or
   without a doll; narrower than 440 px, it fills the tab. After the previous rule, to win over it at equal
   specificity */
@container merc-wearer (width < 560px) {
  .merc-body {
    width: min(100%, 440px);
  }
}
/* auras of the mercenary's items: separated from the doll + statistics row like two rows of statistics */
.merc-auras-row {
  margin-top: 12px;
}
/* level and experience bar of the character, at the top of its tab: at the width and in the font of the card of the
   mercenary */
.character-xp {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-width: 460px;
  margin-bottom: 10px;
  font-size: 13px;
}
/* Character and Mercenary tabs: columns of statistics of fixed width, aligned on the left and not stretched, so that
   the "Base" / "With items" values stay close to their labels in a wide window; they wrap one under the other, and only
   shrink if the tab is narrower than they are (alone on their line) */
.stats-columns {
  display: flex;
  flex-wrap: wrap;
  gap: 12px 16px;
}
.stats-column {
  min-width: 0;
}
.stats-main,
.stats-others {
  flex: 0 1 340px;
}
.stats-resistances {
  flex: 0 1 440px;
}
/* second row of the Character and Mercenary tabs (resistances and others), over their full width: separated from the
   first one like two wrapped columns (vertical gap of .stats-columns) */
.stats-row {
  margin-top: 12px;
}
@media (max-width: 1300px) {
  .item-card {
    width: 268px;
  }
}
@media (max-width: 1200px) {
  .body {
    --preview-width: 300px;
    --column-gap: 14px;
  }
  .detail {
    padding-inline: 10px;
  }
}
</style>
