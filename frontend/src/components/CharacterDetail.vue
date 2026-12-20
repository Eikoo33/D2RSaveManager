<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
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
import { formatDate, formatNumber, t } from '../i18n'
import { normalizeSearchText } from '../searchText'
import { moveCharacters } from '../dialogs'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemTooltip, { type Wearer } from './ItemTooltip.vue'
import ItemSize from './ItemSize.vue'
import CharacterLayout from './CharacterLayout.vue'
import FreeSpacePanel from './FreeSpacePanel.vue'
import type { Spot } from '../freeSpace'
import ItemTypeIcon from './ItemTypeIcon.vue'
import ItemBadges from './ItemBadges.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'
import RunewordPanel from './RunewordPanel.vue'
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
  /** objet à sélectionner (navigation depuis un autre écran) */
  focus?: { itemId: string; seq: number } | null
  /**
   * jour d'une copie de sauvegarde (`AAAAMMJJ`) : la fiche est alors celle du personnage dans cette copie, en lecture
   * seule (aucun déplacement, aucun tampon, aucun lien vers les sauvegardes)
   */
  backupDay?: string
}>()
const emit = defineEmits<{ close: [] }>()

/**
 * fiche d'une copie de sauvegarde : rien n'écrit ni ne déplace, et rien ne touche la sélection ni le tampon, dont les
 * objets sont ceux des sauvegardes (un objet de la copie peut avoir l'id d'un objet du personnage des sauvegardes)
 */
const readOnly = !!props.backupDay

const items = ref<ItemRecord[]>([])
/** sources charmes colorées dans les compositions des onglets (statistiques, compétences), d'après ces objets */
provideSourceTones(items)
/** cases des grilles prises par des objets cachés (objets divers non listés) */
const hiddenCells = ref<OccupiedCells[]>([])
/** objets cachés des grilles et de l'équipement : dans les layouts seulement, jamais dans la liste */
const hiddenItems = ref<ItemRecord[]>([])
/** groupes « un seul par inventaire » que l'inventaire contient plusieurs fois */
const carryConflicts = ref<CarryConflict[]>([])
/**
 * statistiques du personnage et de son mercenaire (aucune avant la première lecture) : montrées dans leurs blocs, et
 * leurs exigences non remplies en rouge sur la fiche d'un objet
 */
const stats = ref<CharacterStats | null>(null)
const mercenaryStats = ref<MercenaryStats | null>(null)
/** identité du mercenaire (nom, type, expérience) : la carte en tête de son bloc */
const mercenary = ref<MercenaryInfo | null>(null)
/** expérience du personnage : son niveau et sa barre en tête de l'onglet Personnage */
const experience = ref<CharacterExperience | null>(null)
/** quêtes et points de passage, par acte : l'onglet Quêtes et points de passage */
const quests = ref<QuestAct[]>([])
/** arbres de compétences et compétences des objets : l'onglet Compétences */
const skills = ref<SkillTrees>({ trees: [], itemSkills: [], bonuses: [[], []] })
/** jeu d'armes affiché par le layout (0 = I, 1 = II) : ses statistiques avec objets, sa force et sa dextérité */
const weaponSet = ref(0)
const loading = ref(false)
/** personnage dont le nom correspond au motif des mules */
const mule = computed(() => isMule(props.character.name))
const selected = ref<ItemRecord | null>(null)
/** emplacements libres survolés dans le bandeau de place libre, montrés en vert dans le layout */
const highlight = ref<Spot[]>([])
const filter = ref('')

// bouton et marque du tampon, boutons des favoris (★ et +) sur chaque ligne ; aucun sur une copie de sauvegarde
if (!readOnly) {
  followBuffer()
  followFavourites()
}

/** fiche du personnage : celle de la copie de sauvegarde, ou celle des sauvegardes */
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

// le parent remplace l'objet personnage à chaque rechargement (ou ferme le panneau s'il a été déplacé)
watch(() => props.character, load, { immediate: true })

const ORDER = ['equipped', 'mercenary', 'inventory', 'belt', 'cube', 'stash', 'corpse', 'golem', 'cursor', 'other']
const groupLabel = (k: string) => t(`group.${k}` as Parameters<typeof t>[0])

/** seconde rangée des onglets Personnage et Mercenaire, sous la poupée et les statistiques : les résistances et les
 * autres côte à côte */
const STAT_ROW = ['resistances', 'others'] as const

/** bloc du mercenaire : le personnage en a un (identité, statistiques, poupée) ou des objets de mercenaire */
const showMercenary = computed(
  () =>
    !!mercenary.value ||
    !!mercenaryStats.value ||
    props.character.hasMercenary ||
    items.value.some((r) => r.location === 'mercenary'),
)

type Tab = 'overview' | 'character' | 'mercenary' | 'skills' | 'quests' | 'items'
/** onglet choisi : la vue globale à l'ouverture de la fiche et à chaque changement de personnage (non retenu) */
const tab = ref<Tab>('overview')
/**
 * onglets proposés : celui du mercenaire seulement quand il a un bloc, ceux des compétences et des quêtes sauf pour une
 * mule
 */
const tabs = computed<Tab[]>(() => [
  'overview',
  'character',
  ...(showMercenary.value ? ['mercenary' as const] : []),
  ...(mule.value ? [] : ['skills' as const, 'quests' as const]),
  'items',
])
/**
 * onglet affiché : la vue globale à la place d'un onglet qui n'est plus proposé (mercenaire disparu, personnage devenu
 * une mule)
 */
const shownTab = computed(() => (tabs.value.includes(tab.value) ? tab.value : 'overview'))
/**
 * quête choisie dans l'onglet Quêtes et points de passage, détaillée dans la colonne de droite (le résumé si aucune) ;
 * oubliée en quittant l'onglet, donc aussi au changement de personnage (retour à la Vue globale)
 */
const selectedQuest = ref<string | null>(null)
/**
 * compétence choisie dans l'onglet Compétences, détaillée dans la colonne de droite (le résumé des compétences si
 * aucune), par sa clé (`skillKey`) ; oubliée en quittant l'onglet, comme la quête choisie
 */
const selectedSkill = ref<string | null>(null)
/**
 * aura des objets du mercenaire choisie dans son onglet, détaillée dans la colonne de droite à la place de la fiche de
 * l'objet, par son identifiant (`MercenaryAura.skill`) ; oubliée en quittant l'onglet, comme la compétence choisie
 */
const selectedAura = ref<string | null>(null)
watch(shownTab, () => {
  selectedQuest.value = null
  selectedSkill.value = null
  selectedAura.value = null
})
/**
 * compétence choisie cherchée dans la fiche lue (une relecture la suit) avec son arbre, nul pour une compétence ou une
 * aura des objets ; aucune si elle n'y est plus : la colonne revient au résumé
 */
const chosenSkill = computed(() => {
  for (const tree of skills.value.trees) {
    const skill = tree.skills.find((s) => skillKey(s) === selectedSkill.value)
    if (skill) return { skill, tree }
  }
  const skill = skills.value.itemSkills.find((s) => skillKey(s) === selectedSkill.value)
  return skill ? { skill, tree: null } : null
})

/** aura choisie cherchée dans la fiche lue (une relecture la suit) ; aucune si elle ou le mercenaire n'y est plus */
const chosenAura = computed(() => mercenary.value?.auras.find((a) => a.skill === selectedAura.value))

// groupes repliés, choix retenu à part pour les mules : par défaut la ceinture, et aussi l'équipement pour une mule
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
 * montre un objet de la fiche : le sélectionne, affiche l'onglet de la liste, déplie son groupe et l'amène à l'écran ;
 * faux s'il n'est pas (encore) dans la liste. Chemin commun de l'objet demandé par un autre écran (`focus`) et de
 * celui cliqué dans la colonne de l'onglet Compétences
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

/** montre l'objet demandé par un autre écran, une seule fois par demande, une fois les objets lus */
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

/** objets des groupes dépliés, dans l'ordre affiché, pour la navigation au clavier */
const navigable = computed(() => groups.value.flatMap((g) => (isCollapsed(g.key) ? [] : g.items)))
const listEl = ref<HTMLElement | null>(null)

/** flèches haut / bas, écoutées sur l'onglet Objets seul, filtre compris ; « Déplacer vers… » garde les siennes */
const onKey = useListKeys(() => navigable.value, selected, listEl, '.item.sel')

/**
 * porteur de l'objet sélectionné : le mercenaire pour ses objets (sans classe ; aucun sans ses statistiques), sinon le
 * personnage avec le jeu d'armes affiché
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

/** aura choisie dans le panneau des auras du mercenaire (nulle : retour) : l'objet choisi ne l'est plus */
function chooseAura(skill: string | null) {
  selectedAura.value = skill
  selected.value = null
}

/** objet choisi sur la poupée du mercenaire : sa fiche à droite, à la place de l'aura choisie */
function selectMercenaryItem(r: ItemRecord) {
  selected.value = r
  selectedAura.value = null
}

/** objet du mercenaire cliqué dans le panneau de ses auras ou dans le détail d'une aura : choisi sur sa poupée */
const selectItem = (itemId: string) => selectMercenaryItem(items.value.find((r) => r.id === itemId)!)

/** vrai si un objet de cette liste est choisi : toutes ses cases restent alors visibles */
const checking = computed(() => !readOnly && items.value.some((r) => isPicked(r.id)))

/** Ctrl+clic sur un objet qu'on peut déplacer : le choisit ou le retire, sans l'afficher ; sinon, l'affiche */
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
        <h2 :style="{ color: classColor(character.classId) }">{{ character.name }}</h2>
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
          <span class="badge">{{ t('detail.goldCharacter', { gold: formatNumber(character.gold) }) }}</span>
          <span class="badge">{{ t('detail.goldStash', { gold: formatNumber(character.stashGold) }) }}</span>
        </div>
      </div>
      <!-- personnage archivé : le remettre dans les personnages ou les mules actifs, depuis chaque onglet -->
      <button v-if="character.archived && !readOnly" class="primary restore" @click="restore">
        {{ t(mule ? 'detail.backToActiveMules' : 'detail.backToActiveCharacters') }}
      </button>
      <!-- hardcore : le bandeau rouge du jeu, suspendu au bord haut de la fiche, à gauche de ✕ -->
      <HardcoreBanner v-if="character.hardcore" />
      <button class="ghost close" :title="t('close')" @click="emit('close')">✕</button>
    </header>

    <p v-if="character.error" class="partial error-text">{{ t('detail.partial', { error: character.error }) }}</p>
    <CarryConflicts :conflicts="carryConflicts" :items="items" />

    <div class="files faint">
      {{ t('detail.files', { files: character.files.join(', '), date: formatDate(character.lastModified) }) }}
    </div>

    <!-- deux colonnes : les onglets à gauche ; fiche de l'objet à droite, sur toute la hauteur -->
    <div class="body">
      <div class="tabs-column">
        <div class="tabs" role="tablist">
          <button
            v-for="k in tabs"
            :key="k"
            type="button"
            role="tab"
            :class="{ on: shownTab === k }"
            :aria-selected="shownTab === k"
            @click="tab = k"
          >
            {{ t(`detail.tab.${k}`) }}
          </button>
        </div>
        <!-- barre de la sélection d'objets à déplacer : sous les onglets, quel que soit l'onglet -->
        <MoveSelectionBar v-if="!readOnly" />
        <!-- Objets : barre d'actions (déplacer, filtre) puis la liste par groupe -->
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
                :class="{ picked: !readOnly && isPicked(r.id) }"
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
        <!-- Vue globale, en trois colonnes comme l'onglet Transfert : les poupées (celle du mercenaire sous celle du
             personnage, aucune pour une mule), l'inventaire et le cube, le coffre personnel ; la place libre d'une
             mule au-dessus -->
        <div v-else-if="shownTab === 'overview'" class="tab-panel" role="tabpanel">
          <FreeSpacePanel v-if="mule" :items="items" :hidden="hiddenCells" @highlight="highlight = $event" />
          <CharacterLayout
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
        <!-- Personnage : son niveau et sa barre d'expérience, puis sa poupée (aucune pour une mule) et ses
             statistiques, puis dessous ses résistances et les autres côte à côte -->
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
        <!-- Compétences : les trois arbres de la classe et les compétences des objets, pour le jeu d'armes affiché -->
        <div v-else-if="shownTab === 'skills'" class="tab-panel" role="tabpanel">
          <SkillTreesPanel
            v-model:weapon-set="weaponSet"
            :skills="skills"
            :selected-id="selectedSkill"
            @select="selectedSkill = $event"
          />
        </div>
        <!-- Quêtes et points de passage : la grille des quêtes par acte, puis celle des points de passage -->
        <div v-else-if="shownTab === 'quests'" class="tab-panel" role="tabpanel">
          <QuestsPanel :quests="quests" :selected-id="selectedQuest" @select="selectedQuest = $event" />
        </div>
        <!-- Mercenaire, disposé comme l'onglet Personnage : sa carte, sa poupée (aucune pour une mule) et ses
             statistiques principales (avec sa défense et ses dégâts), dessous ses résistances et les autres, puis les
             auras de ses objets -->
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
              <!-- auras de ses objets sous les deux rangées de statistiques, à la largeur de la plus large -->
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
      <div class="preview-column">
        <!-- sur l'onglet des quêtes, leur résumé ou la quête choisie ; sur celui des compétences, la compétence
             choisie ou leur résumé, jamais la fiche d'un objet ; sur celui du mercenaire, l'aura choisie ; ailleurs,
             la fiche de l'objet choisi -->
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
          <template v-else-if="selected">
            <ItemTooltip :item="selected.item" :wearer="wearer" />
            <ItemSize :item="selected.item" />
            <ItemFavouriteLists v-if="!readOnly" :item-id="selected.id" />
            <!-- ensembles et exemplaires des uniques : ceux des sauvegardes, sans lien vers eux pour une copie -->
            <SetPanel :item="selected.item" :item-id="selected.id" :read-only="readOnly" />
            <UniquePanel :item="selected.item" :item-id="selected.id" :read-only="readOnly" />
            <RunewordPanel :item="selected.item" :item-id="selected.id" :read-only="readOnly" />
          </template>
          <!-- invitation à choisir un objet -->
          <div v-else class="empty faint">{{ t('detail.pick') }}</div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* la fiche défile en entier quand elle dépasse la hauteur de la fenêtre ; conteneur de requête (cqh) : la fiche de
   l'objet, collée en haut, ne dépasse jamais la partie visible */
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
  border-radius: 10px;
  border: 2px solid var(--border-strong);
  object-fit: cover;
  background: #000;
  box-shadow: 0 4px 14px rgba(0, 0, 0, 0.45);
}
.portrait.abbr {
  display: grid;
  place-items: center;
  font-family: Georgia, serif;
  font-size: 26px;
  font-weight: 700;
  background: radial-gradient(circle at 30% 30%, #3a2d20, #19140f);
}
.title {
  flex: 1;
  min-width: 0;
}
/* bouton d'un archivé, à droite du titre : dans un en-tête étroit, son libellé passe sur deux lignes plutôt que de
   réduire le nom et les pastilles à moins de la moitié de la largeur */
.restore {
  flex: 0 1 auto;
  max-width: 40%;
}
/* collé au bord haut de la fiche (son padding haut est de 16 px) */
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
/* sous les pastilles d'état, l'écart entre les deux lignes reste celui du gap */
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
  --preview-width: 360px;
  --column-gap: 32px;
  /* toute la hauteur libre de la fiche, jamais moins que son contenu (la liste comptant pour --list-min-height) :
     dans une fenêtre trop basse, c'est la fiche entière qui défile */
  flex: 1 0 auto;
  display: grid;
  /* à gauche, les onglets prennent toute la largeur que laisse la fiche de l'objet ; celle-ci, à droite, sur toute
     la hauteur, de largeur bornée comme l'aperçu de l'onglet Objets */
  grid-template-columns: minmax(0, 1fr) var(--preview-width);
  column-gap: var(--column-gap);
}
/* de haut en bas : barre d'onglets, barre de sélection, panneau de l'onglet (qui prend le reste de la hauteur) */
.tabs-column {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}
/* barre d'onglets : le style des onglets de l'en-tête de l'application */
.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}
.tabs button {
  background: transparent;
  border: 1px solid transparent;
  padding: 6px 14px;
  color: var(--muted);
}
.tabs button.on {
  color: var(--gold);
  border-color: var(--border-strong);
  background: var(--panel-3);
}
.tab-panel {
  flex: 1 0 auto;
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}
/* largeur idéale de la poupée de chaque porteur : chaque colonne de panneaux à sa largeur maximale (cases de 34 px,
   plus le cadre du panneau : max-width de CharacterLayout). Les colonnes ont une flex-basis fixée (le cadre), donc
   cette largeur ne compte que pour la largeur max-content de la poupée (flex-basis: auto dans .wearer-body et la vue
   globale) ; sans elle, ce serait la largeur minimale des colonnes (cases de 18 px) */
.wearer-doll :deep(.column) {
  width: 100vw;
}
/* 12 px à droite : la barre de défilement ne touche pas le bouton du tampon ; sa hauteur est le reste de l'onglet
   (--list-min-height au moins), jamais celle de son contenu (contain: size), sans quoi la fiche s'allongerait de toute
   la liste */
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
  font-family: inherit;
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
/* la ligne entière (case, objet, bouton du tampon) porte le cadre : survol, sélection, objet coché */
.row {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0 4px;
  border: 1px solid transparent;
  border-radius: 6px;
}
.row .item,
.row .item:hover:not(:disabled) {
  min-width: 0;
  border: 0;
  background: transparent;
}
/* case de sélection, ou sa place vide pour garder les lignes alignées */
.pick {
  flex: none;
  width: 16px;
  margin: 0;
}
.row:hover {
  background: var(--panel-3);
}
.row:has(> .item.sel) {
  background: #2a2118;
}
.row:has(> .item.sel):not(.picked) {
  border-color: var(--gold-dim);
}
.row.picked {
  border-color: var(--gold);
}
.small {
  font-size: 12px;
}
/* la colonne de la fiche de l'objet prend la hauteur de ses rangées sans les agrandir (contain: size) ; la fiche y
   colle en haut de la partie visible quand la fiche entière défile, et défile en elle-même si elle est plus longue */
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
/* poupée puis statistiques, côte à côte quand le bloc le permet ; la poupée à sa largeur idéale (cases de 34 px),
   réduite jusqu'à des cases de 18 px avant que les statistiques passent dessous */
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
/* onglet Mercenaire : ses deux rangées de statistiques et les auras de ses objets dessous, dans un bloc à la largeur
   de la plus large rangée : les auras vont du bord gauche de la poupée au bord droit des statistiques, jamais au-delà.
   Largeurs explicites par palier de l'onglet (une largeur fit-content compterait les résistances, flex: 0 1 440px, à
   leur largeur de contenu, et le bloc trop étroit ferait passer les autres sous les résistances) : par défaut, la
   seconde rangée, résistances (440 px) + écart (16 px) + autres (340 px), soit 796 px, ou l'onglet s'il est plus
   étroit */
.mercenary {
  container: merc-wearer / inline-size;
}
.merc-body {
  width: min(100%, 796px);
}
/* plus étroit, la seconde rangée passe à la ligne (résistances, puis autres dessous) : le bloc est borné à la première
   rangée, la poupée à sa largeur idéale (six colonnes de cases de 34 px et son cadre, 230 px) + écart (16 px) +
   statistiques (340 px), soit 586 px ; sans poupée (mule), aux résistances (440 px), plus larges que les
   statistiques */
@container merc-wearer (width < 796px) {
  .merc-body {
    width: min(100%, 586px);
  }
  .merc-body:not(:has(.wearer-doll)) {
    width: min(100%, 440px);
  }
}
/* plus étroit encore, la première rangée passe à la ligne elle aussi (poupée, puis statistiques dessous) : la plus
   large colonne est alors celle des résistances (440 px, plus larges que la poupée, même à huit colonnes : 298 px), le
   bloc y est borné, avec ou sans poupée ; plus étroit que 440 px, il remplit l'onglet. Après la règle précédente, pour
   l'emporter sur elle à spécificité égale */
@container merc-wearer (width < 586px) {
  .merc-body {
    width: min(100%, 440px);
  }
}
/* auras des objets du mercenaire : séparées de la rangée poupée + statistiques comme deux rangées de statistiques */
.merc-auras-row {
  margin-top: 12px;
}
/* niveau et barre d'expérience du personnage, en tête de son onglet : à la largeur et dans la police de la carte du
   mercenaire */
.character-xp {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-width: 460px;
  margin-bottom: 10px;
  font-size: 13px;
}
/* onglets Personnage et Mercenaire : colonnes de statistiques de largeur fixe, alignées à gauche et sans étirement,
   pour que les valeurs « Base » / « Avec objets » restent près de leurs libellés sur une fenêtre large ; elles passent
   à la ligne l'une sous l'autre, et ne rétrécissent que si l'onglet est plus étroit qu'elles (seules sur leur ligne) */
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
/* seconde rangée des onglets Personnage et Mercenaire (résistances et autres), sur toute leur largeur : séparée de
   la première comme deux colonnes passées à la ligne (écart vertical de .stats-columns) */
.stats-row {
  margin-top: 12px;
}
@media (max-width: 1200px) {
  .body {
    --preview-width: 300px;
    --column-gap: 20px;
  }
}
</style>
