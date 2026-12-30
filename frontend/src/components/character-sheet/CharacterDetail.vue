<script setup lang="ts">
import { computed, nextTick, ref, shallowRef, useTemplateRef, watch } from 'vue'
import {
  api,
  type AuraOption,
  type CarryConflict,
  type CharacterDetail as CharacterSheet,
  type CharacterExperience,
  type CharacterInfo,
  type CharacterStats,
  type FolderInfo,
  type GameMode,
  type ItemRecord,
  type MercenaryInfo,
  type MercenaryStats,
  type OccupiedCells,
  type QuestAct,
  type SheetChoice,
  type SkillTrees,
} from '../../api'
import { isMule, toastError } from '../../store'
import { formatDate, t } from '../../i18n'
import { moveCharacters } from '../../dialogs'
import { auraChoice, chosenAuras } from '../../auraChoice'
import { attackDamage, isEnchanted } from '../../damageText'
import { characterSkillCards, itemAuraCards, mercenarySkillCards } from '../../skillCards'
import {
  backToSavedSkills,
  chooseMercenarySkill,
  chooseSkill,
  hasChosenSkills,
  skillChoice,
} from '../../skillChoice'
import { forgetTimedSkills, timedSkillChoice, timedSkillsParameter } from '../../timedSkillChoice'
import AuraChoice from './statistics/AuraChoice.vue'
import TimedSkillChoice from './statistics/TimedSkillChoice.vue'
import SelectedSkills from './statistics/SelectedSkills.vue'
import ItemCardColumn from '../common/item-card/ItemCardColumn.vue'
import type { Wearer } from '../common/item-card/ItemTooltip.vue'
import GoldLine from '../common/owner/GoldLine.vue'
import type { Spot } from '../../freeSpace'
import { useSheetCards } from '../../sheetCards'
import MercenaryAuras from './MercenaryAuras.vue'
import MoveMenu from '../common/owner/MoveMenu.vue'
import MoveSelectionBar from '../common/item-move/MoveSelectionBar.vue'
import { prunePicks } from '../../selection'
import { followBuffer } from '../../moveBuffer'
import { followFavourites } from '../../favourites'
import CarryConflicts from '../common/item-move/CarryConflicts.vue'
import QuestDetails from './QuestDetails.vue'
import QuestsPanel, { type QuestView } from './QuestsPanel.vue'
import SkillDetails from './skills/SkillDetails.vue'
import SkillTreesPanel from './skills/SkillTreesPanel.vue'
import SkillsSummary from './skills/SkillsSummary.vue'
import SheetCharacter from './SheetCharacter.vue'
import SheetItems from '../common/item-list/SheetItems.vue'
import SheetMercenary from './SheetMercenary.vue'
import SheetOverview from './SheetOverview.vue'
import ViewSelector from '../common/ViewSelector.vue'
import ExperienceBar from './ExperienceBar.vue'
import FolderBadge from '../common/owner/FolderBadge.vue'
import HardcoreBanner from '../common/owner/HardcoreBanner.vue'
import HomonymBadge from '../common/owner/HomonymBadge.vue'
import { CLASS_IMAGE, classColor } from '../../classIcons'
import { useCollapsedGroups } from '../../collapsedGroups'
import { provideSourceTones } from '../../charmTones'
import { skillKey } from '../../skillKeys'
import { weaponSetOptions } from '../../weaponSets'
import ButtonIcon from '../common/ButtonIcon.vue'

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
 * what the window that shows the sheet adds to its header: `marks`, badges after those of the states of the character;
 * `actions`, before the hardcore banner and ✕ (an element of the full width goes under the others)
 */
defineSlots<{ marks?(): unknown; actions?(): unknown }>()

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
/** experience of the character: its level and its bar above the Character tab */
const experience = ref<CharacterExperience | null>(null)
/** quests and waypoints, by act: the Quests and waypoints tab */
const quests = ref<QuestAct[]>([])
/** skill trees and skills of the items: the Skills tab */
const skills = ref<SkillTrees>({ trees: [], itemSkills: [], bonuses: [[], []] })
/** auras of the items and of the mercenary that can count, chosen under the main statistics */
const auras = ref<AuraOption[]>([])
/** the user changed the skill of a button, of either weapon set, or ticked an active skill: known when the sheet is read */
const skillsChanged = ref(false)
/** a character is read for the first time: a new read of the one shown keeps the sheet drawn until its answer */
const loading = ref(false)
/** id of the character that the sheet holds, '' when it holds none */
let shownId = ''
/** character whose name matches the mule pattern */
const mule = computed(() => isMule(props.character.name))
/**
 * weapon set chosen: the one in hand at the last save when the sheet opens and on each change of character, set with
 * the first reading (`load`); a new reading of the character shown keeps it
 */
const chosenWeaponSet = ref(0)
/**
 * weapon set shown by the tabs (0 = I, 1 = II): its weapons, its statistics with items, its skill levels. An empty set
 * II gives the values with bare hands. A mule shows no equipment and has no choice: always the first one
 */
const weaponSet = computed({
  get: () => (mule.value ? 0 : chosenWeaponSet.value),
  set: (set) => (chosenWeaponSet.value = set),
})
/**
 * weapon sets (I, II) whose two weapons the user exchanged in the Character tab, to see its values change. A
 * simulation: nothing is written nor remembered, and another character starts without it
 */
const exchanges = ref([false, false])
/** last simulated answer: its statistics and the weapon sets exchanged in it; always read with the real one shown */
const simulation = shallowRef<{ stats: CharacterStats; sets: boolean[] } | null>(null)
/** the exchange of a weapon set is shown: asked, and its values are there. Its tiles never move without its values */
const isExchanged = (set: number) => exchanges.value[set]! && !!simulation.value?.sets[set]
const exchanged = computed(() => isExchanged(weaponSet.value))
/** statistics of the Character tab, the simulated ones or the real ones; every other tab shows the real ones */
const characterTabStats = computed(() => (exchanged.value ? simulation.value!.stats : stats.value))
/** what the floating cards are measured from: the tab bar, the body that places them */
const bar = ref<HTMLElement | null>(null)
const body = ref<HTMLElement | null>(null)
/**
 * cards of the items: floating on the Overview, Character and Mercenary tabs, docked on the Items tab; `selected` is
 * the chosen item, shared by every tab
 */
const { cards, selected, closeDocked, tabChanged, hold: holdCards, reread, bind: bindCard } = useSheetCards(body, bar)
/** chosen item of the Items tab: none while another character is read, the cards being then those of the former one */
const docked = computed(() => (loading.value ? null : selected.value))
/** free spots hovered in the free space strip, shown in green in the layout of the Overview */
const highlight = ref<Spot[]>([])
/** text of the filter, shared by the Overview, which dims its tiles, and by the Items tab */
const filter = ref('')

// buffer button and mark, star of the favourite lists on each row; none on a backup copy
if (!readOnly) {
  followBuffer()
  followFavourites()
}

/** game mode of the character, for the choices remembered; no kind only for an unreadable save, which has none */
const mode = computed<GameMode>(() => ({
  gameKind: props.character.gameKind!,
  hardcore: props.character.hardcore,
}))
/** sheet of the character, with the values that `choice` gives: the one of the backup copy or of the saves */
const read = (folder: string, name: string, choice: SheetChoice) =>
  readOnly ? api.backupCharacter(props.backupDay!, folder, name, choice) : api.character(folder, name, choice)

/** what the tabs show of a character; no statistics as long as it has not been read */
type SheetContent = Omit<CharacterSheet, 'character' | 'stats' | 'weaponSetInHand'> & { stats: CharacterStats | null }
/** what the sheet shows when its character has not been read */
const NOTHING_READ: SheetContent = {
  items: [],
  hiddenCells: [],
  hiddenItems: [],
  inventoryCarryConflicts: [],
  stats: null,
  mercenaryStats: null,
  mercenary: null,
  experience: null,
  quests: [],
  skills: { trees: [], itemSkills: [], bonuses: [[], []] },
  auras: [],
}

function fill(sheet: SheetContent) {
  items.value = sheet.items
  hiddenCells.value = sheet.hiddenCells
  hiddenItems.value = sheet.hiddenItems
  carryConflicts.value = sheet.inventoryCarryConflicts
  stats.value = sheet.stats
  mercenaryStats.value = sheet.mercenaryStats
  mercenary.value = sheet.mercenary
  experience.value = sheet.experience
  quests.value = sheet.quests
  skills.value = sheet.skills
  auras.value = sheet.auras
}

/** number of the last reading: the answer and the failure of an older one do not change the sheet */
let lastReading = 0
/** auras asked by the last reading (`chosenAuras`), null when it failed: the same choice then reads the sheet again */
let countedAuras: string | null = null

/**
 * reads the sheet with the auras `asked`, the skills remembered for the buttons and the active skills. The auras to
 * choose from are only known once it is read: without `asked`, the answer counts the default choice, and another choice
 * remembered for the character asks for a second answer, the only one shown. With weapons exchanged, one more answer
 * gives the simulated values: both are shown together, or the simulation stops when it fails
 */
async function load(asked?: string) {
  const reading = ++lastReading
  const { id, folder, name } = props.character
  const skillsChosen = skillChoice(mode.value, id)
  const timedSkills = timedSkillsParameter(timedSkillChoice(mode.value, id))
  const mercenaryTimedSkills = timedSkillsParameter(timedSkillChoice(mode.value, id, 'mercenaryTimedSkills'))
  const chosen = { ...skillsChosen, timedSkills, mercenaryTimedSkills }
  if (id !== shownId) {
    // nothing of the former character stays under the name of this one
    holdCards()
    shownId = ''
    fill(NOTHING_READ)
    exchanges.value = [false, false]
    simulation.value = null
    loading.value = true
  }
  try {
    const first = await read(folder, name, { ...chosen, auras: asked })
    const wanted = chosenAuras(first.auras, auraChoice(mode.value, id))
    const again = reading === lastReading && wanted !== (asked ?? chosenAuras(first.auras))
    const res = again ? await read(folder, name, { ...chosen, auras: wanted }) : first
    const all = [...res.items, ...res.hiddenItems]
    // even a late answer tells that a picked item has disappeared
    if (!readOnly) prunePicks(id, all)
    if (reading !== lastReading) return
    // a set that no longer has two usable weapons has nothing to exchange
    const sets = exchanges.value.map((on, set) => on && !!res.stats.twoWeapons?.[set])
    let simulated: CharacterSheet | null = null
    if (sets.includes(true)) {
      const hands = { exchangedHands1: sets[0] || undefined, exchangedHands2: sets[1] || undefined }
      simulated = await read(folder, name, { ...chosen, auras: wanted, ...hands }).catch((e) => {
        if (reading === lastReading) toastError(e)
        return null
      })
      if (reading !== lastReading) return
    }
    if (id !== shownId) chosenWeaponSet.value = res.weaponSetInHand - 1
    shownId = id
    countedAuras = wanted
    skillsChanged.value = hasChosenSkills(skillsChosen) || timedSkills !== undefined
    fill(res)
    simulation.value = simulated && { stats: simulated.stats, sets }
    reread(all)
  } catch (e) {
    if (reading !== lastReading) return
    countedAuras = null
    toastError(e)
    // the cards held are those of the former character
    if (!shownId) reread([])
  } finally {
    if (reading === lastReading) {
      loading.value = false
      // an exchange whose values did not come is given up: a click asks for it again
      exchanges.value = exchanges.value.map((_, set) => isExchanged(set))
    }
  }
}

// the parent replaces the character object on each reload (or closes the panel if it was moved)
watch(
  () => props.character,
  () => load(),
  { immediate: true },
)

/** the auras chosen changed: the sheet is read again, its former values shown until the answer */
function chooseAuras(chosen: string) {
  // the choice says it too when its tab opens
  if (chosen === countedAuras) return
  countedAuras = chosen
  void load(chosen)
}

/** cards of the skills of the two buttons with the weapon set shown, none for a save that could not be read */
function skillCardsOf(from: CharacterStats | null) {
  const buttons = from?.skillButtons[weaponSet.value]
  const trees = skills.value.trees.map((tree) => tree.name)
  return buttons && characterSkillCards(buttons, weaponSet.value, trees)
}
const skillCards = computed(() => skillCardsOf(stats.value))
/** those of the Character tab, with the cards of the auras of the items */
const characterTabCards = computed(() => {
  const cards = skillCardsOf(characterTabStats.value)
  return cards && [...cards, ...itemAuraCards(characterTabStats.value!.skillButtons[weaponSet.value]!)]
})
/**
 * skills of the mercenary. A remembered skill that it does not have (another one was hired) is ignored by the API: the
 * default one is then shown, with nothing to go back to
 */
const mercenarySkills = computed(() => mercenaryStats.value?.skills)
/** a choice of the skills, selected or active, is remembered: the sheet is read again, with the same auras */
const readSkills = () => load(countedAuras ?? undefined)
/** the user exchanges the two weapons of the set shown, or puts them back: the real values are already there */
function exchangeWeapons() {
  const on = !exchanges.value[weaponSet.value]
  exchanges.value = exchanges.value.map((other, set) => (set === weaponSet.value ? on : other))
  if (on) void readSkills()
}
function chooseSkillOf(chosen: string, skillId: number) {
  const { key, button } = skillCards.value!.find((card) => card.key === chosen)!
  chooseSkill(mode.value, props.character.id, key, skillId, button.savedSkillId)
  void readSkills()
}
function chooseSkillOfMercenary(skillId: number) {
  chooseMercenarySkill(mode.value, props.character.id, skillId, mercenarySkills.value!.attack.defaultSkillId)
  void readSkills()
}
/**
 * back to what the save holds: its skills on the buttons, and no active skill of the character; the auras and the skills
 * that the items of the mercenary cast stay as chosen
 */
function forgetSkills() {
  backToSavedSkills(mode.value, props.character.id)
  forgetTimedSkills(mode.value, props.character.id)
  void readSkills()
}

/** block of the mercenary: the character has one (identity, statistics, doll) or has mercenary items */
const showMercenary = computed(
  () =>
    !!mercenary.value ||
    !!mercenaryStats.value ||
    props.character.hasMercenary ||
    items.value.some((r) => r.location === 'mercenary'),
)

type Tab = 'overview' | 'character' | 'mercenary' | 'skills' | 'quests' | 'items'
/** the aura on the right button of a weapon set is the active aura of the character: it acts on its mercenary too */
const hasOwnAura = computed(() =>
  stats.value?.skillButtons.some((set) => set?.usable.some((skill) => skill.aura && skill.id === set.right.skillId)),
)
/** tabs that depend on the weapon set shown */
const weaponSetTabs = computed<Tab[]>(() => [
  'overview',
  'character',
  'skills',
  // the auras of the character depend on its weapons, and act on its mercenary
  ...(auras.value.some((aura) => aura.reachesMercenary) || hasOwnAura.value ? ['mercenary' as const] : []),
])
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
/** experience written in the bar of the Character tab */
const shownExperience = computed(() => (shownTab.value === 'character' ? experience.value : null))
/** choice of the weapon set: none for a mule, nor for a save that could not be read (no class) */
const offersWeaponSets = computed(
  () => !mule.value && props.character.classId >= 0 && weaponSetTabs.value.includes(shownTab.value),
)
/**
 * quest chosen in the Quests and waypoints tab, detailed in the right column (the summary if none); forgotten when
 * leaving the tab, so also on a change of character (back to the overview)
 */
const selectedQuest = ref<string | null>(null)
/** view of the Quests and waypoints tab, the quests when it opens; another view forgets the chosen quest */
const questView = ref<QuestView>('quests')
watch(questView, () => (selectedQuest.value = null))
/**
 * skill chosen in the Skills tab, detailed in the right column (the summary of the skills if none), by its key
 * (`skillKey`); forgotten when leaving the tab, like the chosen quest
 */
const selectedSkill = ref<string | null>(null)
const tabsColumn = useTemplateRef<HTMLElement>('tabsColumn')
const preview = useTemplateRef<HTMLElement>('preview')
/**
 * the side window may be under the tab (narrow sheet), out of view: the sheet then scrolls to the detail of the skill or
 * of the quest just chosen, unless it is already visible. At the side, the window is always in view
 */
watch(
  [selectedSkill, selectedQuest],
  ([skill, quest]) => {
    if (!skill && !quest) return
    const detail = preview.value!
    const under = detail.parentElement!.getBoundingClientRect().top > tabsColumn.value!.getBoundingClientRect().bottom
    if (under) detail.scrollIntoView({ behavior: 'smooth', block: 'nearest' })
  },
  { flush: 'post' },
)
/**
 * aura of the mercenary's items chosen in its tab, detailed in the side window, by its identifier
 * (`MercenaryAura.skill`); forgotten when leaving the tab, like the chosen skill
 */
const selectedAura = ref<string | null>(null)
watch(shownTab, () => {
  tabChanged()
  selectedQuest.value = null
  questView.value = 'quests'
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

/** tabs that draw the items: their cards float */
const FLOATING_TABS: Tab[] = ['overview', 'character', 'mercenary']
const floats = computed(() => FLOATING_TABS.includes(shownTab.value))
/** side window: skills, quests, auras if the mercenary has some; none as long as no character is read */
const hasSide = computed(
  () =>
    !!stats.value &&
    (shownTab.value === 'skills' ||
      shownTab.value === 'quests' ||
      (shownTab.value === 'mercenary' && !!mercenary.value?.auras.length)),
)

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
    chosenWeaponSet.value = 0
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

/**
 * wearer of an item: the mercenary for its items (without a class; none without its statistics), otherwise the
 * character with the weapon set shown
 */
function wearerOf(r: ItemRecord): Wearer | undefined {
  if (r.location === 'mercenary') {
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
}

/** item named as the source of a value or of an aura (a quiver is a hidden item): its card, on the tab shown */
const selectItem = (itemId: string) =>
  (selected.value = [...items.value, ...hiddenItems.value].find((r) => r.id === itemId)!)

const refs = computed(() => [{ folder: props.character.folder, name: props.character.name }])

async function restore() {
  if (await moveCharacters(refs.value, '')) emit('close')
}
</script>

<template>
  <section class="detail scroll" :data-shows="shownTab">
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
            character.homonymFolders.length ||
            $slots.marks
          "
          class="badges"
        >
          <span v-if="mule" class="badge mule">{{ t('mule.badge') }}</span>
          <span v-if="character.hardcore && character.dead" class="badge dead">{{ t('dead') }}</span>
          <span v-if="character.ladder" class="badge">{{ t('ladder') }}</span>
          <FolderBadge v-if="character.archived" :title="t('detail.archived', { folder: character.folder })">
            {{ t('detail.archived', { folder: character.folder }) }}
          </FolderBadge>
          <HomonymBadge v-if="character.homonymFolders.length" :folders="character.homonymFolders" />
          <slot name="marks" />
        </div>
        <div class="badges gold">
          <GoldLine place="character" :amount="character.gold" />
          <GoldLine place="personalStash" :amount="character.stashGold" />
        </div>
      </div>
      <!-- archived character: put it back in the active characters, from each tab -->
      <button v-if="character.archived && !readOnly" class="primary restore" @click="restore">
        <ButtonIcon name="toActive" />
        {{ t('detail.backToActiveCharacters') }}
      </button>
      <slot name="actions" />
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

    <!-- what acts on the tab, above its columns: at the same place on each tab, whatever their width -->
    <div
      v-if="shownTab === 'overview' || shownTab === 'skills' || shownExperience || offersWeaponSets"
      class="sheet-bar"
    >
      <template v-if="shownTab === 'overview'">
        <MoveMenu
          v-if="!readOnly"
          :refs="refs"
          :folders="folders"
          :label="character.archived ? t('move.to') : t('move.archiveTo')"
          @moved="emit('close')"
        />
        <input v-model="filter" type="search" :placeholder="t('detail.filter')" class="filter" />
      </template>
      <div v-if="shownExperience" class="character-xp">
        <ExperienceBar
          :level="character.level"
          :experience="shownExperience.experience"
          :level-experience="shownExperience.levelExperience"
          :next-level-experience="shownExperience.nextLevelExperience"
        />
      </div>
      <p v-if="shownTab === 'skills'" class="help-line">{{ t('skills.detail.pick') }}</p>
      <!-- it keeps its place while a character is read: the set in hand is not known yet -->
      <ViewSelector
        v-if="offersWeaponSets"
        v-model="weaponSet"
        class="weapon-set"
        :style="{ visibility: loading ? 'hidden' : undefined }"
        :label="t('layout.weaponSets')"
        show-label
        :options="weaponSetOptions()"
      />
    </div>

    <!-- the tab and, on its right, its side window over the full height; narrow sheet: the window under the tab. One
         column without a side window; the Items tab docks the card of its item itself -->
    <div
      ref="body"
      class="body"
      :class="{
        whole: !hasSide,
        'beside-trees': shownTab === 'skills',
        'own-scroll': shownTab === 'items',
      }"
    >
      <div ref="tabsColumn" class="tabs-column">
        <!-- bar of the selection of items to move: above the tab, whatever it is -->
        <MoveSelectionBar v-if="!readOnly" />
        <SheetItems
          v-if="shownTab === 'items'"
          v-model:filter="filter"
          :items="items"
          :loading="loading"
          :is-collapsed="isCollapsed"
          :selected="docked"
          :wearer="docked ? wearerOf(docked) : undefined"
          :portrait="false"
          :read-only="readOnly"
          @select="selected = $event"
          @close="closeDocked"
          @toggle-group="toggleGroup"
        />
        <div v-else-if="loading" class="tab-panel" role="tabpanel">
          <div class="empty">{{ t('loading') }}</div>
        </div>
        <SheetOverview
          v-else-if="shownTab === 'overview'"
          :weapon-set="weaponSet"
          v-model:highlight="highlight"
          :filter="filter"
          :character="character"
          :mule="mule"
          :items="items"
          :hidden-cells="hiddenCells"
          :hidden-items="hiddenItems"
          :stats="stats"
          :mercenary-stats="mercenaryStats"
          :skill-cards="skillCards"
          :selected-id="selected?.id"
          :read-only="readOnly"
          @select="selected = $event"
        />
        <SheetCharacter
          v-else-if="shownTab === 'character'"
          :weapon-set="weaponSet"
          :character="character"
          :mule="mule"
          :stats="characterTabStats"
          :items="items"
          :hidden-items="hiddenItems"
          :selected-id="selected?.id"
          :read-only="readOnly"
          :exchanged="exchanged"
          @select="selected = $event"
          @pick="selectItem"
          @exchange="exchangeWeapons"
        >
          <template v-if="characterTabCards" #skills>
            <SelectedSkills
              :cards="characterTabCards"
              :back="skillsChanged ? t('selectedSkills.reset') : null"
              :back-hint="t('selectedSkills.resetHint')"
              :enchanted="isEnchanted(characterTabStats!.timedSkills[weaponSet])"
              :attack="attackDamage(characterTabStats!, weaponSet)"
              @choose="chooseSkillOf"
              @reset="forgetSkills"
              @pick="selectItem"
            />
          </template>
          <template #counted>
            <AuraChoice
              :options="auras"
              :mode="mode"
              :character-id="character.id"
              :weapon-set="weaponSet"
              :character-name="character.name"
              :mercenary-name="mercenary?.name"
              @change="chooseAuras"
            />
            <TimedSkillChoice
              :options="characterTabStats!.timedSkills[weaponSet]"
              :mode="mode"
              :character-id="character.id"
              :weapon-set="weaponSet"
              @change="readSkills"
            />
          </template>
        </SheetCharacter>
        <!-- Skills: the three trees of the class and the skills of the items, for the weapon set shown -->
        <div v-else-if="shownTab === 'skills'" class="tab-panel" role="tabpanel">
          <SkillTreesPanel
            :weapon-set="weaponSet"
            :skills="skills"
            :selected-id="selectedSkill"
            @select="selectedSkill = $event"
          />
        </div>
        <!-- Quests and waypoints: one or the other, by act -->
        <div v-else-if="shownTab === 'quests'" class="tab-panel" role="tabpanel">
          <QuestsPanel
            v-model:view="questView"
            :quests="quests"
            :selected-id="selectedQuest"
            @select="selectedQuest = $event"
          />
        </div>
        <SheetMercenary
          v-else
          :weapon-set="weaponSet"
          :character="character"
          :mule="mule"
          :mercenary="mercenary"
          :stats="mercenaryStats"
          :items="items"
          :selected-id="selected?.id"
          :read-only="readOnly"
          @select="selected = $event"
          @pick="selectItem"
        >
          <template v-if="mercenarySkills" #skills>
            <SelectedSkills
              :cards="mercenarySkillCards(mercenarySkills, weaponSet)"
              :back="
                mercenarySkills.attack.skillId === mercenarySkills.attack.defaultSkillId
                  ? null
                  : t('selectedSkills.resetMercenary')
              "
              @choose="(_, skillId) => chooseSkillOfMercenary(skillId)"
              @reset="chooseSkillOfMercenary(mercenarySkills.attack.defaultSkillId)"
              @pick="selectItem"
            />
          </template>
          <template #counted>
            <AuraChoice
              :options="auras"
              :mode="mode"
              :character-id="character.id"
              :weapon-set="weaponSet"
              :character-name="character.name"
              :mercenary-name="mercenary?.name"
              mercenary
              @change="chooseAuras"
            />
            <TimedSkillChoice
              :options="stats!.timedSkills[weaponSet]"
              :mode="mode"
              :character-id="character.id"
              :weapon-set="weaponSet"
              mercenary
              @change="readSkills"
            />
            <TimedSkillChoice
              :options="stats!.mercenaryTimedSkills"
              :mode="mode"
              :character-id="character.id"
              :weapon-set="weaponSet"
              what="mercenaryTimedSkills"
              @change="readSkills"
            />
          </template>
        </SheetMercenary>
      </div>
      <!-- not while another character is read: the layout beside which they float is not there. Another tab draws them
           again: each one finds its place beside the layout of that tab -->
      <div v-if="floats && !loading" :key="shownTab" class="item-cards">
        <ItemCardColumn
          v-for="card in cards"
          :key="card.item.id"
          class="item-card"
          :item="card.item.item"
          :item-id="card.item.id"
          :place="card.item"
          :wearer="wearerOf(card.item)"
          :read-only="readOnly"
          floating
          v-bind="bindCard(card)"
        />
      </div>
      <div v-if="hasSide" class="preview-column">
        <!-- on the quests tab, their summary or the chosen quest; on the skills tab, the chosen skill or their summary;
             on the mercenary tab, its auras then the chosen one -->
        <div ref="preview" class="preview">
          <QuestDetails
            v-if="shownTab === 'quests'"
            :quests="quests"
            :selected-id="selectedQuest"
            :view="questView"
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
          <template v-else>
            <MercenaryAuras
              :auras="mercenary!.auras"
              :selected-id="selectedAura"
              @pick="selectItem"
              @select="selectedAura = $event"
            />
            <SkillDetails
              v-if="chosenAura"
              class="aura-detail"
              :skill="chosenAura"
              @back="selectedAura = null"
              @pick="selectItem"
            />
          </template>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* the whole sheet scrolls when it is taller than the window, except in the Items tab; query container (cqh): the side
   window, stuck at the top, never exceeds the visible part */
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
  /* only for an element of the full width in the slot `actions`: the title gives up its room first */
  flex-wrap: wrap;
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
   than reducing the name and the badges to less than half of the width. The 25 px are its icon and the gap after it */
.restore {
  flex: 0 1 auto;
  max-width: calc(40% + 25px);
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
.files {
  font-size: 12px;
}
.partial {
  margin: 0;
}
.body {
  /* the floating cards count their place from here */
  position: relative;
  /* side window of Skills, Quests and waypoints, Mercenary: narrow, at the same width in every window */
  --preview-width: 250px;
  --column-gap: 32px;
  /* all the free height of the sheet, never less than its content: in a window that is too low, the whole sheet
     scrolls */
  flex: 1 0 auto;
  display: grid;
  /* on the left, the tab takes all the width left by the side window, on the right, over the full height */
  grid-template-columns: minmax(0, 1fr) var(--preview-width);
  column-gap: var(--column-gap);
}
/* no side window (Overview, Character, Items, Mercenary without an aura): the tab takes its room */
.body.whole {
  grid-template-columns: minmax(0, 1fr);
}
/* Items tab: exactly the height left by the header, which stays in view; the list and the card of the item scroll apart
   in it. In a very low window, it keeps the filter, its gap (48 px) and the smallest list, and the whole sheet
   scrolls */
.body.own-scroll {
  flex: 1 1 0;
  grid-template-rows: minmax(0, 1fr);
  align-content: stretch;
  min-height: calc(var(--list-min-height) + 48px);
}
/* Skills tab: the trees take the room of a wide gap */
.body.beside-trees {
  --column-gap: 16px;
}
/* floating item cards, above the grids and below the menus and the windows: an empty box in the corner of
   the body. The place and the order of each card are computed (floatingCards.ts) */
.item-cards {
  position: absolute;
  z-index: 5;
  top: 0;
  left: 0;
}
.item-card {
  position: absolute;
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
/* tabs at the sizes of the mockup. The letters of the six French tabs take 734 px: their twelve sides share what is
   left of the sheet, from 4 to 12 px each, so that they hold on one line (100cqi counts the 10 px of the scroll bar,
   hence 749 px). Narrower than 800 px, the small size of the mockup (below): about 540 px in English, one line in a
   window of 1100 px (552 px); 680 px in French, two lines there */
.subtabs {
  --tab-side: clamp(4px, calc((100cqi - 749px) / 12), 12px);
}
/* bar under the tabs: on the Overview, the move of the character then the filter; on the Character tab, its experience;
   on the Skills tab, the help sentence; the choice of the weapon set at its right end, on each tab */
.sheet-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 8px;
}
.filter {
  flex: 0 1 220px;
  min-width: 160px;
}
/* it wraps on two lines rather than pushing the weapon set to the next one */
.sheet-bar > .help-line {
  flex: 1 1 240px;
}
/* level and experience bar of the character: at the width and in the font of the card of the mercenary */
.character-xp {
  flex: 0 1 460px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 13px;
}
.weapon-set {
  margin-left: auto;
}
.tab-panel {
  flex: 1 0 auto;
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}
/* the column of the side window takes the height of its row without enlarging it (contain: size); the window sticks to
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
/* detail of an aura, under the panel of the auras */
.aura-detail {
  margin-top: 10px;
}
/* Skills tab: the side window stays at the side while the columns of the trees have 76 px (three trees of 242 px); in a
   narrower sheet, it goes under the trees, which take the whole width. 724 + 16 + 250 + 10 px of scroll bar */
@container (width < 1000px) {
  .body.beside-trees {
    grid-template-columns: minmax(0, 1fr);
    align-content: start;
    row-gap: 14px;
  }
  .beside-trees > .preview-column {
    contain: none;
  }
  .beside-trees .preview {
    position: static;
    max-height: none;
  }
}
/* narrow sheet: one column, the side window under the tab, over the full width, as in the mockup, at the width under
   which the tabs take their small size. The Items tab keeps its card beside its list (SheetItems) */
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
@media (max-width: 1300px) {
  .item-card {
    width: 268px;
  }
}
@media (max-width: 1200px) {
  .body {
    --column-gap: 14px;
  }
  .detail {
    padding-inline: 10px;
  }
}
</style>
