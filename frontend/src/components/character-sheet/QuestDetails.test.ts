/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { QuestAct, QuestStatus, Status } from '../../api'
import { store } from '../../store'
import toolsOfTheTrade from '../../assets/quests/a1q3.png'
import BackButton from '../common/BackButton.vue'
import QuestDetails from './QuestDetails.vue'

const DONE: QuestStatus = { state: 'done', reward: null }
const STARTED: QuestStatus = { state: 'started', reward: null }
const NOT_STARTED: QuestStatus = { state: 'notStarted', reward: null }

/** two acts: rewards to collect in Normal and in Nightmare, quests started, Hell never started */
const ACTS: QuestAct[] = [
  {
    act: 1,
    quests: [
      { id: 'a1q1', name: 'Den of Evil', difficulties: [DONE, STARTED, NOT_STARTED] },
      {
        id: 'a1q3',
        name: 'Tools of the Trade',
        difficulties: [{ state: 'done', reward: 'imbue' }, { state: 'done', reward: 'pending' }, NOT_STARTED],
      },
    ],
    waypoints: [],
  },
  {
    act: 5,
    quests: [
      {
        id: 'a5q3',
        name: 'Prison of Ice',
        difficulties: [{ state: 'done', reward: 'scroll' }, NOT_STARTED, NOT_STARTED],
      },
    ],
    waypoints: [],
  },
]

/** every quest completed, without a reward to collect */
const FINISHED: QuestAct[] = [
  { act: 1, quests: [{ id: 'a1q1', name: 'Den of Evil', difficulties: [DONE, DONE, DONE] }], waypoints: [] },
]

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '' } as Status
})

type View = 'quests' | 'waypoints'
const details = (quests: QuestAct[] = ACTS, selectedId: string | null = null, view: View = 'quests') =>
  mount(QuestDetails, { props: { quests, selectedId, view } })
type W = ReturnType<typeof details>
/** text shown, its spaces grouped */
const text = (s: string) => s.replace(/\s+/g, ' ').trim()
/** blocks of a part of the summary: title of the difficulty then each of its lines */
const blocks = (w: W, part: string) =>
  w
    .findAll(`.${part} .difficulty`)
    .map((d) => [text(d.get('h5').text()), ...d.findAll('li').map((li) => text(li.text()))])

describe('summary of the quests', () => {
  it('lists the rewards to collect by difficulty, with the star, the name of the quest and the reward', () => {
    const w = details()
    expect(text(w.get('.rewards h4').text())).toBe('Rewards to collect')
    expect(blocks(w, 'rewards')).toEqual([
      ['Normal', '★ Tools of the Trade Charsi’s imbue available', '★ Prison of Ice Anya’s scroll to read'],
      ['Nightmare', '★ Tools of the Trade Reward to collect'],
    ])
  })

  it('then lists the unfinished quests by difficulty, with the mark of their state', () => {
    const w = details()
    expect(text(w.get('.unfinished h4').text())).toBe('Unfinished quests')
    expect(blocks(w, 'unfinished')).toEqual([
      ['Nightmare', '◐ Den of Evil', '○ Prison of Ice'],
      ['Hell', '3 quests not started'],
    ])
    expect(w.findAll('.unfinished li .state').map((m) => [m.attributes('title'), m.attributes('aria-label')])).toEqual([
      ['Started', 'Started'],
      ['Not started', 'Not started'],
    ])
  })

  it('keeps the whole list of a difficulty without a completed quest but with a started one', () => {
    const w = details([{ act: 1, quests: [ACTS[0].quests[0], ACTS[1].quests[0]], waypoints: [] }])
    expect(blocks(w, 'unfinished')).toEqual([
      ['Nightmare', '◐ Den of Evil', '○ Prison of Ice'],
      ['Hell', '2 quests not started'],
    ])
  })

  it('shows a discreet line when nothing is left to collect nor to finish', () => {
    const w = details(FINISHED)
    expect(w.findAll('.difficulty')).toHaveLength(0)
    expect(w.findAll('.all-done').map((p) => [p.text(), p.classes('muted')])).toEqual([
      ['All rewards have been collected', true],
      ['All quests are completed', true],
    ])
  })

  it('shows the same message as the panel without a quest read', () => {
    const w = details([])
    expect(w.get('.none').text()).toBe('Quests unreadable for this character')
    expect(w.find('.rewards').exists()).toBe(false)
  })

  it('in French', () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = details()
    expect(text(w.get('.rewards h4').text())).toBe('Récompenses à prendre')
    expect(text(w.get('.unfinished h4').text())).toBe('Quêtes non terminées')
    expect(blocks(w, 'unfinished')[1]).toEqual(['Enfer', '3 quêtes non commencées'])
    expect(text(details(FINISHED).get('.rewards .all-done').text())).toBe('Toutes les récompenses ont été prises')
    expect(text(details(FINISHED).get('.unfinished .all-done').text())).toBe('Toutes les quêtes sont terminées')
  })
})

describe('detail of a quest', () => {
  it('shows its icon, name, act, what it gives, then its state and its reward in each difficulty', () => {
    const w = details(ACTS, 'a1q3')
    expect(w.find('.rewards').exists()).toBe(false)
    const d = w.get('.quest-detail')
    expect(d.get('img.quest-icon').attributes()).toMatchObject({ src: toolsOfTheTrade, alt: 'Tools of the Trade' })
    expect(d.get('h4').text()).toBe('Tools of the Trade')
    expect(d.get('.act').text()).toBe('Act I')
    expect(d.get('.reward-of').text()).toBe('Charsi imbues an item')
    expect(d.findAll('tr').map((tr) => tr.findAll('th, td').map((c) => text(c.text())))).toEqual([
      ['Normal', 'Completed · Charsi’s imbue available'],
      ['Nightmare', 'Completed · Reward to collect'],
      ['Hell', 'Not started'],
    ])
  })

  it('asks for the summary with the button "Summary"', async () => {
    const w = details(ACTS, 'a5q3')
    const back = w.get('.quest-detail').getComponent(BackButton)
    expect(back.text()).toBe('Summary')
    await back.trigger('click')
    expect(w.emitted('back')).toEqual([[]])
  })

  it('shows the summary when the chosen quest is not among the quests read', () => {
    const w = details(ACTS, 'a2q1')
    expect(w.find('.quest-detail').exists()).toBe(false)
    expect(w.find('.rewards').exists()).toBe(true)
  })

  it('in French', () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const d = details(ACTS, 'a5q3').get('.quest-detail')
    expect(d.get('button').text()).toBe('Résumé')
    expect(d.get('.act').text()).toBe('Acte V')
    expect(d.get('.reward-of').text()).toBe('Le parchemin de résistance d’Anya : +10 à toutes les résistances')
    const normal = d.get('tr').findAll('th, td')
    expect(normal.map((c) => c.text())).toEqual(['Normal', 'Terminée · Parchemin d’Anya à lire'])
  })
})

describe('legend of the marks', () => {
  /** entries of the legend: classes and text of the mark (decorative), then its label */
  const entries = (w: W) =>
    w.findAll('.legend li').map((li) => {
      const mark = li.get('[aria-hidden="true"]')
      return [mark.classes(), mark.text(), text(li.text().replace(mark.text(), ''))]
    })
  /** framed panels of the column, in order: their own class */
  const panels = (w: W) => w.findAll('.panel').map((p) => p.classes().find((c) => c !== 'panel'))

  it('shows under the summary, in its own titled frame, each mark in the colour of the grids', () => {
    const w = details()
    expect(panels(w)).toEqual(['rewards', 'unfinished', 'legend'])
    expect(text(w.get('.legend h4.panel-title').text())).toBe('Legend')
    expect(entries(w)).toEqual([
      [['state', 'done'], '✔', 'Completed'],
      [['state', 'started'], '◐', 'Started'],
      [['state', 'notStarted'], '○', 'Not started'],
      [['reward'], '★', 'Reward to collect'],
    ])
    expect(w.findAll('.legend [role="img"]')).toHaveLength(0)
  })

  it('explains the marks of the waypoints in their view, under the same summary', () => {
    const w = details(ACTS, null, 'waypoints')
    expect(panels(w)).toEqual(['rewards', 'unfinished', 'legend'])
    expect(entries(w)).toEqual([
      [['state', 'done'], '✔', 'Activated'],
      [['state', 'notStarted'], '○', 'Not activated'],
    ])
    store.status = { language: 'fr', muleRegex: '' } as Status
    expect(entries(details(ACTS, null, 'waypoints')).map((e) => e[2])).toEqual(['Activé', 'Non activé'])
  })

  it('stays under the detail of a chosen quest', () => {
    expect(panels(details(ACTS, 'a1q3'))).toEqual(['quest-detail', 'legend'])
  })

  it('in French', () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = details()
    expect(text(w.get('.legend h4').text())).toBe('Légende')
    expect(entries(w).map((e) => e[2])).toEqual([
      'Terminée',
      'Commencée',
      'Non commencée',
      'Récompense à prendre',
    ])
  })

  it('shows no legend without a quest read', () => {
    expect(details([]).find('.legend').exists()).toBe(false)
  })
})
