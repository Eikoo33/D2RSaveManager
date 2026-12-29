/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CharacterDetail as Sheet,
  type CharacterStats,
  type ItemRecord,
  type SheetChoice,
  type Status,
} from '../../api'
import {
  advanced,
  CHARACTER,
  chooseWeaponSet,
  combat,
  EMPTY_SHEET,
  full,
  INFO,
  MERC,
  openTab,
  resetSheet,
  strength,
  STUBS,
  tabPanel,
  text,
  tooltipItem,
  type W,
  WEARER_STATS,
} from '../../characterSheet.fixture'
import { ATTACK, skillButton, SMITE } from '../../selectedSkills.fixture'
import { advancedLine, statValues, TWO_WEAPONS } from '../../statValues.fixture'
import { SHOUT } from '../../timedSkills.fixture'
import { store } from '../../store'
import CharacterDetail from './CharacterDetail.vue'

enableAutoUnmount(afterEach)
beforeEach(() => {
  localStorage.clear()
  resetSheet()
  vi.spyOn(api, 'character').mockImplementation(async (_folder, _name, choice) => answerOf(choice))
})

const START =
  'Simulate the exchange of the two weapons: the values of this tab are computed again. Your saves are not modified.'
const STOP = 'Stop the simulation: put the two weapons back in place.'

/** weapon in a hand of the character: its slot is its `x` */
const held = (id: string, x: number) => ({ ...full(id, 'equipped'), x, y: 0 }) as ItemRecord
const GRIEF = held('grief', 4)
const BLADE = held('phase-blade', 5)
const ITEMS = [GRIEF, BLADE, held('axe', 11), held('mace', 12), { ...held('Insight', 4), location: 'mercenary' }]
const [grief, blade] = TWO_WEAPONS as [(typeof TWO_WEAPONS)[0], (typeof TWO_WEAPONS)[0]]

/**
 * sheet that the API gives: two weapons in each set. A set whose weapons are exchanged has them in the other order, and
 * other values: strength, advanced statistics, skill of the left button, level of its active skill
 */
function answerOf(choice: SheetChoice = {}, over: Partial<CharacterStats> = {}): Sheet {
  const exchanged = [!!choice.exchangedHands1, !!choice.exchangedHands2]
  const perSet = <T>(real: T, simulated: T) => exchanged.map((on) => (on ? simulated : real))
  const buttons = (left: number) => ({
    usable: [ATTACK, SMITE],
    left: skillButton(left),
    right: skillButton(0),
    auras: [],
  })
  return {
    ...EMPTY_SHEET,
    items: ITEMS,
    mercenary: INFO,
    mercenaryStats: { ...MERC, equipped: statValues({ strength: exchanged.includes(true) ? 999 : 130 }) },
    stats: {
      ...WEARER_STATS,
      damage: [null, null],
      equipped: perSet(statValues({ strength: 45 }), statValues({ strength: 77 })),
      advanced: perSet([advancedLine({ text: '10% real' })], [advancedLine({ text: '20% simulated' })]),
      skillButtons: perSet(buttons(0), buttons(97)),
      timedSkills: perSet([SHOUT], [{ ...SHOUT, level: 14 }]),
      twoWeapons: perSet([grief, blade], [blade, grief]),
      ...over,
    },
  } as unknown as Sheet
}

/** sheet drawn with its real layout, on one of its tabs */
async function opened(tab = 'Character', extra: Record<string, unknown> = {}) {
  const w = mount(CharacterDetail, {
    props: { character: CHARACTER, folders: [], ...extra },
    global: { stubs: STUBS.filter((s) => s !== 'CharacterLayout') },
  })
  await flushPromises()
  if (tab !== 'Overview') await openTab(w, tab)
  return w
}
const button = (w: W) => w.find('button.exchange')
async function press(w: W) {
  await button(w).trigger('click')
  await flushPromises()
}
/** items drawn in the right hand then in the left hand */
const hands = (w: W) =>
  ['1 / span 2', '7 / span 2'].map(
    (columns) =>
      w
        .findAll<HTMLElement>('.doll .slot')
        .find((s) => s.element.style.gridColumn === columns && s.element.style.gridRow === '2 / span 4')!
        .get('.tile').attributes('data-item-id'),
  )
const notice = (w: W) => w.find('.simulation')
/** what the Character tab shows: its tiles, its button, its notice and its values */
const shown = (w: W) => ({
  hands: hands(w),
  outlined: w.findAll('.tile.exchanged').length,
  pressed: button(w).attributes('aria-pressed'),
  notice: notice(w).exists(),
  strength: strength(w, 'character', 'Statistics')[1],
  weapons: combat(w, 'character').flatMap((row) => (row.length === 1 ? row : [])),
  advanced: advanced(w, 'character'),
  skill: w.findComponent({ name: 'SelectedSkills' }).props('cards')[0].button.skillId,
  timed: text(w.get('.timed-skill-choice label').text()),
})
const REAL = {
  hands: ['grief', 'phase-blade'],
  outlined: 0,
  pressed: 'false',
  notice: false,
  strength: '45',
  weapons: ['Grief', 'Phase Blade'],
  advanced: ['10% real'],
  skill: 0,
  timed: 'Shout · lvl 13 (weapon set II)',
}
const SIMULATED = {
  hands: ['phase-blade', 'grief'],
  outlined: 2,
  pressed: 'true',
  notice: true,
  strength: '77',
  weapons: ['Phase Blade', 'Grief'],
  advanced: ['20% simulated'],
  skill: 97,
  timed: 'Shout · lvl 14 (weapon set II)',
}
/** the same with the weapon set II, whose level of Shout is its own */
const REAL_II = { ...REAL, hands: ['axe', 'mace'], timed: 'Shout · lvl 13' }
const SIMULATED_II = { ...SIMULATED, hands: ['mace', 'axe'], timed: 'Shout · lvl 14' }
/** exchanges asked by each reading of the sheet: set I, set II */
const asked = () =>
  vi.mocked(api.character).mock.calls.map(([, , c]) => [c?.exchangedHands1, c?.exchangedHands2])

/** answers of the API kept waiting, in the order of the requests */
function pending() {
  const waiting: { choice?: SheetChoice; answer: (sheet?: Sheet) => Promise<void>; fail: () => Promise<void> }[] = []
  vi.mocked(api.character).mockImplementation(
    (_folder, _name, choice) =>
      new Promise((resolve, reject) =>
        waiting.push({
          choice,
          answer: async (sheet = answerOf(choice)) => {
            resolve(sheet)
            await flushPromises()
          },
          fail: async () => {
            reject(new ApiError(500, 'INTERNAL_ERROR', 'no answer'))
            await flushPromises()
          },
        }),
      ),
  )
  return waiting
}

describe('exchange of the two weapons: button', () => {
  it('stands between the hands of the doll, says what it does, and changes the whole tab at each click', async () => {
    const w = await opened()
    expect(shown(w)).toEqual(REAL)
    expect(button(w).element.parentElement).toBe(w.get('.doll').element)
    expect(button(w).text()).toBe('')
    expect(button(w).attributes()).toMatchObject({ title: START, 'aria-label': START })
    expect(asked()).toEqual([[undefined, undefined]])
    await press(w)
    expect(shown(w)).toEqual(SIMULATED)
    expect(button(w).attributes()).toMatchObject({ title: STOP, 'aria-label': STOP })
    expect(text(notice(w).text())).toBe('Simulation. The two weapons are exchanged. Your saves are not modified.')
    expect(notice(w).element.previousElementSibling).toBe(w.get('.wearer-doll').element)
    await press(w)
    expect(shown(w)).toEqual(REAL)
    expect(button(w).attributes('title')).toBe(START)
  })

  it('is written in the language of the interface', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = mount(CharacterDetail, {
      props: { character: CHARACTER, folders: [] },
      global: { stubs: STUBS.filter((s) => s !== 'CharacterLayout') },
    })
    await flushPromises()
    await openTab(w, 'Personnage')
    expect(button(w).attributes('title')).toBe(
      "Simuler l'échange des deux armes : les valeurs de cet onglet sont recalculées. Vos sauvegardes ne sont pas modifiées.",
    )
    await press(w)
    expect(button(w).attributes('title')).toBe('Arrêter la simulation : remettre les deux armes à leur place.')
    expect(text(notice(w).text())).toBe(
      'Simulation. Les deux armes sont échangées. Vos sauvegardes ne sont pas modifiées.',
    )
  })

  it('is there only for a weapon set with two usable weapons, and on the Character tab alone', async () => {
    vi.mocked(api.character).mockResolvedValue(answerOf({}, { twoWeapons: [null, [grief, blade]] }))
    const w = await opened()
    expect(button(w).exists()).toBe(false)
    await chooseWeaponSet(w, 'II')
    expect(button(w).exists()).toBe(true)
    for (const tab of ['Overview', 'Mercenary']) {
      await openTab(w, tab)
      expect(w.find('.doll').exists(), tab).toBe(true)
      expect(button(w).exists(), tab).toBe(false)
    }
    vi.mocked(api.character).mockResolvedValue(answerOf({}, { twoWeapons: undefined }))
    expect(button(await opened()).exists()).toBe(false)
  })

  it('works on the sheet of a backup copy, read in that copy', async () => {
    vi.spyOn(api, 'backupCharacter').mockImplementation(async (_day, _folder, _name, choice) => answerOf(choice))
    const w = await opened('Character', { backupDay: '20261216-ROTW' })
    await press(w)
    expect(shown(w)).toEqual(SIMULATED)
    expect(vi.mocked(api.backupCharacter).mock.lastCall).toEqual([
      '20261216-ROTW',
      '',
      'Azula',
      expect.objectContaining({ exchangedHands1: true }),
    ])
    expect(api.character).not.toHaveBeenCalled()
  })

  it('opens the card of the weapon clicked, which keeps its real slot', async () => {
    const w = await opened()
    await press(w)
    await w.get('.tile[data-item-id="grief"]').trigger('click')
    await flushPromises()
    expect(tooltipItem(w).props('item')).toEqual(GRIEF.item)
    expect(w.findComponent({ name: 'ItemCardColumn' }).props('place')).toMatchObject({ id: 'grief', x: 4 })
  })

  it('only reads: no other request leaves, and the browser remembers nothing', async () => {
    const w = await opened()
    const fetched = vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response('{}'))
    await press(w)
    await press(w)
    expect(fetched).not.toHaveBeenCalled()
    expect(localStorage.length).toBe(0)
  })
})

describe('exchange of the two weapons: what it covers', () => {
  it('leaves the other tabs with the real values, and is still on when the Character tab comes back', async () => {
    const w = await opened('Overview')
    const summary = () => text(w.getComponent({ name: 'OverviewSummary' }).text())
    const real = summary()
    await openTab(w, 'Mercenary')
    const mercenary = text(tabPanel(w).text())
    await openTab(w, 'Character')
    await press(w)
    await openTab(w, 'Overview')
    expect(summary()).toBe(real)
    expect(hands(w)).toEqual(REAL.hands)
    expect(w.find('.tile.exchanged').exists()).toBe(false)
    await openTab(w, 'Mercenary')
    expect(text(tabPanel(w).text())).toBe(mercenary)
    await openTab(w, 'Character')
    expect(shown(w)).toEqual(SIMULATED)
  })

  it('simulates each weapon set apart, and stops one without a new reading', async () => {
    const w = await opened()
    await press(w)
    await chooseWeaponSet(w, 'II')
    expect(shown(w)).toEqual(REAL_II)
    await press(w)
    expect(shown(w)).toEqual(SIMULATED_II)
    expect(asked().at(-1)).toEqual([true, true])
    const readings = asked().length
    await press(w)
    expect(shown(w)).toEqual(REAL_II)
    await chooseWeaponSet(w, 'I')
    expect(shown(w)).toEqual(SIMULATED)
    expect(asked()).toHaveLength(readings)
  })

  it('asks for the exchange of the weapon set II alone, the set I staying real', async () => {
    const w = await opened()
    await chooseWeaponSet(w, 'II')
    await press(w)
    expect(asked().at(-1)).toEqual([undefined, true])
    expect(shown(w)).toEqual(SIMULATED_II)
    await chooseWeaponSet(w, 'I')
    expect(shown(w)).toEqual(REAL)
  })

  it('asks for no simulated value once every simulation is stopped', async () => {
    const w = await opened()
    await press(w)
    await press(w)
    const readings = asked().length
    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()
    expect(asked().slice(readings)).toEqual([[undefined, undefined]])
    expect(shown(w)).toEqual(REAL)
  })

  it('counts the skills chosen in both answers, the real one and the simulated one', async () => {
    const w = await opened()
    await press(w)
    const readings = asked().length
    await w.get('.timed-skill-choice input').setValue(true)
    await flushPromises()
    const choices = vi.mocked(api.character).mock.calls.slice(readings).map((call) => call[2])
    expect(choices).toMatchObject([{ timedSkills: '138' }, { timedSkills: '138', exchangedHands1: true }])
    expect(choices[0]!.exchangedHands1).toBeUndefined()
    expect(shown(w)).toEqual(SIMULATED)
  })

  it('starts real for another character', async () => {
    const w = await opened()
    await press(w)
    await w.setProps({ character: { ...CHARACTER, id: '/Bob', name: 'Bob' } })
    await flushPromises()
    await openTab(w, 'Character')
    expect(shown(w)).toEqual(REAL)
    expect(asked().at(-1)).toEqual([undefined, undefined])
  })

  it('starts real when the sheet is opened again', async () => {
    const w = await opened()
    await press(w)
    w.unmount()
    expect(shown(await opened())).toEqual(REAL)
  })

  it('stops after a scan that leaves the set without two usable weapons, the other set staying simulated', async () => {
    const w = await opened()
    await press(w)
    await chooseWeaponSet(w, 'II')
    await press(w)
    vi.mocked(api.character).mockImplementation(async (_folder, _name, choice) => {
      const sheet = answerOf(choice)
      return { ...sheet, stats: { ...sheet.stats, twoWeapons: [sheet.stats.twoWeapons![0]!, null] } }
    })
    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()
    expect(asked().at(-1)).toEqual([true, undefined])
    expect(button(w).exists()).toBe(false)
    expect(notice(w).exists()).toBe(false)
    expect(hands(w)).toEqual(['axe', 'mace'])
    // the weapons are back: the simulation of this set does not start again by itself
    vi.mocked(api.character).mockImplementation(async (_folder, _name, choice) => answerOf(choice))
    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()
    expect(shown(w)).toEqual(REAL_II)
    await chooseWeaponSet(w, 'I')
    expect(shown(w)).toEqual(SIMULATED)
  })
})

describe('exchange of the two weapons: late and failed answers', () => {
  it('moves the tiles only with their values', async () => {
    const w = await opened()
    const waiting = pending()
    await press(w)
    expect(shown(w)).toEqual(REAL)
    await waiting[0]!.answer()
    expect(shown(w)).toEqual(REAL)
    expect(waiting[1]!.choice).toMatchObject({ exchangedHands1: true })
    await waiting[1]!.answer()
    expect(shown(w)).toEqual(SIMULATED)
  })

  it.each([
    ['the real answer', 0],
    ['the simulated answer', 1],
  ])('stays real when a second click comes before %s', async (_, before) => {
    const w = await opened()
    const waiting = pending()
    await press(w)
    if (before) await waiting[0]!.answer()
    await press(w)
    await waiting[before]!.answer()
    expect(shown(w)).toEqual(REAL)
    expect(waiting).toHaveLength(before + 1)
  })

  it.each([
    ['the real reading', 0],
    ['the simulated reading', 1],
  ])('stays real and says why when %s fails; another click tries again', async (_, failing) => {
    const w = await opened()
    const waiting = pending()
    await press(w)
    if (failing) await waiting[0]!.answer()
    await waiting[failing]!.fail()
    expect(shown(w)).toEqual(REAL)
    expect(store.toasts).toHaveLength(1)
    vi.mocked(api.character).mockImplementation(async (_folder, _name, choice) => answerOf(choice))
    await press(w)
    expect(shown(w)).toEqual(SIMULATED)
  })

  it('goes back to the real values when the simulation cannot follow a new reading', async () => {
    const w = await opened()
    await press(w)
    const waiting = pending()
    await w.setProps({ character: { ...CHARACTER } })
    await waiting[0]!.answer(answerOf({}, { equipped: [statValues({ strength: 50 }), statValues()] }))
    // until the second answer, the former values stay with the former tiles
    expect(shown(w)).toEqual(SIMULATED)
    await waiting[1]!.fail()
    expect(shown(w)).toEqual({ ...REAL, strength: '50' })
    expect(store.toasts).toHaveLength(1)
  })

  it('ignores the answer and the failure of a request older than the last one', async () => {
    const w = await opened()
    const waiting = pending()
    await press(w)
    await waiting[0]!.answer()
    await w.setProps({ character: { ...CHARACTER } })
    await waiting[2]!.answer()
    await waiting[3]!.answer()
    expect(shown(w)).toEqual(SIMULATED)
    await waiting[1]!.answer(answerOf({}, { advanced: [[advancedLine({ text: 'old' })], []] }))
    expect(shown(w)).toEqual(SIMULATED)
    await w.setProps({ character: { ...CHARACTER } })
    await waiting[4]!.answer()
    await w.setProps({ character: { ...CHARACTER } })
    // the simulated answer of the former reading, then a real one, both too late
    await waiting[5]!.fail()
    await w.setProps({ character: { ...CHARACTER } })
    await waiting[6]!.fail()
    expect(store.toasts).toEqual([])
    expect(shown(w)).toEqual(SIMULATED)
  })
})
