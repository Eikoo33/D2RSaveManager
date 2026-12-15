import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { QuestAct, QuestStatus, Status } from '../api'
import { store } from '../store'
import toolsOfTheTrade from '../assets/quests/a1q3.png'
import QuestDetails from './QuestDetails.vue'

const DONE: QuestStatus = { state: 'done', reward: null }
const STARTED: QuestStatus = { state: 'started', reward: null }
const NOT_STARTED: QuestStatus = { state: 'notStarted', reward: null }

/** deux actes : récompenses à prendre en Normal et en Cauchemar, quêtes commencées, Enfer jamais commencé */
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

/** toutes les quêtes terminées, sans récompense à prendre */
const FINISHED: QuestAct[] = [
  { act: 1, quests: [{ id: 'a1q1', name: 'Den of Evil', difficulties: [DONE, DONE, DONE] }], waypoints: [] },
]

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '' } as Status
})

const details = (quests: QuestAct[] = ACTS, selectedId: string | null = null) =>
  mount(QuestDetails, { props: { quests, selectedId } })
type W = ReturnType<typeof details>
/** texte affiché, espaces regroupés */
const text = (s: string) => s.replace(/\s+/g, ' ').trim()
/** blocs d'une partie du résumé : titre de la difficulté puis chacune de ses lignes */
const blocks = (w: W, part: string) =>
  w
    .findAll(`.${part} .difficulty`)
    .map((d) => [text(d.get('h5').text()), ...d.findAll('li').map((li) => text(li.text()))])

describe('résumé des quêtes', () => {
  it('les récompenses à prendre, par difficulté, avec l’étoile, le nom de la quête et la récompense', () => {
    const w = details()
    expect(text(w.get('.rewards h4').text())).toBe('Rewards to collect')
    expect(blocks(w, 'rewards')).toEqual([
      ['Normal', '★ Tools of the Trade Charsi’s imbue available', '★ Prison of Ice Anya’s scroll to read'],
      ['Nightmare', '★ Tools of the Trade Reward to collect'],
    ])
  })

  it('puis les quêtes non terminées, par difficulté, avec la marque de leur état', () => {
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

  it('une difficulté sans quête terminée mais avec une quête commencée reste listée en entier', () => {
    const w = details([{ act: 1, quests: [ACTS[0].quests[0], ACTS[1].quests[0]], waypoints: [] }])
    expect(blocks(w, 'unfinished')).toEqual([
      ['Nightmare', '◐ Den of Evil', '○ Prison of Ice'],
      ['Hell', '2 quests not started'],
    ])
  })

  it('une ligne discrète quand il n’y a plus rien à prendre ni à terminer', () => {
    const w = details(FINISHED)
    expect(w.findAll('.difficulty')).toHaveLength(0)
    expect(w.findAll('.all-done').map((p) => [p.text(), p.classes('muted')])).toEqual([
      ['All rewards have been collected', true],
      ['All quests are completed', true],
    ])
  })

  it('sans quêtes lues, le même message que le panneau', () => {
    const w = details([])
    expect(w.get('.none').text()).toBe('Quests unreadable for this character')
    expect(w.find('.rewards').exists()).toBe(false)
  })

  it('en français', () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = details()
    expect(text(w.get('.rewards h4').text())).toBe('Récompenses à prendre')
    expect(text(w.get('.unfinished h4').text())).toBe('Quêtes non terminées')
    expect(blocks(w, 'unfinished')[1]).toEqual(['Enfer', '3 quêtes non commencées'])
    expect(text(details(FINISHED).get('.rewards .all-done').text())).toBe('Toutes les récompenses ont été prises')
    expect(text(details(FINISHED).get('.unfinished .all-done').text())).toBe('Toutes les quêtes sont terminées')
  })
})

describe('détail d’une quête', () => {
  it('icône, nom, acte, ce que donne la quête, puis son état et sa récompense dans chaque difficulté', () => {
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

  it('le bouton « ← Résumé » demande le retour au résumé', async () => {
    const w = details(ACTS, 'a5q3')
    const back = w.get('.quest-detail button')
    expect(back.text()).toBe('← Summary')
    expect(back.classes()).toContain('small')
    await back.trigger('click')
    expect(w.emitted('back')).toEqual([[]])
  })

  it('une quête choisie absente des quêtes lues : le résumé', () => {
    const w = details(ACTS, 'a2q1')
    expect(w.find('.quest-detail').exists()).toBe(false)
    expect(w.find('.rewards').exists()).toBe(true)
  })

  it('en français', () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const d = details(ACTS, 'a5q3').get('.quest-detail')
    expect(d.get('button').text()).toBe('← Résumé')
    expect(d.get('.act').text()).toBe('Acte V')
    expect(d.get('.reward-of').text()).toBe('Le parchemin de résistance d’Anya : +10 à toutes les résistances')
    const normal = d.get('tr').findAll('th, td')
    expect(normal.map((c) => c.text())).toEqual(['Normal', 'Terminée · Parchemin d’Anya à lire'])
  })
})

describe('légende des marques', () => {
  /** entrées de la légende : classes et texte de la marque (décorative), puis son libellé */
  const entries = (w: W) =>
    w.findAll('.legend li').map((li) => {
      const mark = li.get('[aria-hidden="true"]')
      return [mark.classes(), mark.text(), text(li.text().replace(mark.text(), ''))]
    })
  /** panneaux encadrés de la colonne, dans l'ordre : leur classe propre */
  const panels = (w: W) => w.findAll('.panel').map((p) => p.classes().find((c) => c !== 'panel'))

  it('sous le résumé, dans son propre cadre titré, chaque marque dans la couleur des grilles', () => {
    const w = details()
    expect(panels(w)).toEqual(['rewards', 'unfinished', 'legend'])
    expect(text(w.get('.legend h4.panel-title').text())).toBe('Legend')
    expect(entries(w)).toEqual([
      [['state', 'done'], '✔', 'Completed (waypoint: activated)'],
      [['state', 'started'], '◐', 'Started'],
      [['state', 'notStarted'], '○', 'Not started'],
      [['reward'], '★', 'Reward to collect'],
    ])
    expect(w.findAll('.legend [role="img"]')).toHaveLength(0)
  })

  it('sous le détail d’une quête choisie aussi', () => {
    expect(panels(details(ACTS, 'a1q3'))).toEqual(['quest-detail', 'legend'])
  })

  it('en français', () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = details()
    expect(text(w.get('.legend h4').text())).toBe('Légende')
    expect(entries(w).map((e) => e[2])).toEqual([
      'Terminée (point de passage : activé)',
      'Commencée',
      'Non commencée',
      'Récompense à prendre',
    ])
  })

  it('aucune légende sans quêtes lues', () => {
    expect(details([]).find('.legend').exists()).toBe(false)
  })
})
