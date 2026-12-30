/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type AuraOption,
  type CharacterDetail as Sheet,
  type CharacterInfo,
  type ItemAura,
  type FolderInfo,
  type GameMode,
  type ItemRecord,
  type MercenaryInfo,
  type MercenarySkills,
  type MercenaryStats,
  type SheetChoice,
  type Status,
  type TimedSkillOption,
} from '../../api'
import {
  CHARACTER,
  STATS,
  EMPTY_SHEET,
  buffered,
  resetSheet,
  layoutPart,
  overviewLayout,
  tabLabels,
  tabButton,
  currentTab,
  openTab,
  tabPanel,
  STUBS,
  full,
  ITEMS,
  SECOND_WEAPON,
  weaponSetChoice,
  chooseWeaponSet,
  sheet,
  overview,
  type W,
  text,
  groupTitles,
  listed,
  groupButton,
  tooltipItem,
  WEARER_STATS,
  MERC,
  INFO,
  MERC_ITEM,
  WITH_MERC,
  type Answer,
  answer,
  wearer,
  columns,
  combat,
  rows,
  strength,
} from '../../characterSheet.fixture'
import { auraChoice, switchAura } from '../../auraChoice'
import { switchTimedSkill, timedSkillChoice } from '../../timedSkillChoice'
import { BATTLE_ORDERS, CONCENTRATE, ENCHANT, SHOUT, TREACHERY_FADE } from '../../timedSkills.fixture'
import {
  ATTACK,
  damageLine,
  HOLY_SHOCK,
  mercenarySkill,
  mercenarySkills,
  MIGHT,
  poisonLine,
  skillButton,
  skillHit,
  skillValues,
  SMITE,
  usableSkill,
} from '../../selectedSkills.fixture'
import { chooseMercenarySkill, chooseSkill, skillChoice } from '../../skillChoice'
import {
  advancedLine,
  breakdown,
  detailedValue,
  statsWithSkills,
  statValues,
  TWO_WEAPONS,
} from '../../statValues.fixture'
import { favourites } from '../../favourites'
import { moveBuffer } from '../../moveBuffer'
import { store } from '../../store'
import { clearPicks, pickCount, togglePick } from '../../selection'
import { CLASS_IMAGE } from '../../classIcons'
import CharacterDetail from './CharacterDetail.vue'
import ButtonIcon from '../common/ButtonIcon.vue'
import FolderBadge from '../common/owner/FolderBadge.vue'

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)

beforeEach(resetSheet)

async function detail() {
  const w = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] } })
  await flushPromises()
  return w
}

const badges = (w: Awaited<ReturnType<typeof detail>>) => w.findAll('header .badges .badge').map((b) => b.text())
/** gold lines of the header, their numbers with plain spaces */
const goldLines = (w: Awaited<ReturnType<typeof detail>>) =>
  w.findAll('header .badges.gold .gold-line').map((line) => line.text().replace(/\s/g, ' '))

describe('gold of the character sheet', () => {
  it('shows apart, each with the picture of the gold, the one of the character and of its stash', async () => {
    const w = await detail()
    expect(w.findAll('header .gold-line > img:first-child').map((i) => i.attributes('alt'))).toEqual(['Gold', 'Gold'])
    expect(goldLines(w)).toEqual(['Character: 1,234', 'Personal stash: 49,756'])
  })

  it('in French', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = await detail()
    expect(goldLines(w)).toEqual(['Personnage : 1 234', 'Coffre personnel : 49 756'])
  })
})

describe('status badges of the character sheet', () => {
  const veteran = { ...CHARACTER, hardcore: true, ladder: true }

  it('in English, "Ladder"; hardcore: the banner of the top right corner, named "Hardcore"', async () => {
    const w = mount(CharacterDetail, { props: { character: veteran, folders: [] } })
    await flushPromises()
    expect(badges(w)).toEqual(expect.arrayContaining(['Ladder']))
    expect(w.get('header .hc-banner').attributes('aria-label')).toBe('Hardcore')
  })

  it('in French, the words of the game: "Extrême" and "Tournoi"', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = mount(CharacterDetail, { props: { character: veteran, folders: [] } })
    await flushPromises()
    expect(badges(w)).toEqual(expect.arrayContaining(['Tournoi']))
    expect(w.get('header .hc-banner').attributes('aria-label')).toBe('Extrême')
  })
})

describe('row of the gold', () => {
  it('puts the gold under the state badges of an archived mule, in a row of its own', async () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    const character = { ...CHARACTER, name: 'MuleA', archived: true, folder: 'old' }
    const w = mount(CharacterDetail, { props: { character, folders: [] } })
    await flushPromises()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(2)
    expect(rows[0].classes()).not.toContain('gold')
    expect(rows[0].text()).toContain('Mule')
    expect(rows[0].getComponent(FolderBadge).text()).toBe('Archived in old')
    expect(rows[0].find('.gold-line').exists()).toBe(false)
    expect(rows[1].classes()).toContain('gold')
    expect(goldLines(w)).toEqual(['Character: 1,234', 'Personal stash: 49,756'])
  })

  it('shows only the row of the gold without a state badge', async () => {
    const w = await detail()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(1)
    expect(rows[0].classes()).toContain('gold')
  })

  it('marks a character present in other folders, alone in the row of the states', async () => {
    const character = { ...CHARACTER, homonymFolders: ['old'] }
    const w = mount(CharacterDetail, { props: { character, folders: [] } })
    await flushPromises()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(2)
    const badge = rows[0].get('.badge.homonym')
    expect(badge.text()).toBe('⧉ 2 copies')
    expect(badge.attributes('title')).toBe('Also in: old')
  })
})

describe('sheet of the character', () => {
  let scrolled: Element[]

  beforeEach(() => {
    localStorage.clear()
    store.toasts.splice(0)
    scrolled = []
    Element.prototype.scrollIntoView = function (this: Element) {
      scrolled.push(this)
    }
    vi.spyOn(api, 'character').mockResolvedValue({
      items: ITEMS,
      hiddenCells: [],
      auras: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
      stats: STATS,
      mercenaryStats: null,
      skills: { trees: [], itemSkills: [], bonuses: [[], []] },
    } as never)
  })

  it('scrolls as a whole when it is taller than the window, the list keeping its own scrolling', async () => {
    const w = await sheet()
    expect(w.get('section.detail').classes()).toContain('scroll')
    expect(w.get('[role="tabpanel"] .list').classes()).toContain('scroll')
    // only the body of the Items tab is held to the height of the window
    expect(w.get('.body').classes()).toContain('own-scroll')
    await openTab(w, 'Skills')
    expect(w.get('.body').classes()).not.toContain('own-scroll')
    // the side window sticks to the top of the scrolled sheet, in its column
    expect(w.find('.body > .preview-column > .preview').exists()).toBe(true)
  })

  it('puts the tab bar across the whole sheet, under its header and above the two columns', async () => {
    const w = await sheet(CHARACTER, {}, 'Skills')
    const bar = w.get('[role="tablist"]').element
    const columns = w.get('.body').element
    expect(bar.parentElement).toBe(w.get('section.detail').element)
    // between them, what acts on the tab
    expect(bar.nextElementSibling).toBe(w.get('.sheet-bar').element)
    expect(bar.nextElementSibling!.nextElementSibling).toBe(columns)
    expect([...columns.children].map((c) => c.className)).toEqual(['tabs-column', 'preview-column'])
    const header = w.get('header').element
    expect(header.compareDocumentPosition(bar) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  describe('tabs', () => {
    const MERC_SHEET = { ...EMPTY_SHEET, items: [...ITEMS, full('Insight', 'mercenary')] }
    const WITH_MERC = { ...CHARACTER, hasMercenary: true }

    it('opens the sheet on the Overview: a single whole layout, without a list nor statistics', async () => {
      const w = await overview()
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(currentTab(w)).toBe('Overview')
      expect(w.findAll('[role="tab"]').map((b) => b.attributes('aria-selected'))).toEqual([
        'true',
        'false',
        'false',
        'false',
        'false',
      ])
      const parts = w.findAllComponents({ name: 'CharacterLayout' }).map((c) => c.props('part'))
      expect(parts).toEqual([undefined])
      expect(overviewLayout(w).props()).toMatchObject({ name: 'Azula', items: ITEMS, hasMercenary: false })
      expect(w.find('.list').exists()).toBe(false)
      expect(w.findComponent({ name: 'StatsPanel' }).exists()).toBe(false)
    })

    it('also shows the doll of the mercenary, in the same layout, and its tab', async () => {
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await overview(WITH_MERC)
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Mercenary', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(w.findAllComponents({ name: 'CharacterLayout' })).toHaveLength(1)
      expect(overviewLayout(w).props()).toMatchObject({ items: MERC_SHEET.items, hasMercenary: true })
    })

    it('shows "Loading…" during the reading, without a doll nor grids', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await overview()
      expect(tabPanel(w).text()).toBe('Loading…')
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
    })

    it('puts the filter above the list of the Items tab, and in no other tab but the Overview', async () => {
      const w = await sheet()
      const list = tabPanel(w).get('.filtered-list').element
      expect(list.firstElementChild).toBe(w.get('.actions').element)
      expect(w.get('.actions').element.nextElementSibling).toBe(w.get('.list').element)
      expect(w.find('.actions input.filter').exists()).toBe(true)
      expect(w.get('.actions .help-line').text()).toBe(
        'Tick items to move them. Click a row to see the item and where it sits.',
      )
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
      await openTab(w, 'Character')
      expect(w.find('input.filter').exists()).toBe(false)
    })

    it('shares the text of the filter between the Overview, which dims the tiles, and the Items tab', async () => {
      const w = await overview()
      expect(overviewLayout(w).props('filter')).toBe('')
      await w.get('.sheet-bar input.filter').setValue('skills')
      expect(overviewLayout(w).props('filter')).toBe('skills')
      await openTab(w, 'Items')
      expect(w.get<HTMLInputElement>('.actions input.filter').element.value).toBe('skills')
      expect(listed(w)).toEqual(['Anneau'])
      await w.get('.actions input.filter').setValue('')
      await openTab(w, 'Overview')
      expect(w.get<HTMLInputElement>('.sheet-bar input.filter').element.value).toBe('')
    })

    it('keeps the selected item when the tab changes', async () => {
      const w = await sheet()
      await w.findAll('.list .item')[2].trigger('click')
      await openTab(w, 'Overview')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Anneau' })
      expect(overviewLayout(w).props('selectedId')).toBe('Anneau')
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Anneau')
    })

    it.each(['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items'])(
      'keeps the %s tab drawn while the same character is read again',
      async (label) => {
        const quests = [{ act: 1, quests: [], waypoints: [] }]
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests } as never)
        const w = await overview()
        await openTab(w, label)
        const { innerHTML } = tabPanel(w).element
        const nodes = [...tabPanel(w).element.querySelectorAll('*')]
        expect(nodes).not.toEqual([])
        vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
        await w.setProps({ character: { ...CHARACTER } })
        expect(tabPanel(w).text()).not.toContain('Loading…')
        expect(tabPanel(w).element.innerHTML).toBe(innerHTML)
        expect([...tabPanel(w).element.querySelectorAll('*')].every((el, i) => el === nodes[i])).toBe(true)
      },
    )

    it('goes back to the Overview when another character is shown, not when the same one is read again', async () => {
      const w = await sheet()
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items')
      await w.setProps({ character: { ...CHARACTER, id: '/Bob', name: 'Bob' } })
      await flushPromises()
      expect(currentTab(w)).toBe('Overview')
    })

    it('hides the Mercenary tab without a mercenary, and goes back to the Overview if it was open', async () => {
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      expect(currentTab(w)).toBe('Mercenary')
      vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(currentTab(w)).toBe('Overview')
      expect(overviewLayout(w).exists()).toBe(true)
    })

    it('in French', async () => {
      store.status = { language: 'fr', muleRegex: '' } as Status
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await overview(WITH_MERC)
      expect(tabLabels(w)).toEqual([
        "Vue d'ensemble",
        'Personnage',
        'Mercenaire',
        'Compétences',
        'Quêtes et points de passage',
        'Objets',
      ])
    })

    describe('Skills tab', () => {
      const SKILLS = {
        trees: [{ name: 'Fire Spells', skills: [] }],
        itemSkills: [],
        bonuses: [[], []],
      }
      const skillsPanel = (w: W) => tabPanel(w).getComponent({ name: 'SkillTreesPanel' })

      it('shows the skill trees read with the sheet, for the weapon set shown', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills: SKILLS } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        expect(currentTab(w)).toBe('Skills')
        expect(w.get('.body').classes()).toEqual(['body', 'beside-trees'])
        expect(skillsPanel(w).props()).toEqual({ skills: SKILLS, weaponSet: 0, selectedId: null })
        expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
        expect(w.find('.list').exists()).toBe(false)
      })

      it('says above the trees what a click does, and what the blue and dashed levels are', async () => {
        const w = await sheet(CHARACTER, {}, 'Skills')
        expect(w.get('.sheet-bar > .help-line').text()).toBe(
          'Click a skill to see the detail of its level. Blue: raised by items. Dashed: from items only.',
        )
        await openTab(w, 'Overview')
        expect(w.find('.sheet-bar > .help-line').exists()).toBe(false)
      })

      it('shares the weapon set with the other tabs', async () => {
        const items = [...ITEMS, SECOND_WEAPON]
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items, skills: SKILLS } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        await chooseWeaponSet(w, 'II')
        expect(skillsPanel(w).props('weaponSet')).toBe(1)
        await openTab(w, 'Overview')
        expect(overviewLayout(w).props('weaponSet')).toBe(1)
      })

      /** trees with a skill, and a skill of the items */
      const BOLT = {
        id: 36,
        name: 'Fire Bolt',
        icon: 'firebolt',
        row: 1,
        column: 2,
        requiredLevel: 1,
        requires: [],
        base: 1,
        levels: [1, 1],
        sources: [[], []],
      }
      const TELEPORT = { id: 54, name: 'Teleport', icon: 'teleport', aura: false, levels: [1, 0], sources: [[], []] }
      const FIRE = { name: 'Fire Spells', skills: [BOLT] }
      const WITH_SKILLS = { trees: [FIRE], itemSkills: [TELEPORT], bonuses: [[], []] }
      const withSkills = async (skills: unknown = WITH_SKILLS) => {
        const items = [...ITEMS, SECOND_WEAPON]
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items, skills } as never)
        return sheet(CHARACTER, {}, 'Skills')
      }
      /** skill chosen in the trees */
      const choose = async (w: W, key: string | null) => {
        skillsPanel(w).vm.$emit('select', key)
        await flushPromises()
      }
      const detail = (w: W) => w.get('.preview').findComponent({ name: 'SkillDetails' })
      const summary = (w: W) => w.get('.preview').findComponent({ name: 'SkillsSummary' })

      it('without a chosen skill, the summary of the weapon set shown, never the card of the item', async () => {
        const w = await withSkills()
        await openTab(w, 'Overview')
        overviewLayout(w).vm.$emit('select', ITEMS[0])
        await flushPromises()
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(true)
        await openTab(w, 'Skills')
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(false)
        expect(w.find('.preview .empty').exists()).toBe(false)
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).props()).toEqual({ skills: WITH_SKILLS, weaponSet: 0, classId: 1 })
        await chooseWeaponSet(w, 'II')
        expect(summary(w).props('weaponSet')).toBe(1)
        await openTab(w, 'Character')
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(true)
      })

      it('a chosen skill is detailed on the right with its tree and the weapon set shown', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        expect(skillsPanel(w).props('selectedId')).toBe('tree-36')
        expect(detail(w).props()).toEqual({ skill: BOLT, tree: FIRE, weaponSet: 0 })
        expect(w.get('.preview').findComponent({ name: 'SkillsSummary' }).exists()).toBe(false)
        await chooseWeaponSet(w, 'II')
        expect(detail(w).props('weaponSet')).toBe(1)
      })

      it('a skill of the items is detailed without a tree', async () => {
        const w = await withSkills()
        await choose(w, 'item-54')
        expect(detail(w).props()).toMatchObject({ skill: TELEPORT, tree: null })
      })

      it('a skill and the aura of an item with the same id are each detailed apart', async () => {
        const bolt = { ...TELEPORT, id: 36, name: 'Fire Bolt' }
        const aura = { ...bolt, aura: true }
        const w = await withSkills({ ...WITH_SKILLS, itemSkills: [bolt, aura] })
        await choose(w, 'aura-36')
        expect(detail(w).props()).toMatchObject({ skill: aura, tree: null })
        await choose(w, 'item-36')
        expect(detail(w).props()).toMatchObject({ skill: bolt, tree: null })
        await choose(w, 'tree-36')
        expect(detail(w).props()).toMatchObject({ skill: BOLT, tree: FIRE })
      })

      it('a bonus from a charm of the sheet is coloured in the summary', async () => {
        const torch = full('Torch', 'inventory', { category: 'char', uniqueId: 400 })
        const source = (name: string, itemId: string) => ({
          kind: 'allSkills',
          value: 1,
          target: null,
          source: 'item',
          name,
          pieces: null,
          itemId,
        })
        const bonuses = [[source('Torch', 'Torch'), source('Shako', 'Shako')], []]
        vi.spyOn(api, 'character').mockResolvedValue({
          ...EMPTY_SHEET,
          items: [...ITEMS, torch],
          skills: { ...WITH_SKILLS, bonuses },
        } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        const rows = summary(w).findAll('table.bonuses tr')
        expect(rows.map((r) => r.classes('tone-torch'))).toEqual([true, false])
      })

      it('choosing it again or "Summary" goes back to the summary', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        await choose(w, null)
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).exists()).toBe(true)
        await choose(w, 'tree-36')
        detail(w).vm.$emit('back')
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).exists()).toBe(true)
        expect(skillsPanel(w).props('selectedId')).toBeNull()
      })

      it('the choice is forgotten when the tab or the character changes', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        await openTab(w, 'Items')
        await openTab(w, 'Skills')
        expect(skillsPanel(w).props('selectedId')).toBeNull()
        await choose(w, 'tree-36')
        await w.setProps({ character: { ...CHARACTER, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Skills')
        expect(skillsPanel(w).props('selectedId')).toBeNull()
      })

      it('follows the sheet read again; a skill that is gone goes back to the summary', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        const raised = { ...BOLT, levels: [3, 3] }
        vi.spyOn(api, 'character').mockResolvedValue({
          ...EMPTY_SHEET,
          items: ITEMS,
          skills: { trees: [{ ...FIRE, skills: [raised] }], itemSkills: [], bonuses: [[], []] },
        } as never)
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(detail(w).props('skill')).toEqual(raised)
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills: SKILLS } as never)
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).props('skills')).toEqual(SKILLS)
      })

      it('an item clicked in the column is shown in the Items tab, selected, its group unfolded', async () => {
        const w = await withSkills()
        summary(w).vm.$emit('pick', 'potion')
        await flushPromises()
        expect(currentTab(w)).toBe('Items')
        expect(w.get('.list .item.sel').text()).toContain('potion')
        expect(tooltipItem(w).props('item')).toMatchObject({ name: 'potion' })
        await openTab(w, 'Skills')
        await choose(w, 'tree-36')
        detail(w).vm.$emit('pick', 'Jah')
        await flushPromises()
        expect(currentTab(w)).toBe('Items')
        expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Jah' })
      })

      it('is not offered for a mule, and goes back to the Overview if it was open', async () => {
        const w = await sheet(CHARACTER, {}, 'Skills')
        store.status = { language: 'en', muleRegex: '^Azu' } as Status
        await flushPromises()
        expect(tabLabels(w)).not.toContain('Skills')
        expect(currentTab(w)).toBe('Overview')
        expect(w.findComponent({ name: 'SkillTreesPanel' }).exists()).toBe(false)
      })
    })

    describe('Quests and waypoints tab', () => {
      const QUESTS = [
        {
          act: 1,
          quests: [
            {
              id: 'a1q1',
              name: 'Den of Evil',
              difficulties: [
                { state: 'done', reward: null },
                { state: 'done', reward: null },
                { state: 'notStarted', reward: null },
              ],
            },
          ],
          waypoints: [],
        },
      ]

      it('shows the quests and the waypoints of the character read with the sheet', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        expect(currentTab(w)).toBe('Quests and Waypoints')
        expect(w.get('.body').classes()).toEqual(['body'])
        expect(tabPanel(w).getComponent({ name: 'QuestsPanel' }).props('quests')).toEqual(QUESTS)
        expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
        expect(w.find('.list').exists()).toBe(false)
      })

      /** grid of the tab and right column: the chosen quest that they receive */
      const chosen = (w: W) => [
        w.getComponent({ name: 'QuestsPanel' }).props('selectedId'),
        w.getComponent({ name: 'QuestDetails' }).props('selectedId'),
      ]
      /** quest chosen in the grid */
      const choose = async (w: W, id: string | null) => {
        w.getComponent({ name: 'QuestsPanel' }).vm.$emit('select', id)
        await flushPromises()
      }

      it('the right column shows the summary of the quests in the place of the card of the item', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        const details = w.get('.preview').getComponent({ name: 'QuestDetails' })
        expect(details.props()).toEqual({ quests: QUESTS, selectedId: null, view: 'quests' })
        expect(w.find('.preview .empty').exists()).toBe(false)
      })

      it('a quest chosen in the grid is detailed on the right, until the return to the summary', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        await choose(w, 'a1q1')
        expect(chosen(w)).toEqual(['a1q1', 'a1q1'])
        await choose(w, null)
        expect(chosen(w)).toEqual([null, null])
        await choose(w, 'a1q1')
        w.getComponent({ name: 'QuestDetails' }).vm.$emit('back')
        await flushPromises()
        expect(chosen(w)).toEqual([null, null])
      })

      it('the choice is forgotten when the tab or the character changes', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        await choose(w, 'a1q1')
        await openTab(w, 'Items')
        await openTab(w, 'Quests and Waypoints')
        expect(chosen(w)).toEqual([null, null])
        await choose(w, 'a1q1')
        await w.setProps({ character: { ...CHARACTER, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Quests and Waypoints')
        expect(chosen(w)).toEqual([null, null])
      })

      it('shows the quests or the waypoints, both columns together; another view forgets the chosen quest', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        const views = () => [
          w.getComponent({ name: 'QuestsPanel' }).props('view'),
          w.getComponent({ name: 'QuestDetails' }).props('view'),
        ]
        expect(views()).toEqual(['quests', 'quests'])
        await choose(w, 'a1q1')
        await tabPanel(w).findAll('.view-selector button')[1].trigger('click')
        expect(views()).toEqual(['waypoints', 'waypoints'])
        expect(chosen(w)).toEqual([null, null])
        // the tab opens on the quests again
        await openTab(w, 'Items')
        await openTab(w, 'Quests and Waypoints')
        expect(views()).toEqual(['quests', 'quests'])
      })

      it('is not offered for a mule, and goes back to the Overview if it was open', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        store.status = { language: 'en', muleRegex: '^Azu' } as Status
        await flushPromises()
        expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Items'])
        expect(currentTab(w)).toBe('Overview')
        expect(w.findComponent({ name: 'QuestsPanel' }).exists()).toBe(false)
      })
    })
  })

  describe('detail of a chosen skill or quest, brought into view', () => {
    const CHOICES = [
      { tab: 'Skills', panel: 'SkillTreesPanel', key: '36' },
      { tab: 'Quests and Waypoints', panel: 'QuestsPanel', key: 'a1q1' },
    ]
    const done = { state: 'done', reward: null }
    const DEN = { id: 'a1q1', name: 'Den of Evil', difficulties: [done, done, done] }
    /** opens a tab whose side window is at 600 px from the top, the tab ending at `bottom`, then chooses `key` */
    const choose = async ({ tab, panel, key }: (typeof CHOICES)[number], bottom: number) => {
      const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
      const quests = [{ act: 1, quests: [DEN], waypoints: [] }]
      vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests } as never)
      const w = await sheet(CHARACTER, {}, tab)
      w.get('.tabs-column').element.getBoundingClientRect = () => new DOMRect(0, 100, 800, bottom - 100)
      w.get('.preview-column').element.getBoundingClientRect = () => new DOMRect(0, 600, 800, 300)
      const select = async (value: string | null) => {
        w.getComponent({ name: panel }).vm.$emit('select', value)
        await flushPromises()
      }
      await select(key)
      return { w, scroll, select }
    }

    it.each(CHOICES)('$tab: under the tab, the sheet scrolls smoothly to it, no further than needed', async (choice) => {
      const { w, scroll, select } = await choose(choice, 586)
      // "nearest" leaves the sheet where it is when the whole detail is already visible
      expect(scroll.mock.calls).toEqual([[{ behavior: 'smooth', block: 'nearest' }]])
      expect(scroll.mock.contexts[0]).toBe(w.get('.preview').element)
      // back to the summary: the sheet stays where it is
      await select(null)
      expect(scroll).toHaveBeenCalledTimes(1)
    })

    it.each(CHOICES)('$tab: beside the tab, the sheet does not move', async (choice) => {
      const { scroll } = await choose(choice, 1400)
      expect(scroll).not.toHaveBeenCalled()
    })
  })

  describe('choice of the weapon set', () => {
    const BOB = { ...CHARACTER, id: '/Bob', name: 'Bob' }
    beforeEach(() => {
      answer({ mercenaryStats: MERC, items: [...ITEMS, SECOND_WEAPON] })
    })

    it('is on the right of a bar under the tabs, with its name, on each tab that depends on it', async () => {
      const w = await overview()
      for (const label of ['Overview', 'Character', 'Skills']) {
        await openTab(w, label)
        const bar = w.get('.sheet-bar').element
        // above the columns of the tab, so at the same place whatever their width
        expect(bar.previousElementSibling, label).toBe(w.get('[role="tablist"]').element)
        expect(bar.nextElementSibling, label).toBe(w.get('.body').element)
        const choice = weaponSetChoice(w)
        expect(choice.get('.selector-label').text(), label).toBe('Weapon set')
        expect(choice.findAll('button').map((b) => [b.text(), b.attributes('title')])).toEqual([
          ['I', 'Weapon set I'],
          ['II', 'Weapon set II'],
        ])
      }
      for (const label of ['Mercenary', 'Quests and Waypoints', 'Items']) {
        await openTab(w, label)
        expect(w.find('.sheet-bar').exists(), label).toBe(false)
      }
    })

    it('replaces the one of the equipment in the layouts', async () => {
      const w = await overview()
      expect(overviewLayout(w).props('hideWeaponSets')).toBe(true)
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('hideWeaponSets')).toBe(true)
    })

    it('is not shown for a mule, which has no equipment', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      expect(weaponSetChoice(await overview({ ...CHARACTER, name: 'MuleA' })).exists()).toBe(false)
    })

    it('is not shown for a save that could not be read, but is for a save read in part', async () => {
      const error = 'Unexpected end of file'
      answer({ items: [] })
      const w = await overview({ ...CHARACTER, classId: -1, error })
      const partial = await overview({ ...CHARACTER, error })
      for (const label of ['Overview', 'Character', 'Skills']) {
        await openTab(w, label)
        expect(weaponSetChoice(w).exists(), label).toBe(false)
        await openTab(partial, label)
        expect(weaponSetChoice(partial).exists(), label).toBe(true)
      }
    })

    it('leaves the help sentence of the Skills tab alone in the bar for a save that could not be read', async () => {
      answer({ items: [] })
      const w = await overview({ ...CHARACTER, classId: -1, error: 'Unexpected end of file' })
      await openTab(w, 'Skills')
      expect(w.findAll('.sheet-bar > *').map((e) => e.classes())).toEqual([['help-line']])
      await openTab(w, 'Character')
      expect(w.find('.sheet-bar').exists()).toBe(false)
    })

    it('opens on the set in hand at the last save, on each change of character', async () => {
      answer({ weaponSetInHand: 2 })
      const w = await overview()
      expect(overviewLayout(w).props('weaponSet')).toBe(1)
      answer({ weaponSetInHand: 1 })
      await w.setProps({ character: BOB })
      await flushPromises()
      expect(overviewLayout(w).props('weaponSet')).toBe(0)
      answer({ weaponSetInHand: 2 })
      await w.setProps({ character: CHARACTER })
      await flushPromises()
      expect(overviewLayout(w).props('weaponSet')).toBe(1)
    })

    it('stays on the set chosen when the same character is read again, whatever set is in hand', async () => {
      const w = await overview()
      await chooseWeaponSet(w, 'II')
      await openTab(w, 'Character')
      await openTab(w, 'Overview')
      expect(overviewLayout(w).props('weaponSet')).toBe(1)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(overviewLayout(w).props('weaponSet')).toBe(1)
      await chooseWeaponSet(w, 'I')
      answer({ weaponSetInHand: 2 })
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(overviewLayout(w).props('weaponSet')).toBe(0)
    })

    it('keeps its place without showing a set until a character is read', async () => {
      const answers: ((sheet: unknown) => void)[] = []
      const read = vi.spyOn(api, 'character')
      read.mockImplementation(() => new Promise((resolve) => answers.push(resolve as never)))
      const w = await overview()
      const visibility = () => (weaponSetChoice(w).element as HTMLElement).style.visibility
      expect(visibility()).toBe('hidden')
      answers[0]({ ...EMPTY_SHEET, weaponSetInHand: 2 })
      await flushPromises()
      expect(visibility()).toBe('')
      // read again: still shown
      await w.setProps({ character: { ...CHARACTER } })
      expect(visibility()).toBe('')
      await w.setProps({ character: BOB })
      expect(visibility()).toBe('hidden')
      // the late answer of the former character shows nothing
      answers[1]({ ...EMPTY_SHEET, weaponSetInHand: 1 })
      await flushPromises()
      expect(visibility()).toBe('hidden')
      answers[2]({ ...EMPTY_SHEET, weaponSetInHand: 2 })
      await flushPromises()
      expect(visibility()).toBe('')
      expect(overviewLayout(w).props('weaponSet')).toBe(1)
    })

    it('is the set in hand once a character that could not be read is read, the set I until then', async () => {
      answer({ weaponSetInHand: 2 })
      const w = await overview()
      vi.mocked(api.character).mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'not found'))
      await w.setProps({ character: BOB })
      await flushPromises()
      expect(overviewLayout(w).props('weaponSet')).toBe(0)
      answer({ weaponSetInHand: 2 })
      await w.setProps({ character: { ...BOB } })
      await flushPromises()
      expect(overviewLayout(w).props('weaponSet')).toBe(1)
    })

    it('is the set I for a mule saved with the set II in hand', async () => {
      store.status = { language: 'en', muleRegex: '^Azula' } as Status
      answer({ weaponSetInHand: 2 })
      expect(overviewLayout(await overview()).props('weaponSet')).toBe(0)
    })

    it('is the set I for a character that becomes a mule while the set II is shown', async () => {
      const w = await overview()
      await chooseWeaponSet(w, 'II')
      store.status = { language: 'en', muleRegex: '^Azula' } as Status
      await flushPromises()
      expect(weaponSetChoice(w).exists()).toBe(false)
      expect(overviewLayout(w).props('weaponSet')).toBe(0)
    })

    it('in French', async () => {
      store.status = { language: 'fr' } as Status
      expect(weaponSetChoice(await overview()).get('.selector-label').text()).toBe("Jeu d'armes")
    })
  })

  describe('header', () => {
    it('shows the portrait of the class, the level and the version of the game', async () => {
      const w = await sheet()
      const img = w.get('header img.portrait')
      expect(img.attributes('alt')).toBe('Sorceress')
      expect(img.attributes('title')).toBe('Sorceress')
      expect(w.get('header h2').text()).toBe('Azula')
      expect(text(w.get('header .sub').text())).toBe('Sorceress level 80 · LoD')
    })

    it('adds no version of the game when it is unknown', async () => {
      const w = await sheet({ ...CHARACTER, gameVersionLabel: '' })
      expect(w.get('header .sub').text()).toBe('Sorceress level 80')
    })

    it('shows the abbreviation of the class when it has no image', async () => {
      const image = CLASS_IMAGE[7]
      CLASS_IMAGE[7] = undefined
      try {
        store.status = { language: 'fr', muleRegex: '' } as Status
        const w = await overview({ ...CHARACTER, classId: 7, className: 'Démoniste' })
        expect(w.find('header img.portrait').exists()).toBe(false)
        expect(w.get('header .portrait.abbr').text()).toBe('Dé')
      } finally {
        CLASS_IMAGE[7] = image
      }
    })

    it('shows the first two letters of the name sent for a class the front end does not know', async () => {
      const w = await sheet({ ...CHARACTER, classId: 8, className: 'Bard' })
      expect(w.find('header img.portrait').exists()).toBe(false)
      expect(w.get('header .portrait.abbr').text()).toBe('Ba')
    })

    it('shows "?" for an unknown class', async () => {
      const w = await sheet({ ...CHARACTER, classId: 42, className: '?' })
      expect(w.get('header .portrait.abbr').text()).toBe('?')
    })

    it('marks a hardcore character, dead or not, and a ladder one', async () => {
      // the hardcore banner, between the title and ✕, replaces the badge; the death stays a badge
      let w = await sheet({ ...CHARACTER, hardcore: true, ladder: true })
      expect(badges(w)).toEqual(['Ladder'])
      expect(w.get('header .hc-banner').element.nextElementSibling).toBe(w.get('header button.close').element)
      w = await sheet({ ...CHARACTER, hardcore: true, dead: true })
      expect(badges(w)).toEqual(['Dead'])
      expect(w.find('header .hc-banner').exists()).toBe(true)
      // hardcore, alive, without another state: no empty row of state badges
      w = await sheet({ ...CHARACTER, hardcore: true })
      expect(w.findAll('header .badges')).toHaveLength(1)
    })

    it('does not tell the death of a softcore character', async () => {
      const w = await sheet({ ...CHARACTER, dead: true })
      expect(badges(w)).not.toContain('Dead')
      expect(w.find('header .hc-banner').exists()).toBe(false)
    })

    it('closes with the ✕ button', async () => {
      const w = await sheet()
      const close = w.get('header button.close')
      expect(close.attributes('title')).toBe('Close')
      await close.trigger('click')
      expect(w.emitted('close')).toHaveLength(1)
    })

    it('shows the modification date on a short line, the files of the character in its tooltip', async () => {
      // local time, so that the day and the hour shown do not depend on the time zone of the machine
      const lastModified = new Date(2026, 11, 21, 8, 34).getTime()
      const character = { ...CHARACTER, lastModified, files: ['Azula.d2s', 'Azula.key'] }
      const line = async () => {
        const files = (await sheet(character, {}, 'Overview')).get('.files')
        return [text(files.text()), files.attributes('title')]
      }
      expect(await line()).toEqual(['modified 12/21/2026, 08:34 AM', 'Files: Azula.d2s, Azula.key'])
      store.status = { language: 'fr', muleRegex: '' } as Status
      expect(await line()).toEqual(['modifié le 21/12/2026 08:34', 'Fichiers : Azula.d2s, Azula.key'])
    })

    it('tells a partial reading', async () => {
      let w = await sheet()
      expect(w.find('.partial').exists()).toBe(false)
      w = await sheet({ ...CHARACTER, error: 'fin de fichier' })
      expect(w.get('p.partial.error-text').text()).toBe('⚠ Partial read: fin de fichier')
    })

    describe('items twice of a group "only one per inventory"', () => {
      const conflicts = (w: W) => w.findAll('p.carry-conflict').map((p) => p.text())

      it('shows nothing when the inventory has none twice', async () => {
        expect(conflicts(await sheet())).toEqual([])
      })

      it('warns, one line per group, with the names of the items', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({
          ...EMPTY_SHEET,
          items: ITEMS,
          inventoryCarryConflicts: [{ itemIds: ['Épée', 'Anneau'] }, { itemIds: ['Jah', 'Shako'] }],
        } as never)
        expect(conflicts(await sheet())).toEqual([
          'Inventory: the game allows only one of these, this character holds several: Épée, Anneau.',
          'Inventory: the game allows only one of these, this character holds several: Jah, Shako.',
        ])
        store.status = { language: 'fr', muleRegex: '' } as Status
        expect(conflicts(await overview())[0]).toBe(
          'Inventaire : un seul de ce type est permis par le jeu, ce personnage en a plusieurs : Épée, Anneau.',
        )
      })
    })
  })

  describe('archiving and restoring', () => {
    const ARCHIVED = { ...CHARACTER, archived: true, folder: 'old' }

    /** button that puts the archived character back in the game, in the header of the sheet */
    const restoreButton = (w: W) => w.find('header button.restore')

    it('offers to archive an active character, without a button to put it back in the game', async () => {
      const w = await overview()
      expect(restoreButton(w).exists()).toBe(false)
      expect(w.find('button.primary').exists()).toBe(false)
      expect(w.get('.sheet-bar select option').text()).toBe('Archive to…')
    })

    it('closes the sheet once the character is moved by the list', async () => {
      const w = await overview()
      w.findComponent({ name: 'MoveMenu' }).vm.$emit('moved')
      expect(w.emitted('close')).toHaveLength(1)
    })

    it('shows the button of an archived one in the header, on the right of the name, from each tab', async () => {
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET } as never)
      const w = await overview(ARCHIVED)
      for (const tab of ['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items']) {
        await openTab(w, tab)
        expect(currentTab(w)).toBe(tab)
        const button = restoreButton(w)
        expect(button.text()).toBe('Back to active characters')
        expect(button.getComponent(ButtonIcon).props('name')).toBe('toActive')
        expect(button.classes()).toEqual(['primary', 'restore'])
        // after the title (name and badges), before ✕
        expect(button.element.previousElementSibling!.classList.contains('title')).toBe(true)
        expect(button.element.nextElementSibling!.classList.contains('close')).toBe(true)
      }
    })

    it('puts the list of the folders before the filter, in the bar of the Overview only', async () => {
      const folders = [{ name: 'old', active: false }] as FolderInfo[]
      const w = await sheet(ARCHIVED, { folders }, 'Overview')
      const menu = w.getComponent({ name: 'MoveMenu' })
      expect(menu.props()).toMatchObject({ refs: [{ folder: 'old', name: 'Azula' }], folders, label: 'Move to…' })
      expect(menu.element.parentElement).toBe(w.get('.sheet-bar').element)
      expect(menu.element.nextElementSibling).toBe(w.get('.sheet-bar input.filter').element)
      for (const label of ['Character', 'Items']) {
        await openTab(w, label)
        expect(w.findComponent({ name: 'MoveMenu' }).exists(), label).toBe(false)
      }
    })

    it('has the same label for an archived mule, whose badge names its folder', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await overview({ ...ARCHIVED, name: 'MuleA' })
      expect(restoreButton(w).text()).toBe('Back to active characters')
      expect(w.getComponent(FolderBadge).text()).toBe('Archived in old')
    })

    it('gives on hover the whole text of the badge, which is shortened when its folder has a long name', async () => {
      store.status = { language: 'en', muleRegex: '' } as Status
      const w = await overview(ARCHIVED)
      expect(w.getComponent(FolderBadge).attributes('title')).toBe('Archived in old')
    })

    it('in French', async () => {
      store.status = { language: 'fr', muleRegex: '^Mule' } as Status
      for (const name of ['Azula', 'MuleA']) {
        const w = await overview({ ...ARCHIVED, name })
        expect(restoreButton(w).text(), name).toBe('Remettre dans les personnages actifs')
        expect(w.getComponent(FolderBadge).text(), name).toBe('Archivé dans old')
      }
    })

    it('puts an archived character back in the game then closes the sheet', async () => {
      const move = vi.spyOn(api, 'move').mockResolvedValue({ moved: [{ name: 'Azula' }] } as never)
      vi.spyOn(api, 'status').mockResolvedValue({ language: 'en', muleRegex: '' } as Status)
      const w = await overview(ARCHIVED)
      await restoreButton(w).trigger('click')
      await flushPromises()
      expect(move).toHaveBeenCalledWith([{ folder: 'old', name: 'Azula' }], '', { createTarget: false, force: false })
      expect(w.emitted('close')).toHaveLength(1)
    })

    it('keeps the sheet open when the restoring fails', async () => {
      vi.spyOn(api, 'move').mockRejectedValue(new ApiError(500, 'IO', 'disque plein'))
      const w = await sheet(ARCHIVED)
      await restoreButton(w).trigger('click')
      await flushPromises()
      expect(w.emitted('close')).toBeUndefined()
      expect(store.toasts.map((t) => t.text)).toEqual(['disque plein'])
    })
  })

  describe('loading of the items', () => {
    it('shows "Loading…" during the reading', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await sheet()
      expect(w.get('.list .empty').text()).toBe('Loading…')
    })

    it('reads the items of the character, grouped in the order of the game', async () => {
      const w = await sheet({ ...CHARACTER, folder: 'old' })
      expect(api.character).toHaveBeenCalledWith('old', 'Azula', {})
      expect(groupTitles(w)).toEqual(['Equipment (1)', 'Inventory (2)', 'Belt (1)', 'Horadric Cube (1)'])
      // belt folded by default
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
    })

    it('gives the hidden cells to the layout', async () => {
      const hidden = [{ location: 'belt', x: 0, y: 0, width: 1, height: 1 }]
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: ITEMS,
        hiddenCells: hidden,
      } as never)
      const w = await overview()
      expect(overviewLayout(w).props('hidden')).toEqual(hidden)
    })

    it('gives its hidden items to the layouts, without a row in the list; a click shows their card', async () => {
      const potion = full('Super Healing Potion', 'inventory', { categoryLabel: 'Potion' })
      const quiver = full('Arrows', 'equipped', { categoryLabel: 'Quiver' })
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: ITEMS,
        hiddenItems: [potion, quiver],
      } as never)
      const w = await sheet()
      expect(listed(w)).not.toContain('Super Healing Potion')
      expect(groupTitles(w)).toContain('Inventory (2)')
      await openTab(w, 'Overview')
      const layout = overviewLayout(w)
      expect(layout.props('hiddenItems')).toEqual([potion, quiver])
      layout.vm.$emit('select', potion)
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Super Healing Potion' })
      // the equipped quiver is also on the doll of the Character tab
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('hiddenItems')).toEqual([potion, quiver])
    })

    it('gives the name of the character to the layout (never a Horadric Cube for a mule)', async () => {
      const w = await overview()
      expect(overviewLayout(w).props('name')).toBe('Azula')
    })

    it('shows the error of the reading, without statistics in the Character tab', async () => {
      vi.spyOn(api, 'character').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'introuvable'))
      const w = await sheet()
      expect(store.toasts.map((t) => t.text)).toEqual(['introuvable'])
      expect(w.get('.list .empty').text()).toBe('No items')
      await openTab(w, 'Character')
      expect(tabPanel(w).text()).toBe('')
    })

    describe('crossed readings and failures', () => {
      const BOB = { ...CHARACTER, id: '/Bob', name: 'Bob' }
      const BOB_ITEMS = [full('Bouclier', 'inventory')]
      type Reading = { name: string; resolve: (items: ItemRecord[]) => void; reject: (e: Error) => void }
      /** Items tab of a character read, then each reading waits: `readings` holds them in their order */
      async function readings() {
        const w = await sheet()
        const pending: Reading[] = []
        vi.mocked(api.character).mockImplementation(
          (_folder, name) =>
            new Promise((resolve, reject) =>
              pending.push({ name, reject, resolve: (items) => resolve({ ...EMPTY_SHEET, items } as never) }),
            ),
        )
        /** shows this character, without waiting for the answer */
        async function show(character: CharacterInfo) {
          await w.setProps({ character: { ...character } })
          await openTab(w, 'Items')
        }
        return { w, pending, show }
      }

      it('keeps the sheet of the character shown when the answer for the former one comes after', async () => {
        const { w, pending, show } = await readings()
        await show(CHARACTER)
        await show(BOB)
        pending[1].resolve(BOB_ITEMS)
        await flushPromises()
        pending[0].resolve(ITEMS)
        await flushPromises()
        expect(listed(w)).toEqual(['Bouclier'])
      })

      it('shows "Loading…" until its answer when the one for the former character comes first', async () => {
        const { w, pending, show } = await readings()
        await show(CHARACTER)
        await show(BOB)
        pending[0].resolve(ITEMS)
        await flushPromises()
        expect(w.get('.list .empty').text()).toBe('Loading…')
      })

      it('says nothing of a failure for the former character', async () => {
        const { w, pending, show } = await readings()
        await show(CHARACTER)
        await show(BOB)
        pending[0].reject(new Error('former'))
        await flushPromises()
        expect(store.toasts).toEqual([])
        expect(w.get('.list .empty').text()).toBe('Loading…')
      })

      it('keeps the last answer for the same character when an older one comes after', async () => {
        const { w, pending, show } = await readings()
        await show(CHARACTER)
        await show(CHARACTER)
        pending[1].resolve(BOB_ITEMS)
        await flushPromises()
        pending[0].resolve(ITEMS)
        await flushPromises()
        expect(listed(w)).toEqual(['Bouclier'])
      })

      it('shows nothing of the former character when the one chosen cannot be read, like a first failure', async () => {
        vi.mocked(api.character).mockResolvedValue({
          ...EMPTY_SHEET,
          items: [...ITEMS, SECOND_WEAPON, MERC_ITEM],
          hiddenItems: [full('Arrows', 'equipped')],
          hiddenCells: [{ location: 'belt', x: 0, y: 0, width: 1, height: 1 }],
          auras: [],
          inventoryCarryConflicts: [{ itemIds: ['Anneau', 'Jah'] }],
          weaponSetInHand: 1,
          stats: WEARER_STATS,
          mercenaryStats: MERC,
          mercenary: INFO,
          experience: { experience: 5, levelExperience: 1, nextLevelExperience: 9 },
          quests: [{ act: 1, quests: [], waypoints: [] }],
          skills: { trees: [{ name: 'Fire Spells', skills: [] }], itemSkills: [], bonuses: [[], []] },
        } as never)
        const w = await overview()
        vi.mocked(api.character).mockRejectedValue(new Error('unreadable'))
        await w.setProps({ character: BOB })
        await flushPromises()
        const first = await overview(BOB)
        expect(store.toasts.map((t) => t.text)).toEqual(['unreadable', 'unreadable'])
        expect(overviewLayout(w).props()).toEqual(overviewLayout(first).props())
        for (const label of tabLabels(first)) {
          await openTab(w, label)
          await openTab(first, label)
          expect(w.html(), label).toBe(first.html())
        }
        await openTab(w, 'Skills')
        expect(w.getComponent({ name: 'SkillTreesPanel' }).props('skills').trees).toEqual([])
        expect(tabLabels(w)).toEqual(tabLabels(first))
      })

      it('shows nothing of the former character while another one is read, like the first opening', async () => {
        vi.mocked(api.character).mockResolvedValue({
          ...EMPTY_SHEET,
          items: [...ITEMS, SECOND_WEAPON, MERC_ITEM],
          inventoryCarryConflicts: [{ itemIds: ['Anneau', 'Jah'] }],
          weaponSetInHand: 1,
          stats: WEARER_STATS,
          mercenaryStats: MERC,
          mercenary: INFO,
          experience: { experience: 5, levelExperience: 1, nextLevelExperience: 9 },
          skills: { trees: [{ name: 'Fire Spells', skills: [] }], itemSkills: [], bonuses: [[], []] },
        } as never)
        const w = await sheet()
        await w.findAll('.list .item')[1].trigger('click')
        expect(w.find('.carry-conflict').exists()).toBe(true)
        expect(tabLabels(w)).toContain('Mercenary')
        vi.mocked(api.character).mockReturnValue(new Promise(() => {}))
        await w.setProps({ character: BOB })
        expect(w.find('.carry-conflict').exists()).toBe(false)
        expect(tabLabels(w)).not.toContain('Mercenary')
        const first = await overview(BOB)
        for (const label of tabLabels(first)) {
          await openTab(w, label)
          await openTab(first, label)
          expect(w.html(), label).toBe(first.html())
        }
      })

      it.each(['Skills', 'Quests and Waypoints'])(
        'opens the side window of the %s tab only once the sheet is read, not after a failure',
        async (label) => {
          const { w, pending, show } = await readings()
          const side = () => [w.find('.preview-column').exists(), !w.get('.body').classes('whole')]
          await show(BOB)
          await openTab(w, label)
          expect(side()).toEqual([false, false])
          pending[0].reject(new Error('unreadable'))
          await flushPromises()
          expect(side()).toEqual([false, false])
          await show(BOB)
          await openTab(w, label)
          pending[1].resolve(BOB_ITEMS)
          await flushPromises()
          expect(side()).toEqual([true, true])
        },
      )

      it('keeps the Mercenary tab while another character that has a mercenary is read', async () => {
        const { w, show } = await readings()
        await show({ ...BOB, hasMercenary: true })
        expect(tabLabels(w)).toContain('Mercenary')
      })

      it('keeps the sheet when the character shown can no longer be read', async () => {
        const { w, pending, show } = await readings()
        await show(CHARACTER)
        pending[0].reject(new Error('unreadable'))
        await flushPromises()
        expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
      })

      it('says "Loading…" for the former character chosen again after the failure of another one', async () => {
        const { w, pending, show } = await readings()
        await show(BOB)
        pending[0].reject(new Error('unreadable'))
        await flushPromises()
        expect(w.get('.list .empty').text()).toBe('No items')
        await show(CHARACTER)
        expect(w.get('.list .empty').text()).toBe('Loading…')
      })

      it('empties the selection when a late answer for the former character lacks a picked item', async () => {
        const { pending, show } = await readings()
        togglePick({ ...ITEMS[1], ownerId: CHARACTER.id })
        await show(CHARACTER)
        await show(BOB)
        pending[0].resolve([])
        await flushPromises()
        expect(pickCount()).toBe(0)
      })
    })

    it('reads the items again, the chosen one staying chosen while it is there', async () => {
      const w = await sheet()
      await w.findAll('.list .item')[1].trigger('click')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Épée' })
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(api.character).toHaveBeenCalledTimes(2)
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Épée' })
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [ITEMS[0]] } as never)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(tooltipItem(w).exists()).toBe(false)
    })
  })

  describe('selection', () => {
    it('shows the card of the item clicked in the list', async () => {
      const w = await sheet()
      await w.findAll('.list .item')[2].trigger('click')
      expect(w.get('.list .item.sel').text()).toContain('Anneau')
      for (const name of ['ItemTooltip', 'ItemSize', 'SetPanel', 'UniquePanel', 'RunewordPanel'])
        expect(w.findComponent({ name }).props('item')).toMatchObject({ name: 'Anneau' })
      expect(w.findComponent({ name: 'SetPanel' }).props('itemId')).toBe('Anneau')
      expect(w.findComponent({ name: 'RunewordPanel' }).props('itemId')).toBe('Anneau')
      // links to the owners
      for (const name of ['SetPanel', 'UniquePanel', 'RunewordPanel'])
        expect(w.findComponent({ name }).props('readOnly'), name).toBe(false)
    })

    it('or in the layout', async () => {
      const w = await overview()
      overviewLayout(w).vm.$emit('select', ITEMS[4])
      await flushPromises()
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Jah')
    })
  })

  describe('requirements of the items', () => {
    const MERC_ITEM = full('Insight', 'mercenary')
    const MERC_STATS: MercenaryStats = {
      level: 75,
      base: statValues(),
      equipped: statValues({ strength: 90, dexterity: 40 }),
      equippedSources: breakdown(),
      defense: detailedValue(),
      attackRating: detailedValue(),
      damage: [],
      unusableItems: [],
      advanced: [],
      withSkills: [null, null],
      skills: mercenarySkills(),
    }
    const wearer = (w: W) => tooltipItem(w).props('wearer')
    const pick = async (w: W, r: ItemRecord) => {
      overviewLayout(w).vm.$emit('select', r)
      await flushPromises()
    }
    const withMerc = (mercenaryStats: MercenaryStats | null) =>
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: [...ITEMS, MERC_ITEM],
        mercenaryStats,
      } as never)

    it('judged for the character, with its items and the weapon set shown', async () => {
      const items = [...ITEMS, SECOND_WEAPON]
      vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items } as never)
      const w = await overview()
      await pick(w, ITEMS[2])
      expect(wearer(w)).toEqual({ level: 80, strength: 100, dexterity: 50, classId: 1 })
      expect(overviewLayout(w).props('weaponSet')).toBe(0)
      await chooseWeaponSet(w, 'II')
      expect(wearer(w)).toEqual({ level: 80, strength: 120, dexterity: 60, classId: 1 })
    })

    it('judged for the mercenary for its items, without a class', async () => {
      withMerc(MERC_STATS)
      const w = await overview()
      await pick(w, MERC_ITEM)
      expect(wearer(w)).toEqual({ level: 75, strength: 90, dexterity: 40, classId: null })
    })

    it('never judged for a mercenary without statistics', async () => {
      withMerc(null)
      const w = await overview()
      await pick(w, MERC_ITEM)
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
      expect(wearer(w)).toBeUndefined()
    })
  })

  describe('Character and Mercenary tabs', () => {
    it('Character and Mercenary: each statistics column has the class of its part', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      const parts = (who: 'character' | 'mercenary') =>
        wearer(w, who)
          .findAll('.stats-column')
          .map((c) => c.classes().filter((k) => k !== 'stats-column' && k !== 'panel'))
      expect(parts('character')).toEqual([['stats-main'], ['stats-resistances'], ['stats-advanced']])
      await openTab(w, 'Mercenary')
      expect(parts('mercenary')).toEqual([['stats-main'], ['stats-resistances'], ['stats-advanced']])
    })

    it('Character and Mercenary: each statistics column is a panel, its title inside', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      /** title of each statistics column, read in the first child of its panel */
      const panels = (who: 'character' | 'mercenary') =>
        wearer(w, who)
          .findAll('.stats-column')
          .map((c) => {
            const title = c.element.firstElementChild!
            return [c.classes('panel'), title.className, title.textContent]
          })
      expect(panels('character')).toEqual([
        [true, 'panel-title', 'Statistics'],
        [true, 'panel-title', 'Resistances'],
        [true, 'panel-title', 'Advanced statistics'],
      ])
      await openTab(w, 'Mercenary')
      expect(panels('mercenary')).toEqual([
        [true, 'panel-title', 'Statistics'],
        [true, 'panel-title', 'Resistances'],
        [true, 'panel-title', 'Advanced statistics'],
      ])
    })

    it('the weapon set chosen on the Overview is the one of the Character tab', async () => {
      answer({ items: [...ITEMS, SECOND_WEAPON] })
      const w = await overview()
      await chooseWeaponSet(w, 'II')
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('weaponSet')).toBe(1)
      expect(strength(w, 'character', 'Statistics')).toEqual(['30', '60'])
    })

    describe('aura of the mercenary detailed at the side', () => {
      /** Conviction of Infinity, for the item of the mercenary ("Insight" here) */
      const CONVICTION = {
        skill: 'Conviction',
        name: 'Conviction',
        element: null,
        level: 12,
        sources: [{ kind: 'item' as const, name: 'Insight', pieces: null, itemId: 'Insight', value: 12 }],
      }
      const withAura = (mercenary: MercenaryInfo | null = { ...INFO, auras: [CONVICTION] }) =>
        answer({ mercenaryStats: MERC, mercenary, items: [...ITEMS, MERC_ITEM] })
      const auras = (w: W) => w.get('.preview').getComponent({ name: 'MercenaryAuras' })
      const detail = (w: W) => w.findComponent({ name: 'SkillDetails' })
      /** aura chosen in the panel of the auras */
      const choose = async (w: W, skill: string | null) => {
        auras(w).vm.$emit('select', skill)
        await flushPromises()
      }

      it('shows the auras alone in the side window, then the chosen one under them until "Close"', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        const shownInside = () => [...w.get('.preview').element.children]
        expect(w.get('.body').classes()).toEqual(['body'])
        expect(shownInside()).toEqual([auras(w).element])
        await choose(w, 'Conviction')
        expect(auras(w).props('selectedId')).toBe('Conviction')
        expect(shownInside()).toEqual([auras(w).element, detail(w).element])
        expect(detail(w).props('skill')).toEqual(CONVICTION)
        detail(w).vm.$emit('back')
        await flushPromises()
        expect(shownInside()).toEqual([auras(w).element])
        expect(auras(w).props('selectedId')).toBeNull()
      })

      it('choosing it again closes its detail', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        await choose(w, null)
        expect(detail(w).exists()).toBe(false)
      })

      it('opens no side window without an aura', async () => {
        withAura(INFO)
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        expect(w.find('.preview-column').exists()).toBe(false)
        expect(w.get('.body').classes()).toEqual(['body', 'whole'])
      })

      it('stays beside the floating card of an item chosen on the doll, in the panel or in the detail', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        const picks: (() => void)[] = [
          () => layoutPart(w, 'mercenary').vm.$emit('select', MERC_ITEM),
          () => auras(w).vm.$emit('pick', 'Insight'),
          () => detail(w).vm.$emit('pick', 'Insight'),
        ]
        for (const pick of picks) {
          pick()
          await flushPromises()
          expect(currentTab(w)).toBe('Mercenary')
          expect(detail(w).props('skill')).toEqual(CONVICTION)
          expect(w.get('.item-cards').findComponent({ name: 'ItemTooltip' }).props('item').name).toBe('Insight')
          expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
          await w.get('.item-cards button.close').trigger('click')
          expect(tooltipItem(w).exists()).toBe(false)
        }
      })

      it('the choice is forgotten when the tab or the character changes', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        await openTab(w, 'Character')
        expect(detail(w).exists()).toBe(false)
        await openTab(w, 'Mercenary')
        expect(auras(w).props('selectedId')).toBeNull()
        await choose(w, 'Conviction')
        await w.setProps({ character: { ...WITH_MERC, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Mercenary')
        expect(auras(w).props('selectedId')).toBeNull()
      })

      it('follows the sheet read again; the window closes when the aura or the mercenary is gone', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        const raised = { ...CONVICTION, level: 15 }
        withAura({ ...INFO, auras: [raised] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).props('skill')).toEqual(raised)
        withAura({ ...INFO, auras: [] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        withAura({ ...INFO, auras: [raised] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).exists()).toBe(true)
        withAura(null)
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(currentTab(w)).toBe('Mercenary')
        expect(w.find('.preview-column').exists()).toBe(false)
      })
    })

    it('shows the tab of the mercenary as soon as it has a doll, items, statistics or a name', async () => {
      const merc = async (character: CharacterInfo, over: Answer) => {
        answer(over)
        const w = await sheet(character, {}, 'Mercenary')
        return {
          doll: layoutPart(w, 'mercenary') !== undefined,
          card: wearer(w, 'mercenary').findComponent({ name: 'MercenaryCard' }).exists(),
          stats: columns(w, 'mercenary').length,
        }
      }
      expect(await merc(WITH_MERC, {})).toEqual({ doll: true, card: false, stats: 0 })
      expect(await merc(CHARACTER, { items: [...ITEMS, MERC_ITEM] })).toEqual({ doll: true, card: false, stats: 0 })
      expect(await merc(CHARACTER, { mercenaryStats: MERC })).toEqual({ doll: true, card: false, stats: 3 })
      expect(await merc(CHARACTER, { mercenary: INFO })).toEqual({ doll: true, card: true, stats: 0 })
    })

    it('selects and marks the item clicked in each doll of the Overview', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await overview(WITH_MERC)
      overviewLayout(w).vm.$emit('select', MERC_ITEM)
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
      expect(overviewLayout(w).props('selectedId')).toBe('Insight')
      overviewLayout(w).vm.$emit('select', ITEMS[0])
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })

    it('and in the dolls of the Character and Mercenary tabs', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      layoutPart(w, 'mercenary').vm.$emit('select', MERC_ITEM)
      await flushPromises()
      expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('selectedId')).toBe('Insight')
      layoutPart(w, 'equipment').vm.$emit('select', ITEMS[0])
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Shako' })
    })

    it('gives each column the detail by source of its values, the one of the weapon set shown', async () => {
      answer({ mercenaryStats: MERC, items: [...ITEMS, SECOND_WEAPON] })
      const w = await sheet(CHARACTER, {}, 'Character')
      const sources = () => w.findAllComponents({ name: 'StatsPanel' }).map((p) => p.props('sources'))
      expect(sources()).toEqual(Array(2).fill(WEARER_STATS.equippedSources[0]))
      await chooseWeaponSet(w, 'II')
      expect(sources()).toEqual(Array(2).fill(WEARER_STATS.equippedSources[1]))
      await openTab(w, 'Mercenary')
      expect(sources()).toEqual(Array(2).fill(MERC.equippedSources))
    })

    it('gives the dolls of each tab the unusable items of the character and of the mercenary', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(w).props('unusable')).toEqual(WEARER_STATS.unusableItems)
      expect(overviewLayout(w).props('mercenaryUnusable')).toEqual(['Insight'])
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('unusable')).toEqual(WEARER_STATS.unusableItems)
      await openTab(w, 'Mercenary')
      expect(layoutPart(w, 'mercenary').props('mercenaryUnusable')).toEqual(['Insight'])
    })

    it('marks no item of the mercenary without its statistics, nor any item without a sheet read', async () => {
      answer()
      const w = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(w).props('mercenaryUnusable')).toBeUndefined()
      await openTab(w, 'Mercenary')
      expect(layoutPart(w, 'mercenary').props('mercenaryUnusable')).toBeUndefined()
      vi.spyOn(api, 'character').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'introuvable'))
      const failed = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(failed).props('unusable')).toBeUndefined()
    })

    it('gives the defence and the damage of each wearer to its main statistics only', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      const panels = () =>
        w.findAllComponents({ name: 'StatsPanel' }).map((p) => [p.props('defense'), p.props('damage')])
      expect(panels()).toEqual([
        [WEARER_STATS.defense[0], WEARER_STATS.damage[0]],
        [undefined, []],
      ])
      await openTab(w, 'Mercenary')
      expect(panels()).toEqual([
        [MERC.defense, MERC.damage],
        [undefined, []],
      ])
      expect(wearer(w, 'mercenary').get('table.combat tr:nth-child(3) td').text()).toBe('5–12')
    })

    it('in French', async () => {
      store.status = { language: 'fr' } as Status
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Personnage')
      expect(rows(w)).toEqual([['doll'], ['Statistiques'], ['Résistances', 'Statistiques avancées']])
      expect(w.get('table.resistances thead th').text()).toBe('avec objets (base)')
      expect(w.findAll('.legend-row .sample').map((s) => s.element.parentElement!.textContent)).toEqual([
        'Augmenté par les objets ou les compétences',
        'Diminué par les objets ou les compétences',
        'À son maximum',
      ])
      await openTab(w, 'Mercenaire')
      expect(rows(w, 'mercenary')).toEqual([['doll'], ['Statistiques'], ['Résistances', 'Statistiques avancées']])
    })

    it('for a mule: its statistics and the card of its mercenary, without a doll', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet({ ...WITH_MERC, name: 'MuleA' }, {}, 'Character')
      expect(rows(w)).toEqual([['Statistics'], ['Resistances', 'Advanced statistics']])
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
      await openTab(w, 'Mercenary')
      expect(wearer(w, 'mercenary').findComponent({ name: 'MercenaryCard' }).exists()).toBe(true)
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
      expect(rows(w, 'mercenary')).toEqual([['Statistics'], ['Resistances', 'Advanced statistics']])
    })

    it('shows none during the reading', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await sheet(CHARACTER, {}, 'Character')
      expect(tabPanel(w).text()).toBe('Loading…')
      expect(w.find('.wearer').exists()).toBe(false)
    })
  })

  describe('item asked by another screen', () => {
    it('selects the item, unfolds its group, clears the filter and brings it into view', async () => {
      const drawer = document.createElement('div')
      drawer.className = 'drawer'
      document.body.appendChild(drawer)
      const w = await sheet(CHARACTER, { attach: drawer })
      await w.get('input.filter').setValue('Jah')
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      await flushPromises()
      expect((w.get('input.filter').element as HTMLInputElement).value).toBe('')
      expect(w.get('.list .item.sel').text()).toContain('potion')
      expect(scrolled).toEqual([w.get('.list .item.sel').element])
      w.unmount()
      drawer.remove()
    })

    // a spare copy can be worn by a mule, whose equipment is folded by default
    it('unfolds the equipment of a mule to show the item that it wears', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await overview({ ...CHARACTER, name: 'MuleA' })
      await w.setProps({ focus: { itemId: 'Shako', seq: 1 } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items')
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })

    it('goes to the Items tab to show it in the list', async () => {
      const w = await overview()
      await w.setProps({ focus: { itemId: 'Jah', seq: 1 } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items')
      expect(w.get('.list .item.sel').text()).toContain('Jah')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Jah' })
    })

    it('waits for the reading of the items of another character to select it', async () => {
      let resolve!: (v: unknown) => void
      const w = await sheet()
      vi.spyOn(api, 'character').mockReturnValue(new Promise((r) => (resolve = r)) as never)
      await w.setProps({ character: { ...CHARACTER, id: '/Autre', name: 'Autre' }, focus: { itemId: 'Jah', seq: 1 } })
      expect(w.find('.item.sel').exists()).toBe(false)
      resolve({ ...EMPTY_SHEET, items: [...ITEMS] })
      await flushPromises()
      expect(w.get('.list .item.sel').text()).toContain('Jah')
    })

    it('ignores an absent item and a request already handled', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'absent', seq: 1 } })
      expect(w.find('.item.sel').exists()).toBe(false)
      await w.setProps({ focus: { itemId: 'Jah', seq: 2 } })
      await w.findAll('.list .item')[0].trigger('click')
      await w.setProps({ focus: { itemId: 'Jah', seq: 2 } })
      expect(w.get('.list .item.sel').text()).toContain('Shako')
      await w.setProps({ focus: null })
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })

    it('a click folds the group opened for the item when it is folded by default, not remembered', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      expect(listed(w)).toContain('potion')
      await groupButton(w, 'Belt').trigger('click')
      expect(listed(w)).not.toContain('potion')
      expect(localStorage.getItem('d2r.collapsedGroups')).toBeNull()
    })

    it('a click folds the group opened for the item when it was unfolded, and remembers it', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'Jah', seq: 1 } })
      await groupButton(w, 'Horadric Cube').trigger('click')
      expect(listed(w)).not.toContain('Jah')
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups')!)).toEqual(['belt', 'cube'])
    })

    it('forgets the groups opened by force when the character changes', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      expect(listed(w)).toContain('potion')
      await w.setProps({ character: { ...CHARACTER, id: '/Autre', name: 'Autre' } })
      await flushPromises()
      expect(listed(w)).not.toContain('potion')
    })
  })
})

describe('item card of the Overview, Character and Mercenary tabs, floating beside the grids', () => {
  const CARD_STUBS = STUBS.filter((s) => s !== 'CharacterLayout')
  const at = (r: ItemRecord, x: number, y = 0) => ({ ...r, x, y })
  const HELM = at(full('Shako', 'equipped', {}, 'Equipment — Head'), 1)
  const SWORD = at(full('Épée', 'inventory', {}, 'Inventory'), 0)
  const RING = at(full('Anneau', 'inventory'), 3)
  const RUNE = at(full('Jah', 'stash'), 2)
  const POTION = at(full('potion', 'belt'), 0)
  const PLACED = [HELM, SWORD, RING, RUNE, POTION].map((r) => ({
    ...r,
    ownerType: 'character',
    ownerId: '/Azula',
    ownerName: 'Azula',
    ownerClass: 'Sorceress',
  })) as ItemRecord[]

  /**
   * what a browser would measure in a window of 1440 × 900 px: the doll scrolled above the tab bar, the inventory with
   * room on its right, the stash without
   */
  function rect(this: Element) {
    if (this.matches('.card-column')) return new DOMRect(0, 0, 300, 400)
    if (this.matches('.subtabs')) return new DOMRect(540, 220, 860, 40)
    if (this.matches('.body')) return new DOMRect(540, 260, 860, 600)
    if (this.matches('.layout-panels')) return new DOMRect(540, 350, 400, 400)
    if (this.matches('.doll')) return new DOMRect(540, 100, 100, 200)
    const rows = (this as HTMLElement).style.getPropertyValue('--rows')
    if (rows === '4') return new DOMRect(580, 380, 280, 110)
    if (rows === '10') return new DOMRect(880, 400, 280, 280)
    return new DOMRect()
  }

  beforeEach(() => {
    localStorage.clear()
    vi.stubGlobal('innerWidth', 1440)
    vi.stubGlobal('innerHeight', 900)
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(rect)
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: PLACED } as never)
  })
  afterEach(() => {
    vi.mocked(Element.prototype.getBoundingClientRect).mockRestore()
    vi.unstubAllGlobals()
    document.body.replaceChildren()
  })

  async function overview(props: Record<string, unknown> = {}) {
    const w = mount(CharacterDetail, {
      props: { character: CHARACTER, folders: [], ...props },
      global: { stubs: CARD_STUBS },
      attachTo: document.body,
    })
    await flushPromises()
    return w
  }
  type W = Awaited<ReturnType<typeof overview>>
  const tile = (w: W, name: string) => w.get<HTMLElement>(`.tile[title="${name}"]`)
  /** click of the pointer: the press, the focus that the browser gives or takes, then the click */
  async function click(el: Element) {
    el.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    const target = el.closest<HTMLElement>('button, input, [tabindex]')
    if (target) target.focus()
    else (document.activeElement as HTMLElement).blur()
    el.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()
  }
  const open = (w: W, name: string) => click(tile(w, name).element)
  const card = (w: W) => w.find<HTMLElement>('.card-column')
  const shown = (w: W) => w.findComponent({ name: 'ItemTooltip' }).props('item').name
  const place = (w: W) => {
    const { left, top, transform } = card(w).element.style
    return { left, top, transform }
  }
  async function drag(w: W) {
    const band = w.get('.where')
    await band.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    await band.trigger('pointermove', { clientX: 30, clientY: 25 })
    await band.trigger('pointerup')
  }

  it('leaves the whole width to the grids and to the list: no side window, unlike the Skills tab', async () => {
    const w = await overview()
    for (const label of ['Overview', 'Items']) {
      await openTab(w, label)
      expect(w.find('.preview-column').exists()).toBe(false)
      expect(w.get('.body').classes()).toContain('whole')
    }
    await openTab(w, 'Skills')
    expect(w.find('.preview-column').exists()).toBe(true)
    expect(w.get('.body').classes()).not.toContain('whole')
  })

  it('floats, its band naming the owner, the place and the size of the item', async () => {
    const w = await overview()
    expect(card(w).exists()).toBe(false)
    await open(w, 'Épée')
    expect(card(w).classes()).toEqual(expect.arrayContaining(['floating', 'item-card']))
    // above the frames of the page, at the corner of the positioned element from which its place is measured
    expect(card(w).element.parentElement).toBe(w.get('.body > .item-cards').element)
    expect(shown(w)).toBe('Épée')
    expect(w.findAll('.where .lines > div').map((d) => d.text())).toEqual([
      'Item: Épée',
      'Owner: Azula (Sorceress)',
      'Location: Inventory',
    ])
    expect(w.find('.where .owner-portrait').exists()).toBe(true)
    expect(w.get('.where').findComponent({ name: 'ItemSize' }).props('item')).toMatchObject({ name: 'Épée' })
  })

  it.each([
    ['on the right of the grid of the item', 'Épée', { left: '330px', top: '120px' }],
    ['on the left of a grid without room on its right', 'Jah', { left: '30px', top: '140px' }],
    ['beside the equipment, never above the tab bar', 'Shako', { left: '110px', top: '-40px' }],
  ])('opens 10 px away, %s', async (_, name, expected) => {
    const w = await overview()
    await open(w, name)
    expect(place(w)).toMatchObject(expected)
  })

  it('keeps the place where it was moved while it shows the same item', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await drag(w)
    await open(w, 'Épée')
    expect(place(w)).toEqual({ left: '330px', top: '120px', transform: 'translate(20px, 15px)' })
  })

  it('opens again beside its grid for another item, the move forgotten, even in the same grid', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await drag(w)
    await open(w, 'Anneau')
    expect(shown(w)).toBe('Anneau')
    expect(place(w)).toEqual({ left: '330px', top: '120px', transform: '' })
    await open(w, 'Jah')
    expect(place(w)).toEqual({ left: '30px', top: '140px', transform: '' })
  })

  it('opens beside the whole layout for an item that has no tile, chosen in the Items tab', async () => {
    localStorage.setItem('d2r.collapsedGroups', '[]')
    const w = await overview()
    await openTab(w, 'Items')
    await w.findAll('.list .item').find((b) => b.text().includes('potion'))!.trigger('click')
    await openTab(w, 'Overview')
    expect(shown(w)).toBe('potion')
    expect(place(w)).toMatchObject({ left: '410px', top: '90px' })
    // nothing to give the focus back to
    await w.get('.where button.close').trigger('click')
    expect(card(w).exists()).toBe(false)
  })

  it('takes the focus of the tile that opens it, and gives it back when it is closed by its cross', async () => {
    const w = await overview()
    await open(w, 'Épée')
    expect(document.activeElement).toBe(card(w).element)
    await click(w.get('.where button.close').element)
    expect(card(w).exists()).toBe(false)
    expect(w.find('.tile.sel').exists()).toBe(false)
    expect(document.activeElement).toBe(tile(w, 'Épée').element)
  })

  it('leaves the focus on the tab that shows it again', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await click(tabButton(w, 'Character').element)
    await click(tabButton(w, 'Overview').element)
    expect(shown(w)).toBe('Épée')
    expect(document.activeElement).toBe(tabButton(w, 'Overview').element)
  })

  const press = async (el: Element, key: string) => {
    el.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }))
    await flushPromises()
  }

  it('is closed by Escape, wherever the focus is, and by no other key', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await press(card(w).element, 'Enter')
    expect(card(w).exists()).toBe(true)
    await press(document.body, 'Escape')
    expect(card(w).exists()).toBe(false)
    expect(document.activeElement).toBe(tile(w, 'Épée').element)
  })

  it('stays open when Escape closes a window or a menu', async () => {
    const w = await overview()
    await open(w, 'Épée')
    const dialog = document.createElement('div')
    dialog.setAttribute('aria-modal', 'true')
    const menu = document.createElement('div')
    menu.className = 'floats'
    for (const above of [dialog, menu]) {
      document.body.append(above)
      await press(above, 'Escape')
      expect(card(w).exists()).toBe(true)
    }
  })

  it('is closed by a click outside, which gives the focus back to the tile', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await click(w.get('.files').element)
    expect(card(w).exists()).toBe(false)
    expect(document.activeElement).toBe(tile(w, 'Épée').element)
  })

  it('leaves the focus to the control clicked outside', async () => {
    const w = await overview()
    const field = document.body.appendChild(document.createElement('input'))
    await open(w, 'Épée')
    await click(field)
    expect(card(w).exists()).toBe(false)
    expect(document.activeElement).toBe(field)
  })

  it('stays open for a press inside it, even released outside, as when a text is selected', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await click(w.get('.description').element)
    expect(card(w).exists()).toBe(true)
    w.get('.description').element.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    w.get('.body').element.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()
    expect(card(w).exists()).toBe(true)
  })

  it('shows another item chosen with the keyboard after a press on a scroll bar, which makes no click', async () => {
    const w = await overview()
    await open(w, 'Épée')
    w.get('.detail').element.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    tile(w, 'Anneau').element.click()
    await flushPromises()
    expect(shown(w)).toBe('Anneau')
  })

  it('stays the chosen item when another tab is opened', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await click(tabButton(w, 'Items').element)
    expect(w.get('.list .item.sel').text()).toContain('Épée')
  })

  it('is closed by the choice of the other weapon set, which is outside the card', async () => {
    const bow = { ...at(full('Arc', 'equipped', {}, 'Equipment — Right hand'), 11), ownerId: '/Azula' }
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [...PLACED, bow] } as never)
    const w = await overview()
    await open(w, 'Épée')
    await click(weaponSetChoice(w).findAll('button')[1].element)
    expect(w.find('.tile[title="Arc"]').exists()).toBe(true)
    expect(card(w).exists()).toBe(false)
  })

  it('leaves the card of the Items tab docked, open after a click outside', async () => {
    const w = await overview()
    await click(tabButton(w, 'Items').element)
    await click(w.get('.list .item').element)
    await click(w.get('.files').element)
    expect(w.get('.card-beside > .card-column').classes()).not.toContain('floating')
  })

  describe('on the Character tab', () => {
    const source = (name: string) => ({ kind: 'item' as const, name, pieces: null, itemId: name, value: 15 })

    /** Character tab whose strength comes from the helm, from a charm and from a hidden quiver */
    async function character() {
      const lines = [source('Shako'), source('Épée'), source('Arrows')]
      vi.mocked(api.character).mockResolvedValue({
        ...EMPTY_SHEET,
        items: PLACED,
        hiddenItems: [at(full('Arrows', 'equipped'), 5)],
        stats: { ...WEARER_STATS, equippedSources: [breakdown({ strength: lines }), breakdown()] },
      } as never)
      const w = await overview()
      await click(tabButton(w, 'Character').element)
      return w
    }

    it('floats beside the doll, the tab taking the whole width', async () => {
      const w = await character()
      await open(w, 'Shako')
      expect(card(w).element.parentElement).toBe(w.get('.body.whole > .item-cards').element)
      expect(place(w)).toMatchObject({ left: '110px', top: '-40px' })
    })

    it('opens on the spot for an item named in the pinned detail of a value, hidden items included', async () => {
      const w = await character()
      for (const [i, name] of ['Shako', 'Épée', 'Arrows'].entries()) {
        await click(w.get('.stats-main button.value').element)
        await click(w.findAll('.stats-main .sources .link')[i].element)
        expect(currentTab(w)).toBe('Character')
        expect(shown(w)).toBe(name)
      }
    })

    it('closes with Escape together with the pinned detail of a value, which keeps the focus', async () => {
      const w = await character()
      const value = w.get('.stats-main button.value').element
      await click(value)
      await click(w.get('.stats-main .sources .link').element)
      expect(card(w).exists()).toBe(true)
      await press(document.activeElement!, 'Escape')
      expect([card(w).exists(), w.find('.sources').exists()]).toEqual([false, false])
      expect(document.activeElement).toBe(value)
    })
  })

  describe('on the Mercenary tab', () => {
    const INSIGHT = { ...at(full('Insight', 'mercenary', {}, 'Mercenary'), 4), ownerId: '/Azula' } as ItemRecord
    const source = { kind: 'item' as const, name: 'Insight', pieces: null, itemId: 'Insight', value: 17 }
    const MEDITATION = { skill: 'Meditation', name: 'Meditation', element: null, level: 17, sources: [source] }

    async function mercenary(character: Partial<CharacterInfo> = {}) {
      vi.mocked(api.character).mockResolvedValue({
        ...EMPTY_SHEET,
        items: [...PLACED, INSIGHT],
        mercenary: { ...INFO, auras: [MEDITATION] },
      } as never)
      const w = await overview({ character: { ...WITH_MERC, ...character } })
      await click(tabButton(w, 'Mercenary').element)
      return w
    }

    it('floats beside the doll, never in the side window, and a click outside closes it', async () => {
      const w = await mercenary()
      await open(w, 'Insight')
      expect(card(w).element.parentElement).toBe(w.get('.body > .item-cards').element)
      expect(card(w).classes()).toContain('floating')
      expect(place(w)).toMatchObject({ left: '110px', top: '-40px' })
      expect(w.find('.preview .card-column').exists()).toBe(false)
      await click(w.get('.files').element)
      expect(card(w).exists()).toBe(false)
      expect(document.activeElement).toBe(tile(w, 'Insight').element)
    })

    it('stays open when it is a link of the auras that opens it', async () => {
      const w = await mercenary()
      await click(w.get('.merc-auras .link').element)
      expect(shown(w)).toBe('Insight')
    })

    it('opens for a mule too, whose sheet draws no doll', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await mercenary({ name: 'MuleA' })
      expect(w.find('.tile').exists()).toBe(false)
      await click(w.get('.merc-auras .link').element)
      expect(shown(w)).toBe('Insight')
    })

    it('goes beside the doll of the tab when it was open on the Overview', async () => {
      const w = await mercenary()
      await click(tabButton(w, 'Overview').element)
      await open(w, 'Jah')
      expect(place(w)).toMatchObject({ left: '30px', top: '140px' })
      await click(tabButton(w, 'Mercenary').element)
      expect(shown(w)).toBe('Jah')
      // no tile of the stash here: beside the whole layout
      expect(place(w)).toMatchObject({ left: '410px', top: '90px' })
    })
  })

  it('stays while the character is read again', async () => {
    const w = await overview()
    await open(w, 'Épée')
    const shown = card(w).element
    vi.mocked(api.character).mockReturnValue(new Promise(() => {}))
    await w.setProps({ character: { ...CHARACTER } })
    expect(card(w).exists()).toBe(true)
    expect(card(w).element).toBe(shown)
  })

  describe('while another character is read', () => {
    const BOB = { ...CHARACTER, id: '/Bob', name: 'Bob' }
    /** the card of the sword is open, then another character is read: `fail` ends this reading */
    async function other() {
      const w = await overview()
      await open(w, 'Épée')
      const place = card(w).attributes('style')
      let fail!: (e: Error) => void
      vi.mocked(api.character).mockReturnValueOnce(new Promise((_, reject) => (fail = reject)))
      await w.setProps({ character: BOB })
      expect(card(w).exists()).toBe(false)
      return { w, place, fail }
    }

    it('goes away, and closes if that fails', async () => {
      const { w, fail } = await other()
      fail(new Error('unreadable'))
      await flushPromises()
      expect(card(w).exists()).toBe(false)
      expect(w.find('.tile').exists()).toBe(false)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(w.find('.tile[title="Épée"]').exists()).toBe(true)
      expect(card(w).exists()).toBe(false)
    })

    it('comes back at its place with the focus when its character is chosen again before the answer', async () => {
      const { w, place } = await other()
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(card(w).attributes('style')).toBe(place)
      expect(document.activeElement).toBe(card(w).element)
    })
  })

  it('stops listening to the page once the sheet is closed', async () => {
    const removed = vi.spyOn(document, 'removeEventListener')
    const w = await overview()
    w.unmount()
    expect(removed.mock.calls.map(([type]) => type)).toEqual(expect.arrayContaining(['keydown', 'mousedown', 'click']))
    removed.mockRestore()
  })

  it('names the owner without a link on the sheet of a backup copy', async () => {
    vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, items: PLACED } as never)
    const w = await overview({ backupDay: '20261216-ROTW' })
    await open(w, 'Épée')
    expect(w.get('.where').text()).toContain('Azula')
    expect(w.find('.where .owner-link').exists()).toBe(false)
  })

  describe('several cards at the same time', () => {
    const cards = (w: W) => w.findAll<HTMLElement>('.item-cards .card-column')
    /** names of the items of the cards, in the order of their opening */
    const names = (w: W) => w.findAllComponents({ name: 'ItemTooltip' }).map((c) => c.props('item').name)
    const pin = (w: W, i: number) => click(cards(w)[i].get('button.pin').element)
    const places = (w: W) => cards(w).map((c) => [c.element.style.left, c.element.style.top, c.element.style.transform])
    const chosen = (w: W) => w.findAll('.tile.sel').map((t) => t.attributes('title'))
    /** sheet with the cards of the sword, pinned, and of the ring */
    async function two(props: Record<string, unknown> = {}) {
      const w = await overview(props)
      await open(w, 'Épée')
      await pin(w, 0)
      await open(w, 'Anneau')
      return w
    }

    it('keeps the pinned card and opens the next one, shifted when their places are the same', async () => {
      const w = await two()
      expect(names(w)).toEqual(['Épée', 'Anneau'])
      expect(places(w)).toEqual([
        ['330px', '120px', ''],
        ['354px', '144px', ''],
      ])
      await open(w, 'Jah')
      expect(names(w)).toEqual(['Épée', 'Jah'])
    })

    it('marks only the tile of the card focused last', async () => {
      const w = await two()
      expect(chosen(w)).toEqual(['Anneau'])
      await click(cards(w)[0].get('.description').element)
      expect(chosen(w)).toEqual(['Épée'])
      await cards(w)[0].get('button.close').trigger('click')
      expect(names(w)).toEqual(['Anneau'])
      expect(chosen(w)).toEqual(['Anneau'])
    })

    it('gives the focus back to the tile of the closed card, whichever is in front', async () => {
      const w = await two()
      await cards(w)[0].get('button.close').trigger('click')
      expect(names(w)).toEqual(['Anneau'])
      expect(document.activeElement).toBe(tile(w, 'Épée').element)
    })

    it('finds the cards again after another tab, pinned and where they had been moved', async () => {
      const w = await two()
      await drag(w)
      const before = places(w)
      expect(before[0]).toEqual(['330px', '120px', 'translate(20px, 15px)'])
      await click(tabButton(w, 'Items').element)
      expect(cards(w)).toHaveLength(0)
      await click(tabButton(w, 'Overview').element)
      expect(names(w)).toEqual(['Épée', 'Anneau'])
      expect(cards(w).map((c) => c.get('button.pin').attributes('aria-pressed'))).toEqual(['true', 'false'])
      // the ring takes the place that the sword has left
      expect(places(w)).toEqual([before[0], ['330px', '120px', '']])
    })

    it('keeps a card folded after a move, another tab and a new read, the other card being whole', async () => {
      const w = await two()
      const folded = () => cards(w).map((c) => !c.find('.where .owner').exists())
      expect(folded()).toEqual([false, false])
      await click(cards(w)[0].get('button.fold-card').element)
      expect(folded()).toEqual([true, false])
      await drag(w)
      await click(tabButton(w, 'Items').element)
      expect(w.find('.card-beside button.fold-card').exists()).toBe(false)
      await click(tabButton(w, 'Overview').element)
      expect(folded()).toEqual([true, false])
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(names(w)).toEqual(['Épée', 'Anneau'])
      expect(folded()).toEqual([true, false])
      await click(cards(w)[0].get('button.fold-card').element)
      expect(folded()).toEqual([false, false])
    })

    it('judges the requirements of each item for its own wearer', async () => {
      const belt = { ...at(full('Ceinture', 'mercenary'), 1), ownerId: '/Azula' }
      vi.mocked(api.character).mockResolvedValue({
        ...EMPTY_SHEET,
        items: [...PLACED, belt],
        mercenaryStats: { level: 70, equipped: statValues({ strength: 90, dexterity: 80 }) },
      } as never)
      const w = await overview()
      await open(w, 'Épée')
      await pin(w, 0)
      await open(w, 'Ceinture')
      const wearers = w.findAllComponents({ name: 'ItemTooltip' }).map((c) => c.props('wearer').classId)
      expect(wearers).toEqual([1, null])
    })

    describe('closed by Escape', () => {
      it('all go away at once, even pinned, and no item stays chosen', async () => {
        const w = await two()
        await press(document.activeElement!, 'Escape')
        expect(names(w)).toEqual([])
        expect(chosen(w)).toEqual([])
        expect(document.activeElement).toBe(tile(w, 'Anneau').element)
      })

      it('the docked card of the Items tab goes away with the pinned ones, the focus back on its row', async () => {
        const w = await two()
        await click(tabButton(w, 'Items').element)
        const row = w.get('.list .item.sel').element
        await press(document.body, 'Escape')
        expect(names(w)).toEqual([])
        expect(w.find('.list .item.sel').exists()).toBe(false)
        expect(document.activeElement).toBe(row)
        await click(tabButton(w, 'Overview').element)
        expect(names(w)).toEqual([])
      })
    })

    describe('after a new read of the sheet', () => {
      /** reads the sheet again, with these items */
      async function reread(w: W, items: ItemRecord[], character: Partial<CharacterInfo> = {}) {
        vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
        await w.setProps({ character: { ...CHARACTER, ...character } })
        await flushPromises()
      }
      const pins = (w: W) => cards(w).map((c) => c.get('button.pin').attributes('aria-pressed'))

      it('keeps the cards of the items still there, their pins, their places and their order', async () => {
        const w = await two()
        await click(cards(w)[0].get('.description').element)
        const before = places(w)
        await reread(w, [...PLACED])
        expect(names(w)).toEqual(['Épée', 'Anneau'])
        expect(pins(w)).toEqual(['true', 'false'])
        // the ring was shifted to leave the sword visible: it stays there
        expect(before[1]).toEqual(['354px', '144px', ''])
        expect(places(w)).toEqual(before)
        expect(chosen(w)).toEqual(['Épée'])
      })

      it('shows the item as it is now, at its new place in the save', async () => {
        const w = await two()
        const before = places(w)
        const moved = { ...PLACED[1], location: 'stash', locationLabel: 'Personal stash', x: 5 }
        await reread(w, [{ ...moved, item: { ...moved.item, name: 'Épée +1' } }, PLACED[2]])
        expect(names(w)).toEqual(['Épée +1', 'Anneau'])
        expect(cards(w)[0].get('.where').text()).toContain('Personal stash')
        expect(places(w)).toEqual(before)
      })

      it('closes only the card whose item is gone', async () => {
        const w = await two()
        await reread(w, [PLACED[2]])
        expect(names(w)).toEqual(['Anneau'])
      })

      it('keeps the card of a hidden item', async () => {
        vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [], hiddenItems: [PLACED[1]] } as never)
        const w = await overview()
        await open(w, 'Épée')
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(names(w)).toEqual(['Épée'])
      })

      it('gives the focus back to the card that had it', async () => {
        const w = await two()
        cards(w)[0].element.focus()
        await reread(w, [...PLACED])
        expect(document.activeElement).toBe(cards(w)[0].element)
      })

      it('gives the focus back too when a second read starts before the end of the first', async () => {
        const w = await two()
        vi.mocked(api.character).mockReturnValue(new Promise(() => {}))
        await w.setProps({ character: { ...CHARACTER } })
        await reread(w, [...PLACED])
        expect(document.activeElement).toBe(cards(w)[1].element)
      })

      it('leaves the focus on the page when the card that had it is closed', async () => {
        const w = await two()
        expect(document.activeElement).toBe(cards(w)[1].element)
        await reread(w, [PLACED[1]])
        expect(names(w)).toEqual(['Épée'])
        expect(document.activeElement).toBe(document.body)
      })

      it('leaves the focus on what took it during the read', async () => {
        const w = await two()
        vi.mocked(api.character).mockImplementation(async () => {
          w.get<HTMLElement>('.subtabs button').element.focus()
          return { ...EMPTY_SHEET, items: PLACED } as never
        })
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(names(w)).toEqual(['Épée', 'Anneau'])
        expect(document.activeElement).toBe(tabButton(w, 'Overview').element)
      })

      it('closes every card when another character is read', async () => {
        const w = await two()
        const theirs = PLACED.map((r) => ({ ...r, ownerId: '/Bob' }))
        await reread(w, theirs, { id: '/Bob', name: 'Bob' })
        expect(cards(w)).toHaveLength(0)
      })
    })

    it('does the same on the sheet of a backup copy', async () => {
      vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, items: PLACED } as never)
      expect(names(await two({ backupDay: '20261216-ROTW' }))).toEqual(['Épée', 'Anneau'])
    })

    it('has no pin on the docked card of the Items tab', async () => {
      const w = await two()
      await openTab(w, 'Items')
      expect(w.get('.card-beside > .card-column').find('button.pin').exists()).toBe(false)
    })

    it('closes the docked card with its cross, without showing the other pinned one there', async () => {
      const w = await two()
      await pin(w, 1)
      await openTab(w, 'Items')
      expect(names(w)).toEqual(['Anneau'])
      await click(w.get('.card-beside button.close').element)
      expect(names(w)).toEqual([])
      expect(w.find('.list .item.sel').exists()).toBe(false)
      await openTab(w, 'Overview')
      expect(names(w)).toEqual(['Épée'])
      await openTab(w, 'Items')
      expect(names(w)).toEqual(['Épée'])
    })

    it('docks the card of the item chosen after the cross', async () => {
      const w = await two()
      await openTab(w, 'Items')
      await click(w.get('.card-beside button.close').element)
      await click(w.get('.list .item').element)
      expect(names(w)).toEqual([w.get('.list .item.sel .item-text > span').text()])
    })
  })
})

describe('sheet of a character of a backup copy, read-only', () => {
  const BACKUP_ITEMS = [
    { ...full('Shako', 'equipped'), id: '/Azula#1' },
    { ...full('Épée', 'inventory'), id: '/Azula#4' },
  ] as ItemRecord[]

  beforeEach(() => {
    localStorage.setItem('d2r.collapsedGroups', '[]')
    vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, items: BACKUP_ITEMS } as never)
  })
  afterEach(() => {
    clearPicks()
    localStorage.clear()
  })

  /** sheet of the copy of 16 December 2026, opened on the Items tab */
  async function backupSheet(character: CharacterInfo = { ...CHARACTER, folder: 'old', archived: true }) {
    const w = mount(CharacterDetail, {
      props: { character, folders: [], backupDay: '20261216-ROTW' },
      global: { stubs: STUBS },
    })
    await flushPromises()
    await openTab(w, 'Items')
    return w
  }

  it('reads the sheet in the copy of that day, never the one of the saves', async () => {
    const w = await backupSheet()
    expect(api.backupCharacter).toHaveBeenCalledWith('20261216-ROTW', 'old', 'Azula', {})
    expect(api.character).not.toHaveBeenCalled()
    expect(w.findAll('.list .item .item-text > span:first-child').map((s) => s.text())).toEqual(['Shako', 'Épée'])
  })

  it('leaves room in its header for the marks and the actions of the window that shows it', async () => {
    const w = mount(CharacterDetail, {
      props: { character: { ...CHARACTER, hardcore: true }, folders: [], backupDay: '20261216-ROTW' },
      slots: { marks: '<span class="badge mine">That day</span>', actions: '<button class="mine">Act</button>' },
      global: { stubs: STUBS },
    })
    await flushPromises()
    // a character without any state of its own: the marks have the row of the states, before the gold
    expect(w.get('header .badges:not(.gold)').text()).toBe('That day')
    expect(w.get('header button.mine').element.previousElementSibling).toBe(w.get('header .title').element)
    expect(w.get('header button.mine').element.nextElementSibling).toBe(w.get('header .hc-banner').element)
    // without marks, no empty row
    expect((await backupSheet({ ...CHARACTER })).find('header .badges:not(.gold)').exists()).toBe(false)
  })

  it('offers no restoring, no moving, no picking, no buffer and no favourites', async () => {
    const w = await backupSheet()
    expect(w.find('header button.restore').exists()).toBe(false)
    expect(w.find('button.primary').exists()).toBe(false)
    expect(w.find('.actions button').exists()).toBe(false)
    expect(w.findComponent({ name: 'MoveMenu' }).exists()).toBe(false)
    expect(w.find('.list input.pick').exists()).toBe(false)
    expect(w.find('.list .pick').exists()).toBe(false)
    expect(w.find('.list button.buffer-toggle').exists()).toBe(false)
    expect(w.find('.list .favourite-buttons').exists()).toBe(false)
    expect(api.favourites).not.toHaveBeenCalled()
    // the filter stays, and the help without the boxes to tick
    expect(w.find('.actions input.filter').exists()).toBe(true)
    expect(w.get('.actions .help-line').text()).toBe('Click a row to see the item and where it sits.')
    await openTab(w, 'Overview')
    expect(w.findComponent({ name: 'MoveMenu' }).exists()).toBe(false)
    expect(w.find('.sheet-bar input.filter').exists()).toBe(true)
  })

  it('ignores the selection, the buffer and the favourites of the saves, same ids included, untouched', async () => {
    // items picked and put in the buffer on the sheet of the character of the saves, which has the same id
    const live = (id: string) => ({ ...full('Épée', 'inventory'), id, ownerId: '/Azula' }) as ItemRecord
    togglePick(live('/Azula#4'))
    togglePick(live('/Azula#9'))
    moveBuffer.entries = [buffered('/Azula#4', 'Épée')]
    favourites.lists = [{ name: 'Build', entries: [{ id: '0000aaaa', copies: [live('/Azula#4')] }] }] as never
    const w = await backupSheet()
    expect(w.find('.move-selection').exists()).toBe(false)
    expect(w.find('.list .pick').exists()).toBe(false)
    expect(w.find('.list').classes()).not.toContain('checking')
    expect(w.find('.list .buffer-mark').exists()).toBe(false)
    expect(w.find('.list .favourite-mark').exists()).toBe(false)
    expect(api.buffer).not.toHaveBeenCalled()
    // the selection of the saves stays whole (/Azula#9 is not in the copy)
    expect(pickCount()).toBe(2)
  })

  const WITH_MERC_BACKUP = { ...CHARACTER, folder: 'old', archived: true, hasMercenary: true }

  it('makes its layouts read-only, those of the sheet of the saves not', async () => {
    const w = await backupSheet()
    await openTab(w, 'Overview')
    expect(overviewLayout(w).props('readOnly')).toBe(true)
    await openTab(w, 'Character')
    expect(layoutPart(w, 'equipment').props('readOnly')).toBe(true)
    const live = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    expect(overviewLayout(live).props('readOnly')).toBe(false)
    await openTab(live, 'Character')
    expect(layoutPart(live, 'equipment').props('readOnly')).toBe(false)
    const merc = await backupSheet(WITH_MERC_BACKUP)
    await openTab(merc, 'Mercenary')
    expect(layoutPart(merc, 'mercenary').props('readOnly')).toBe(true)
  })

  it('Ctrl+click shows the card of the item without picking it', async () => {
    const w = await backupSheet()
    await w.findAll('.list .item')[1].trigger('click', { ctrlKey: true })
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(w.findComponent({ name: 'ItemSize' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(pickCount()).toBe(0)
  })

  it('does not show the block of the favourite lists of the item read, which the character sheet shows', async () => {
    const lists = [{ name: 'Build', entries: [{ id: '0000aaaa', copies: [{ id: '/Azula#4' }] }] }] as never
    vi.mocked(api.favourites).mockResolvedValue({ lists })
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: BACKUP_ITEMS } as never)
    favourites.lists = lists
    const live = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    await openTab(live, 'Items')
    await live.findAll('.list .item')[1].trigger('click')
    expect(live.find('.item-favourite-lists').text()).toContain('Build')
    const w = await backupSheet()
    await w.findAll('.list .item')[1].trigger('click')
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(w.find('.item-favourite-lists').exists()).toBe(false)
  })

  it('shows the set and the copies of the unique without a link to the characters of the saves', async () => {
    const w = await backupSheet()
    await w.findAll('.list .item')[0].trigger('click')
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Shako' })
    for (const name of ['SetPanel', 'UniquePanel', 'RunewordPanel']) {
      expect(w.findComponent({ name }).props('item'), name).toMatchObject({ name: 'Shako' })
      expect(w.findComponent({ name }).props('readOnly'), name).toBe(true)
    }
  })
})

describe('auras that count in the values with the skills', () => {
  const MODE: GameMode = { gameKind: 'expansion', hardcore: false }
  const aura = (key: string, name: string, levels: (number | null)[], sources: AuraOption['sources'] = []) => {
    const [origin, id] = key.split(':')
    const reaches = { reachesCharacter: true, reachesMercenary: true }
    return { key, skillId: Number(id), name, origin, levels, sources, levelSources: [], ...reaches } as AuraOption
  }
  const AURAS = [
    aura('item:122', 'Fanaticism', [null, 1], [{ name: 'Mania', itemId: 'mania', slot: 11 }]),
    aura('mercenary:98', 'Might', [18, 18]),
  ]
  const defense = (value: number) => statsWithSkills({ defense: { value, sources: [] } })
  /** sheet that the API gives for a choice of auras: the defense with the skills tells the one it counts */
  const answerOf = (auras?: string) => {
    const value = { 'item:122,mercenary:98': 1000, 'item:122': 2000, '': 3000 }[
      auras ?? 'item:122,mercenary:98'
    ]!
    return {
      ...EMPTY_SHEET,
      items: ITEMS,
      stats: { ...WEARER_STATS, withSkills: [defense(value), defense(value + 1)] },
      mercenary: INFO,
      mercenaryStats: { ...MERC, withSkills: [defense(value + 2), defense(value + 3)] },
      auras: AURAS,
    } as unknown as Sheet
  }
  const asked = () => vi.mocked(api.character).mock.calls.map((call) => call[2]?.auras)
  const skilled = (w: W) => tabPanel(w).get('table.combat td.skilled').text()
  const tick = (w: W, name: string, on: boolean) =>
    tabPanel(w)
      .findAll('.aura-choice label')
      .find((label) => label.text().startsWith(name))!
      .get('input')
      .setValue(on)

  beforeEach(() => {
    localStorage.clear()
    vi.spyOn(api, 'character').mockImplementation(async (_folder, _name, choice) => answerOf(choice?.auras))
  })
  afterEach(() => localStorage.clear())

  it('are offered under the statistics; the first reading asks for no choice', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    expect(tabPanel(w).get('.stats-main .aura-choice').findAll('input')).toHaveLength(1)
    expect(asked()).toEqual([undefined])
    expect(skilled(w)).toBe('1,000')
  })

  it('name the character or its mercenary, and the place of the item, in both tabs', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    await chooseWeaponSet(w, 'II')
    const lines = () =>
      tabPanel(w)
        .findAll('.aura-choice label')
        .map((label) => label.text().replace(/\s+/g, ' '))
    const expected = [
      'Fanaticism · lvl 1 (weapon set II) · Mania (Azula, right hand)',
      `Might · lvl 18 · mercenary (${INFO.name})`,
    ]
    expect(lines()).toEqual(expected)
    await openTab(w, 'Mercenary')
    expect(lines()).toEqual(expected)
  })

  it('are offered in the tab of the wearer that they reach only, without another reading', async () => {
    const [fanaticism, might] = AURAS
    const auras = [
      { ...fanaticism!, reachesMercenary: false },
      { ...might!, reachesCharacter: false },
    ]
    vi.mocked(api.character).mockResolvedValue({ ...answerOf(), auras })
    const w = await sheet(WITH_MERC, {}, 'Character')
    const names = () => tabPanel(w).findAll('.aura-choice label').map((label) => label.text().split(' ·')[0])
    await chooseWeaponSet(w, 'II')
    expect(names()).toEqual(['Fanaticism'])
    await openTab(w, 'Mercenary')
    expect(names()).toEqual(['Might'])
    expect(asked()).toEqual([undefined])
  })

  it('are read again when the user changes them; the former values stay until the answer', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    let give = () => {}
    vi.mocked(api.character).mockImplementationOnce(
      (_folder, _name, choice) => new Promise((resolve) => (give = () => resolve(answerOf(choice?.auras)))),
    )
    await tick(w, 'Might', false)
    expect(asked()).toEqual([undefined, 'item:122'])
    expect(auraChoice(MODE, '/Azula').off).toEqual(['mercenary:98'])
    expect(skilled(w)).toBe('1,000')
    give()
    await flushPromises()
    expect(skilled(w)).toBe('2,000')
    expect(asked()).toHaveLength(2)
  })

  it('keeps the values of the last choice, whatever the order of the answers', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    let give = () => {}
    vi.mocked(api.character).mockImplementationOnce(
      (_folder, _name, choice) => new Promise((resolve) => (give = () => resolve(answerOf(choice?.auras)))),
    )
    await tick(w, 'Might', false)
    await tick(w, 'Might', true)
    await flushPromises()
    give()
    await flushPromises()
    expect(asked()).toEqual([undefined, 'item:122', 'item:122,mercenary:98'])
    expect(skilled(w)).toBe('1,000')
  })

  it('are asked again when their tab opens after a reading that failed', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    vi.mocked(api.character).mockRejectedValueOnce(new Error('no answer'))
    await tick(w, 'Might', false)
    await flushPromises()
    expect(skilled(w)).toBe('1,000')
    await openTab(w, 'Mercenary')
    await flushPromises()
    expect(asked()).toEqual([undefined, 'item:122', 'item:122'])
    expect(skilled(w)).toBe('2,002')
    // read this time: opening a tab asks for nothing more
    await openTab(w, 'Character')
    expect(skilled(w)).toBe('2,000')
    expect(asked()).toHaveLength(3)
  })

  it('follow the choice remembered for the character, without showing the values of another one', async () => {
    switchAura(MODE, '/Azula', 'mercenary:98', false)
    let give = () => {}
    vi.mocked(api.character)
      .mockImplementationOnce(async () => answerOf())
      .mockImplementationOnce(
        (_folder, _name, choice) => new Promise((resolve) => (give = () => resolve(answerOf(choice?.auras)))),
      )
    const w = await sheet(WITH_MERC, {}, 'Character')
    expect(asked()).toEqual([undefined, 'item:122'])
    expect(tabPanel(w).text()).toBe('Loading…')
    give()
    await flushPromises()
    expect(skilled(w)).toBe('2,000')
    // the files changed: the same choice is asked again
    await w.setProps({ character: { ...WITH_MERC } })
    await flushPromises()
    expect(skilled(w)).toBe('2,000')
    expect(asked().at(-1)).toBe('item:122')
  })

  it('are the same in the Mercenary tab, which shows its values for the weapon set chosen there', async () => {
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    expect(skilled(w)).toBe('1,002')
    await chooseWeaponSet(w, 'II')
    expect(skilled(w)).toBe('1,003')
    await tabPanel(w).get('.stats-main .aura-choice input[type="checkbox"]').setValue(false)
    await tick(w, 'Might', false)
    await flushPromises()
    expect(asked().at(-1)).toBe('')
    expect(skilled(w)).toBe('3,003')
    await openTab(w, 'Character')
    expect(skilled(w)).toBe('3,001')
    expect(asked().at(-1)).toBe('')
  })

  it('leave out the aura of the other weapon set, in both tabs, without another reading', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    const names = () => tabPanel(w).findAll('.aura-choice label').map((label) => label.text().split(' ·')[0])
    expect(names()).toEqual(['Might'])
    await openTab(w, 'Mercenary')
    expect(names()).toEqual(['Might'])
    await chooseWeaponSet(w, 'II')
    expect(names()).toEqual(['Fanaticism', 'Might'])
    await openTab(w, 'Character')
    expect(names()).toEqual(['Fanaticism', 'Might'])
    expect(asked()).toEqual([undefined])
  })

  it('give the values of each sword, of the resistances and of the advanced statistics of the mercenary', async () => {
    const [grief, blade] = TWO_WEAPONS
    const withSkills = {
      ...statsWithSkills({ advanced: [advancedLine({ text: '+40% Enhanced Damage' })] }),
      resistances: {
        ...statsWithSkills().resistances,
        cold: [75, 60, 20].map((value) => ({ value, sources: [] })),
      },
    }
    const mercenaryStats: MercenaryStats = {
      ...MERC,
      damage: null,
      withSkills: [null, withSkills],
      twoWeapons: [
        { ...grief, withSkills: [null, grief.withSkills] },
        { ...blade, withSkills: [null, null] },
      ],
    }
    vi.mocked(api.character).mockResolvedValue({ ...answerOf(), mercenaryStats })
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    const values = () => tabPanel(w).findAll('td.skilled, tr.skilled td').map((td) => td.text())
    expect(values()).toEqual([])
    await chooseWeaponSet(w, 'II')
    expect(values()).toEqual(['1,742', '541–632', '75', '60', '20'])
    expect(tabPanel(w).get('.stats-advanced').text()).toContain('+40% Enhanced Damage')
  })

  it('leave the Mercenary tab without the choice of a weapon set when there is none', async () => {
    vi.mocked(api.character).mockResolvedValue({ ...answerOf(), auras: [] })
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    expect(weaponSetChoice(w).exists()).toBe(false)
    expect(tabPanel(w).find('.aura-choice').exists()).toBe(false)
  })

  it('leave the Mercenary tab without the choice of a weapon set when none reaches the mercenary', async () => {
    const auras = [{ ...AURAS[0]!, reachesMercenary: false }]
    vi.mocked(api.character).mockResolvedValue({ ...answerOf(), auras })
    expect(weaponSetChoice(await sheet(WITH_MERC, {}, 'Mercenary')).exists()).toBe(false)
  })

  it('are chosen on the sheet of a backup copy too, with the same remembered choice', async () => {
    switchAura(MODE, '/Azula', 'mercenary:98', false)
    vi.spyOn(api, 'backupCharacter').mockImplementation(async (_day, _folder, _name, choice) =>
      answerOf(choice?.auras),
    )
    const w = await sheet(WITH_MERC, { backupDay: '20261216-ROTW' }, 'Character')
    expect(skilled(w)).toBe('2,000')
    await chooseWeaponSet(w, 'II')
    await tick(w, 'Fanaticism', false)
    await flushPromises()
    expect(skilled(w)).toBe('3,001')
    expect(vi.mocked(api.backupCharacter).mock.calls).toEqual(
      [undefined, 'item:122', ''].map((auras) => ['20261216-ROTW', '', 'Azula', { auras }]),
    )
    expect(api.character).not.toHaveBeenCalled()
  })
})

describe('active skills chosen for a character', () => {
  const MODE: GameMode = { gameKind: 'expansion', hardcore: false }
  const life = (value: number) => statsWithSkills({ life: { value, sources: [] } })
  /** sheet that the API gives for the active skills asked: each one adds 100 to the life with the skills */
  const answerOf = (choice?: SheetChoice) => {
    const ids = choice?.timedSkills?.split(',') ?? []
    const offered = [SHOUT, CONCENTRATE, BATTLE_ORDERS].map((o) => {
      const chosen = ids.includes(o.id)
      return { ...o, chosen, active: chosen }
    })
    const values = (from: number) => (ids.length ? [life(from + 100 * ids.length), life(from)] : [null, null])
    return {
      ...EMPTY_SHEET,
      items: ITEMS,
      // Concentrate is offered with the weapon set I only
      stats: { ...WEARER_STATS, withSkills: values(1000), timedSkills: [offered, offered.filter((_, i) => i !== 1)] },
      mercenary: INFO,
      mercenaryStats: { ...MERC, withSkills: values(5000) },
    } as unknown as Sheet
  }
  const asked = () => vi.mocked(api.character).mock.calls.map((call) => call[2])
  /** life with the skills, '' when none changes it */
  const skilledLife = (w: W) => tabPanel(w).find('table.stats td.skilled')
  const offered = (w: W) =>
    tabPanel(w)
      .findAll('.stats-main .timed-skill-choice label')
      .map((l) => `${l.get('input').element.checked ? '[x]' : '[ ]'} ${l.text().split(' ·')[0]}`)
  const tick = (w: W, name: string, on = true) =>
    tabPanel(w)
      .findAll('.timed-skill-choice label')
      .find((label) => label.text().startsWith(name))!
      .get('input')
      .setValue(on)

  beforeEach(() => {
    localStorage.clear()
    vi.spyOn(api, 'character').mockImplementation(async (_folder, _name, choice) => answerOf(choice))
  })
  afterEach(() => localStorage.clear())

  it('are offered under the statistics, for the weapon set shown; none is active at first', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    expect(offered(w)).toEqual(['[ ] Shout', '[ ] Concentrate', '[ ] Battle Orders'])
    await chooseWeaponSet(w, 'II')
    expect(offered(w)).toEqual(['[ ] Shout', '[ ] Battle Orders'])
    expect(tabPanel(w).get('.timed-skill-choice').text()).not.toContain('weapon set')
    expect(asked()).toEqual([{}])
    expect(skilledLife(w).exists()).toBe(false)
  })

  it('are asked with a single request, the auras counted staying in it, the former values shown until the answer', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    let give = () => {}
    vi.mocked(api.character).mockImplementationOnce(
      (_folder, _name, choice) => new Promise((resolve) => (give = () => resolve(answerOf(choice)))),
    )
    await tick(w, 'Battle Orders')
    expect(offered(w)[2]).toBe('[x] Battle Orders')
    expect(skilledLife(w).exists()).toBe(false)
    give()
    await flushPromises()
    expect(skilledLife(w).text()).toBe('1,100')
    expect(asked()).toEqual([{}, { timedSkills: '149', auras: '' }])
  })

  it('keep the values of the last choice, whatever the order of the answers', async () => {
    const w = await sheet(WITH_MERC, {}, 'Character')
    let give = () => {}
    vi.mocked(api.character).mockImplementationOnce(
      (_folder, _name, choice) => new Promise((resolve) => (give = () => resolve(answerOf(choice)))),
    )
    await tick(w, 'Battle Orders')
    await tick(w, 'Shout')
    await flushPromises()
    give()
    await flushPromises()
    expect(skilledLife(w).text()).toBe('1,200')
    expect(asked()).toHaveLength(3)
  })

  it('are in the first request of the sheet once remembered, which is the only one', async () => {
    switchTimedSkill(MODE, '/Azula', BATTLE_ORDERS, true)
    const w = await sheet(WITH_MERC, {}, 'Character')
    expect(asked()).toEqual([{ timedSkills: '149' }])
    expect(offered(w)[2]).toBe('[x] Battle Orders')
    expect(skilledLife(w).text()).toBe('1,100')
  })

  it('are the same choice in the Mercenary tab, which offers those that change its values', async () => {
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    expect(tabPanel(w).get('.timed-skill-choice legend').text()).toBe('Active skills of the character')
    expect(offered(w)).toEqual(['[ ] Shout', '[ ] Battle Orders'])
    await tick(w, 'Shout')
    await flushPromises()
    expect(skilledLife(w).text()).toBe('5,100')
    await openTab(w, 'Character')
    expect(offered(w)).toEqual(['[x] Shout', '[ ] Concentrate', '[ ] Battle Orders'])
    expect(skilledLife(w).text()).toBe('1,100')
    expect(asked()).toHaveLength(2)
  })

  describe('skills that the items of the mercenary cast', () => {
    /** the same sheet, whose mercenary wears Treachery: its Fade adds 10 to its life with the skills */
    const withTreachery = (choice?: SheetChoice) => {
      const answer = answerOf(choice)
      const active = choice?.mercenaryTimedSkills === '267i'
      Object.assign(answer.stats!, { mercenaryTimedSkills: [{ ...TREACHERY_FADE, chosen: active, active }] })
      if (active) Object.assign(answer.mercenaryStats!, { withSkills: [life(5010), life(5010)] })
      return answer
    }
    const titles = (w: W) => tabPanel(w).findAll('.timed-skill-choice > legend').map((legend) => legend.text())

    beforeEach(() => {
      vi.mocked(api.character).mockImplementation(async (_folder, _name, choice) => withTreachery(choice))
    })

    it('have their block in its tab only, under the one of the character', async () => {
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      expect(titles(w)).toEqual(['Active skills of the character', 'Active skills of the mercenary'])
      await openTab(w, 'Character')
      expect(titles(w)).toEqual(['Active skills'])
    })

    it('are asked in a parameter of their own, the former values shown until the answer', async () => {
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      let give = () => {}
      vi.mocked(api.character).mockImplementationOnce(
        (_folder, _name, choice) => new Promise((resolve) => (give = () => resolve(withTreachery(choice)))),
      )
      await tick(w, 'Fade')
      expect(offered(w)).toContain('[x] Fade')
      expect(skilledLife(w).exists()).toBe(false)
      give()
      await flushPromises()
      expect(skilledLife(w).text()).toBe('5,010')
      expect(asked()).toEqual([{}, { mercenaryTimedSkills: '267i', auras: '' }])
    })
  })

  it('are chosen on the sheet of a backup copy too, with the same remembered choice', async () => {
    switchTimedSkill(MODE, '/Azula', SHOUT, true)
    const read = vi.spyOn(api, 'backupCharacter')
    read.mockImplementation(async (_day, _folder, _name, choice) => answerOf(choice))
    const w = await sheet(WITH_MERC, { backupDay: '20261216-ROTW' }, 'Character')
    expect(skilledLife(w).text()).toBe('1,100')
    await tick(w, 'Battle Orders')
    await flushPromises()
    expect(skilledLife(w).text()).toBe('1,200')
    expect(read.mock.calls.map((call) => call[3])).toEqual([
      { timedSkills: '138' },
      { timedSkills: '138,149', auras: '' },
    ])
    expect(api.character).not.toHaveBeenCalled()
  })
})

describe('skills chosen for the buttons', () => {
  const MODE: GameMode = { gameKind: 'expansion', hardcore: false }
  /** answer whose defense tells the request that it answers */
  const answerOf = (value: number, over: object = {}) =>
    ({
      ...EMPTY_SHEET,
      items: ITEMS,
      stats: { ...WEARER_STATS, defense: [detailedValue(5, value), detailedValue(5, value)], ...over },
      mercenary: INFO,
      mercenaryStats: MERC,
    }) as unknown as Sheet
  const defense = (w: W) => combat(w, 'character')[0]![2]
  const might = (skillId: number) => ({
    usable: [ATTACK, MIGHT],
    left: skillButton(0),
    right: skillButton(skillId),
    auras: [],
  })

  beforeEach(() => {
    localStorage.clear()
    vi.spyOn(api, 'character').mockResolvedValue(answerOf(100))
  })
  afterEach(() => localStorage.clear())

  it('are in the first request of the sheet, with the active skills', async () => {
    chooseSkill(MODE, '/Azula', 'leftSkill1', 0, 97)
    chooseSkill(MODE, '/Azula', 'rightSkill2', 98, 0)
    switchTimedSkill(MODE, '/Azula', BATTLE_ORDERS, true)
    await sheet(CHARACTER)
    expect(vi.mocked(api.character).mock.calls).toEqual([
      ['', 'Azula', { leftSkill1: 0, rightSkill2: 98, timedSkills: '149' }],
    ])
  })

  it('stay in the request that the choice of the auras asks for', async () => {
    chooseSkill(MODE, '/Azula', 'rightSkill1', 98, 0)
    switchAura(MODE, '/Azula', 'mercenary:98', false)
    const auras = [
      { key: 'mercenary:98', skillId: 98, name: 'Might', origin: 'mercenary', levels: [18, 18], sources: [] },
    ]
    vi.mocked(api.character).mockResolvedValue({ ...answerOf(100), auras } as unknown as Sheet)
    await sheet(CHARACTER)
    expect(vi.mocked(api.character).mock.calls.map((call) => call[2])).toEqual([
      { rightSkill1: 98 },
      { rightSkill1: 98, auras: '' },
    ])
  })

  it('are in the request of the sheet of a backup copy too', async () => {
    chooseSkill(MODE, '/Azula', 'rightSkill1', 98, 0)
    vi.spyOn(api, 'backupCharacter').mockResolvedValue(answerOf(100))
    await sheet(CHARACTER, { backupDay: '20261216-ROTW' })
    expect(api.backupCharacter).toHaveBeenCalledWith('20261216-ROTW', '', 'Azula', { rightSkill1: 98 })
  })

  it('are read again with the character; a late answer to an older choice does not replace the last one', async () => {
    const w = await sheet(CHARACTER, {}, 'Character')
    let giveOlder = () => {}
    vi.mocked(api.character)
      .mockImplementationOnce(() => new Promise((resolve) => (giveOlder = () => resolve(answerOf(200)))))
      .mockResolvedValueOnce(answerOf(300))
    chooseSkill(MODE, '/Azula', 'rightSkill1', 98, 0)
    await w.setProps({ character: { ...CHARACTER } })
    chooseSkill(MODE, '/Azula', 'rightSkill1', 113, 0)
    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()
    expect(vi.mocked(api.character).mock.calls.map((call) => call[2]?.rightSkill1)).toEqual([undefined, 98, 113])
    expect(defense(w)).toBe('300')
    giveOlder()
    await flushPromises()
    expect(defense(w)).toBe('300')
  })

  it('offer the weapon set in the Mercenary tab when the right button of a set holds an aura', async () => {
    const offered = async (skillButtons: unknown[]) => {
      vi.mocked(api.character).mockResolvedValue(answerOf(100, { skillButtons }))
      return weaponSetChoice(await sheet(WITH_MERC, {}, 'Mercenary')).exists()
    }
    expect(await offered([might(0), might(98)])).toBe(true)
    expect(await offered([might(0), might(0)])).toBe(false)
    expect(await offered([null, null])).toBe(false)
  })
  describe('in the Skills block of the Character tab', () => {
    const buttons = (left: number, right: number, over: object = {}) => ({
      usable: [ATTACK, SMITE, MIGHT],
      left: skillButton(left, over),
      right: skillButton(right),
      auras: [] as ItemAura[],
    })
    const TREES = [
      { name: 'Combat Skills', skills: [] },
      { name: 'Offensive Auras', skills: [] },
    ]
    /** answer with these skills on the buttons of the two weapon sets, and the names of their trees */
    const withTrees = (value: number, skillButtons: unknown[]) =>
      ({
        ...answerOf(value, { skillButtons }),
        skills: { trees: TREES, itemSkills: [], bonuses: [[], []] },
      }) as unknown as Sheet
    const cards = (w: W) => tabPanel(w).findAllComponents({ name: 'SelectedSkillCard' })
    const shown = (w: W) =>
      tabPanel(w)
        .findAll('.skill-card')
        .map((c) => [c.get('.side').text(), c.get('.name').text(), c.findAll('.note').map((n) => n.text())])
    const requests = () => vi.mocked(api.character).mock.calls.map((call) => call[2])
    const opened = (skillButtons: unknown[] = [buttons(97, 98), buttons(0, 0)], character = CHARACTER) => {
      vi.mocked(api.character).mockResolvedValue(withTrees(100, skillButtons))
      return sheet(character, {}, 'Character')
    }
    const NO_DAMAGE = 'No damage to show for this skill.'

    it('are under the doll, for the weapon set shown', async () => {
      const w = await opened()
      const block = tabPanel(w).get('.selected-skills')
      expect(layoutPart(w, 'equipment').element.nextElementSibling).toBe(block.element)
      expect(shown(w)).toEqual([
        ['Left', 'Smite', [NO_DAMAGE]],
        ['Right', 'Might', ['Active aura: it counts in the column “With skills”.']],
      ])
      await chooseWeaponSet(w, 'II')
      expect(shown(w)).toEqual([
        ['Left', 'Attack', [NO_DAMAGE]],
        ['Right', 'Attack', [NO_DAMAGE]],
      ])
    })

    describe('with Enchant among the active skills', () => {
      const POISON_AND_FIRE = [poisonLine(5, 9), damageLine('fire', 1, 2)]
      const hits = [skillHit({ attackRating: null, damage: POISON_AND_FIRE })]
      /** colour of a damage of the character, with the skills then on the card of its left button */
      const colors = (w: W) =>
        ['.stats-main table.combat td.skilled', '.skill-card .values td'].map((cell) =>
          tabPanel(w).get(cell).classes().at(-1),
        )
      const enchanted = (timedSkills: TimedSkillOption[][]) => {
        const hit = { values: skillValues({ kind: 'hits', hits }) }
        const sheetOf = withTrees(100, [buttons(0, 0, hit), buttons(0, 0, hit)])
        const skills = statsWithSkills({ damage: POISON_AND_FIRE })
        Object.assign(sheetOf.stats, { withSkills: [skills, skills], timedSkills })
        vi.mocked(api.character).mockResolvedValue(sheetOf)
        return sheet(CHARACTER, {}, 'Character')
      }
      const active = (skill: TimedSkillOption) => ({ ...skill, chosen: true, active: true })

      it('show in red the damages of the character that count it, with the weapon set where it is active', async () => {
        const w = await enchanted([[active(ENCHANT)], []])
        expect(colors(w)).toEqual(['fire', 'fire'])
        await chooseWeaponSet(w, 'II')
        expect(colors(w)).toEqual(['poison', 'poison'])
      })

      it('show in red the damages of the character when the Enchant of an item is the active one', async () => {
        const limb = { ...ENCHANT, id: '52i', item: { name: 'Demon Limb', trigger: 'charges', chance: null } as const }
        expect(colors(await enchanted([[ENCHANT, active(limb)], []]))).toEqual(['fire', 'fire'])
      })

      it('keep the colour of the elements when it is not active, or when another skill is', async () => {
        const w = await enchanted([[{ ...ENCHANT, chosen: true }, active(BATTLE_ORDERS)], []])
        expect(colors(w)).toEqual(['poison', 'poison'])
      })
    })

    it('draw the damage of Dragon Talon in the colour of the normal attack of the weapon set shown', async () => {
      const talon = usableSkill(255, 'Dragon Talon')
      const kick = skillButton(255, { values: skillValues({ kind: 'hits', hits: [skillHit({ attackRating: null })] }) })
      const both = { usable: [talon], left: kick, right: kick, auras: [] }
      const answer = withTrees(100, [both, both])
      Object.assign(answer.stats, { damage: [[damageLine('cold', 15, 45)], [damageLine('lightning', 2, 18)]] })
      vi.mocked(api.character).mockResolvedValue(answer)
      const w = await sheet(CHARACTER, {}, 'Character')
      const color = () => tabPanel(w).get('.skill-card .values td').classes().at(-1)
      expect(color()).toBe('cold')
      await chooseWeaponSet(w, 'II')
      expect(color()).toBe('lightning')
    })

    describe('with the auras of the items that deal a damage around the character', () => {
      const AROUND = 'Damage around the character. The maximum is for the closest enemies.'
      const withAuras = (first: ItemAura[], second: ItemAura[] = []) => [
        { ...buttons(97, 98), auras: first },
        { ...buttons(0, 0), auras: second },
      ]

      it('have a card each after the two buttons, for the weapon set shown, with nothing to choose', async () => {
        const w = await opened(withAuras([HOLY_SHOCK], [{ ...HOLY_SHOCK, level: 30 }]))
        expect(shown(w).map(([side, name]) => [side, name])).toEqual([
          ['Left', 'Smite'],
          ['Right', 'Might'],
          ['Aura', 'Holy Shock'],
        ])
        const last = () => tabPanel(w).findAll('.skill-card').at(-1)!
        expect(last().findAll('.note').map((note) => note.text())).toEqual([AROUND])
        expect(last().find('.trigger').exists()).toBe(false)
        expect(last().get('.levels').text()).toBe('lvl\u00a015')
        expect(last().findAll('.values tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))).toEqual([
          ['Lightning damage', '1–450'],
        ])
        expect(w.find('.selected-skills .reset').exists()).toBe(false)
        await chooseWeaponSet(w, 'II')
        expect(last().get('.levels').text()).toBe('lvl\u00a030')
      })

      it('open the card of the item named in the detail of the damage', async () => {
        const w = await opened(withAuras([HOLY_SHOCK]))
        cards(w)[2]!.vm.$emit('pick', 'Shako')
        await flushPromises()
        expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Shako' })
      })

      it('lose the card with the aura, once the answer no longer holds it', async () => {
        const w = await opened(withAuras([HOLY_SHOCK]))
        vi.mocked(api.character).mockResolvedValue(withTrees(100, withAuras([])))
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(cards(w)).toHaveLength(2)
      })

      it('say what the damage is in French, the aura named in the language of the items', async () => {
        const w = await opened(withAuras([HOLY_SHOCK]))
        store.status = { language: 'fr', itemLanguage: 'en' } as Status
        await flushPromises()
        expect(shown(w)[2]).toEqual([
          'Aura',
          'Holy Shock',
          ['Dégâts autour du personnage. Le maximum vaut pour les ennemis les plus proches.'],
        ])
      })
    })

    it('tell what they count of the active skills, and that the choice is in their block', async () => {
      const counted = async (over: object) => shown(await opened([buttons(97, 0, over), null]))[0]![2][0]
      expect(await counted({ holyShield: false })).toBe(
        'Without Holy Shield. To count it, tick it in “Active skills”.',
      )
      expect(await counted({ holyShield: true })).toBe('With Holy Shield, ticked in “Active skills”.')
      const BOTH = ['werewolf', 'werebear']
      expect(await counted({ shapes: BOTH, shape: 'werebear' })).toBe(
        'Values with Werebear. The shape is chosen in “Active skills”.',
      )
      expect(await counted({ shapes: ['werewolf'], shape: 'werewolf' })).toBe(NO_DAMAGE)
    })

    it('tell it in the language of the interface, the skills named in the one of the items', async () => {
      const w = await opened([buttons(97, 0, { holyShield: false }), null])
      store.status = { language: 'fr', itemLanguage: 'en' } as Status
      await flushPromises()
      expect(shown(w)[0]![2][0]).toBe(
        'Sans Holy Shield. Pour le compter, cochez-le dans «\u00a0Compétences actives\u00a0».',
      )
    })

    it('offer to each button the skills that it accepts, under the trees of the class', async () => {
      const w = await opened()
      const combat = [
        { name: null, skills: [ATTACK] },
        { name: 'Combat Skills', skills: [SMITE] },
      ]
      expect([0, 1].map((i) => cards(w)[i]!.props('groups'))).toEqual([
        combat,
        [...combat, { name: 'Offensive Auras', skills: [MIGHT] }],
      ])
    })

    it('have no block for a mule nor without skills on the buttons', async () => {
      expect((await opened([null, null])).find('.selected-skills').exists()).toBe(false)
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const mule = await opened(undefined, { ...CHARACTER, name: 'MuleA' })
      expect(mule.find('.selected-skills').exists()).toBe(false)
    })

    it('are chosen with a single request, the former values shown until the answer', async () => {
      const w = await opened()
      let give = () => {}
      vi.mocked(api.character).mockImplementationOnce(
        () => new Promise((resolve) => (give = () => resolve(withTrees(200, [buttons(0, 98), null])))),
      )
      await cards(w)[0]!.get('.trigger').trigger('click')
      await cards(w)[0]!.get('[aria-label="Attack"]').trigger('click')
      await flushPromises()
      expect(requests()).toEqual([{}, { leftSkill1: 0, auras: '' }])
      expect(defense(w)).toBe('100')
      expect(shown(w)[0]![1]).toBe('Smite')
      give()
      await flushPromises()
      expect(defense(w)).toBe('200')
      expect(shown(w)[0]![1]).toBe('Attack')
    })

    it('are chosen for the second weapon set too, the auras counted staying in the request', async () => {
      switchAura(MODE, '/Azula', 'mercenary:98', false)
      const w = await opened()
      await chooseWeaponSet(w, 'II')
      cards(w)[1]!.vm.$emit('choose', 98)
      await flushPromises()
      expect(requests().at(-1)).toEqual({ rightSkill2: 98, auras: '' })
    })

    it('ask for the default auras again after a reading that failed', async () => {
      const w = await opened()
      vi.mocked(api.character).mockRejectedValueOnce(new ApiError(500, 'IO', 'disk full'))
      cards(w)[0]!.vm.$emit('choose', 0)
      await flushPromises()
      expect(store.toasts.map((toast) => toast.text)).toEqual(['disk full'])
      cards(w)[0]!.vm.$emit('choose', 97)
      await flushPromises()
      expect(requests().slice(1)).toEqual([{ leftSkill1: 0, auras: '' }, {}])
    })

    it('go back to those of the game', async () => {
      const w = await opened()
      const back = () => w.find('.selected-skills .reset')
      expect(back().exists()).toBe(false)
      cards(w)[0]!.vm.$emit('choose', 0)
      await flushPromises()
      expect(requests().at(-1)).toMatchObject({ leftSkill1: 0 })
      await back().trigger('click')
      await flushPromises()
      expect(requests().at(-1)).toEqual({ auras: '' })
      expect(back().exists()).toBe(false)
      expect(skillChoice(MODE, '/Azula')).toEqual({})
    })

    it('go back with the active skills, unticked at once, and the auras left as they are', async () => {
      switchTimedSkill(MODE, '/Azula', BATTLE_ORDERS, true)
      switchAura(MODE, '/Azula', 'item:122', false)
      const stored = auraChoice(MODE, '/Azula')
      const w = await opened()
      const timedSkills = [[BATTLE_ORDERS], [BATTLE_ORDERS]]
      const answer = answerOf(100, { skillButtons: [buttons(97, 98), null], timedSkills })
      vi.mocked(api.character).mockResolvedValue(answer)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      const back = () => w.find('.selected-skills .reset')
      const box = () => w.get<HTMLInputElement>('.timed-skill-choice input').element
      expect(box().checked).toBe(true)
      expect(back().attributes('title')).toBe('This also unticks all the active skills.')
      let give = () => {}
      vi.mocked(api.character).mockImplementationOnce(
        () => new Promise((resolve) => (give = () => resolve(answer))),
      )
      await back().trigger('click')
      expect(box().checked).toBe(false)
      expect(requests().at(-1)).toEqual({ auras: '' })
      give()
      await flushPromises()
      expect(back().exists()).toBe(false)
      expect(timedSkillChoice(MODE, '/Azula')).toEqual([])
      expect(auraChoice(MODE, '/Azula')).toEqual(stored)
    })

    it('do not go back with the skills that the items of the mercenary cast, which stay in the request', async () => {
      switchTimedSkill(MODE, '/Azula', BATTLE_ORDERS, true)
      switchTimedSkill(MODE, '/Azula', TREACHERY_FADE, true, 'mercenaryTimedSkills')
      const w = await opened()
      expect(requests().at(-1)).toEqual({ timedSkills: '149', mercenaryTimedSkills: '267i' })
      await w.get('.selected-skills .reset').trigger('click')
      await flushPromises()
      expect(requests().at(-1)).toEqual({ mercenaryTimedSkills: '267i', auras: '' })
      expect(w.find('.selected-skills .reset').exists()).toBe(false)
    })

    it('show the card of an item named in the detail of their values', async () => {
      const w = await opened()
      cards(w)[0]!.vm.$emit('pick', 'Shako')
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Shako' })
    })

    it('are chosen on the sheet of a backup copy, read in that copy', async () => {
      const read = vi.spyOn(api, 'backupCharacter')
      read.mockResolvedValue(withTrees(100, [buttons(97, 98), null]))
      const w = await sheet(CHARACTER, { backupDay: '20261216-ROTW' }, 'Character')
      cards(w)[0]!.vm.$emit('choose', 0)
      await flushPromises()
      expect(read).toHaveBeenLastCalledWith('20261216-ROTW', '', 'Azula', { leftSkill1: 0, auras: '' })
      expect(api.character).not.toHaveBeenCalled()
    })
  })
  describe('in the Skills block of the Mercenary tab', () => {
    const FIRE_BOLT = mercenarySkill(36, 'Fire Bolt')
    const FIRE_BALL = mercenarySkill(47, 'Fire Ball')
    const NONE = skillValues()
    /** skills of a mercenary of act 3, `skillId` being the one shown */
    const sorcerer = (skillId: number) =>
      mercenarySkills({
        usable: [FIRE_BOLT, FIRE_BALL],
        attack: { skillId, defaultSkillId: 36, level: 23, values: [NONE, NONE] },
        aura: null,
      })
    const withMercenary = (skills = mercenarySkills()) => ({
      ...answerOf(100, { skillButtons: [might(0), might(98)] }),
      mercenaryStats: { ...MERC, skills },
    })
    const opened = (skills?: MercenarySkills, character: CharacterInfo = WITH_MERC) => {
      vi.mocked(api.character).mockResolvedValue(withMercenary(skills))
      return sheet(character, {}, 'Mercenary')
    }
    const cards = (w: W) => tabPanel(w).findAllComponents({ name: 'SelectedSkillCard' })
    const names = (w: W) =>
      tabPanel(w)
        .findAll('.skill-card')
        .map((c) => [c.get('.side').text(), c.get('.name').text()])
    const back = (w: W) => tabPanel(w).find('.selected-skills .reset')
    const lastRequest = () => vi.mocked(api.character).mock.lastCall![2]

    it('are under the doll: its attack skill, then its aura, always active and without a menu', async () => {
      const w = await opened()
      const block = tabPanel(w).get('.selected-skills')
      expect(layoutPart(w, 'mercenary').element.nextElementSibling).toBe(block.element)
      expect(names(w)).toEqual([
        ['Attack', 'Jab'],
        ['Aura', 'Holy Freeze'],
      ])
      const [attack, aura] = tabPanel(w).findAll('.skill-card')
      expect(attack!.find('.trigger').exists()).toBe(true)
      expect(attack!.get('.points').attributes('title')).toBe('Level without its items')
      expect(aura!.find('.trigger').exists()).toBe(false)
      expect(aura!.get('.values').text()).toContain('38–41')
      expect(aura!.get('.note').text()).toBe('It is always active.')
    })

    it('have the level that their values count, raised by Battle Command, unlike the one of the menu', async () => {
      const { attack, aura } = mercenarySkills()
      const w = await opened(
        mercenarySkills({ attack: { ...attack, level: 24 }, aura: { ...aura!, level: 19 } }),
      )
      const levels = tabPanel(w).findAll('.skill-card .levels')
      expect(levels.map((l) => l.text().replace(/\s+/g, ' '))).toEqual(['lvl 24 (23)', 'lvl 19 (16)'])
      await cards(w)[0]!.get('.trigger').trigger('click')
      expect(cards(w)[0]!.find('[aria-label^="Jab"]').attributes('aria-label')).toContain('lvl 23')
    })

    it('follow the weapon set of the character', async () => {
      const w = await opened()
      const damage = () => tabPanel(w).get('.skill-card .values').text()
      expect(damage()).toContain('10–50')
      await chooseWeaponSet(w, 'II')
      expect(damage()).toContain('30–50')
    })

    it('have no card for the aura of a mercenary without one', async () => {
      const w = await opened(sorcerer(36))
      expect(names(w)).toEqual([['Attack', 'Fire Bolt']])
      expect(cards(w)[0]!.props('groups')).toEqual([{ name: null, skills: [FIRE_BOLT, FIRE_BALL] }])
    })

    it('are chosen, then left by the way back, without a change to the choices of the character', async () => {
      chooseSkill(MODE, '/Azula', 'leftSkill1', 0, 97)
      switchTimedSkill(MODE, '/Azula', BATTLE_ORDERS, true)
      const w = await opened(sorcerer(36))
      expect(back(w).exists()).toBe(false)
      vi.mocked(api.character).mockResolvedValue(withMercenary(sorcerer(47)))
      cards(w)[0]!.vm.$emit('choose', 47)
      await flushPromises()
      expect(lastRequest()).toEqual({ leftSkill1: 0, mercenarySkill: 47, timedSkills: '149', auras: '' })
      expect(names(w)).toEqual([['Attack', 'Fire Ball']])
      expect(back(w).text()).toBe('↺ Back to the default skill')
      expect(back(w).attributes('title')).toBeUndefined()
      vi.mocked(api.character).mockResolvedValue(withMercenary(sorcerer(36)))
      await back(w).trigger('click')
      await flushPromises()
      expect(lastRequest()).toEqual({ leftSkill1: 0, timedSkills: '149', auras: '' })
      expect(back(w).exists()).toBe(false)
    })

    it('fall back on the default skill for another mercenary, with nothing to go back to', async () => {
      chooseMercenarySkill(MODE, '/Azula', 47, 36)
      const w = await opened()
      expect(lastRequest()).toEqual({ mercenarySkill: 47 })
      expect(names(w)[0]).toEqual(['Attack', 'Jab'])
      expect(back(w).exists()).toBe(false)
    })

    it('do not make the Character tab offer the skills of the game', async () => {
      chooseMercenarySkill(MODE, '/Azula', 47, 36)
      vi.mocked(api.character).mockResolvedValue(
        answerOf(100, {
          skillButtons: [{ usable: [ATTACK], left: skillButton(0), right: skillButton(0), auras: [] }, null],
        }),
      )
      const w = await sheet(CHARACTER, {}, 'Character')
      expect(tabPanel(w).find('.selected-skills').exists()).toBe(true)
      expect(back(w).exists()).toBe(false)
    })

    it('show the card of an item named in the detail of their values', async () => {
      const w = await opened()
      cards(w)[0]!.vm.$emit('pick', 'Shako')
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Shako' })
    })

    it('have no block for a mule nor without the statistics of the mercenary', async () => {
      vi.mocked(api.character).mockResolvedValue({ ...withMercenary(), mercenaryStats: null })
      const unknown = await sheet(WITH_MERC, {}, 'Mercenary')
      expect(unknown.find('.selected-skills').exists()).toBe(false)
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const mule = await opened(undefined, { ...WITH_MERC, name: 'MuleA' })
      expect(mule.find('.selected-skills').exists()).toBe(false)
    })
  })
})
