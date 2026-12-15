import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { QuestAct, QuestStatus, Status } from '../api'
import { store } from '../store'
import denOfEvil from '../assets/quests/a1q1.png'
import QuestsPanel from './QuestsPanel.vue'

const DONE: QuestStatus = { state: 'done', reward: null }
const STARTED: QuestStatus = { state: 'started', reward: null }
const NOT_STARTED: QuestStatus = { state: 'notStarted', reward: null }

/** deux actes : quêtes dans les trois états, chaque récompense, une quête d'identifiant inconnu (sans image) */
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
    waypoints: [
      { name: 'Rogue Encampment', active: [true, true, false] },
      { name: 'Cold Plains', active: [true, false, false] },
    ],
  },
  {
    act: 5,
    quests: [
      {
        id: 'a5q2',
        name: 'Rescue on Mount Arreat',
        difficulties: [{ state: 'done', reward: 'socket' }, DONE, DONE],
      },
      { id: 'a5q3', name: 'Prison of Ice', difficulties: [{ state: 'done', reward: 'scroll' }, DONE, DONE] },
      {
        id: 'a5q4',
        name: 'Betrayal of Harrogath',
        difficulties: [{ state: 'done', reward: 'personalize' }, DONE, NOT_STARTED],
      },
      { id: 'zzz', name: 'Unknown quest', difficulties: [NOT_STARTED, NOT_STARTED, NOT_STARTED] },
    ],
    waypoints: [{ name: 'Harrogath', active: [true, true, true] }],
  },
]

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '' } as Status
})

const panel = (quests: QuestAct[] = ACTS, selectedId: string | null = null) =>
  mount(QuestsPanel, { props: { quests, selectedId } })
type W = ReturnType<typeof panel>
/** texte d'une cellule, espaces regroupés */
const text = (s: string) => s.replace(/\s+/g, ' ').trim()
/** lignes d'un tableau : texte de chaque cellule */
const rows = (w: W, table: string) =>
  w.findAll(`table.${table} tr`).map((tr) => tr.findAll('th, td').map((c) => text(c.text())))
/** marques (état, récompense) d'une ligne de quête : leur libellé accessible, cellule par cellule */
const marks = (w: W, name: string) =>
  w
    .findAll('table.quests tbody tr')
    .find((tr) => tr.find('th').text().includes(name))!
    .findAll('td')
    .map((td) =>
      td.findAll('[role="img"]').map((m) => [m.classes()[0], m.attributes('aria-label'), m.attributes('title')]),
    )

describe('panneau des quêtes', () => {
  it('sans quêtes lues, un court message discret', () => {
    const w = panel([])
    expect(w.get('.none').text()).toBe('Quests unreadable for this character')
    expect(w.get('.none').classes()).toContain('muted')
    expect(w.find('table').exists()).toBe(false)
  })

  it('une grille des quêtes : en-tête des trois difficultés, chaque acte en titre puis ses quêtes', () => {
    const w = panel()
    expect(rows(w, 'quests')).toEqual([
      ['Quest', 'Normal', 'Nightmare', 'Hell'],
      ['Act I'],
      ['Den of Evil', '✔', '◐', ''],
      ['Tools of the Trade', '✔★', '✔★', ''],
      ['Act V'],
      ['Rescue on Mount Arreat', '✔★', '✔', '✔'],
      ['Prison of Ice', '✔★', '✔', '✔'],
      ['Betrayal of Harrogath', '✔★', '✔', ''],
      ['Unknown quest', '', '', ''],
    ])
    expect(w.get('table.quests tbody tr.act th').attributes('colspan')).toBe('4')
  })

  it('l’icône de chaque quête devant son nom, rien pour une quête inconnue', () => {
    const w = panel()
    const icons = w.findAll('table.quests img.quest-icon')
    expect(icons.map((i) => [i.attributes('src'), i.attributes('alt')])).toEqual([
      [denOfEvil, 'Den of Evil'],
      [expect.any(String), 'Tools of the Trade'],
      [expect.any(String), 'Rescue on Mount Arreat'],
      [expect.any(String), 'Prison of Ice'],
      [expect.any(String), 'Betrayal of Harrogath'],
    ])
  })

  it('l’état de chaque difficulté et la récompense à prendre, en mots au survol et pour les lecteurs d’écran', () => {
    const w = panel()
    expect(marks(w, 'Den of Evil')).toEqual([
      [['state', 'Completed', 'Completed']],
      [['state', 'Started', 'Started']],
      [['state', 'Not started', 'Not started']],
    ])
    expect(marks(w, 'Tools of the Trade')).toEqual([
      [
        ['state', 'Completed', 'Completed'],
        ['reward', 'Charsi’s imbue available', 'Charsi’s imbue available'],
      ],
      [
        ['state', 'Completed', 'Completed'],
        ['reward', 'Reward to collect', 'Reward to collect'],
      ],
      [['state', 'Not started', 'Not started']],
    ])
    expect(marks(w, 'Rescue on Mount Arreat')[0][1][1]).toBe('Larzuk’s socket available')
    expect(marks(w, 'Prison of Ice')[0][1][1]).toBe('Anya’s scroll to read')
    expect(marks(w, 'Betrayal of Harrogath')[0][1].slice(1)).toEqual([
      'Anya’s personalization available',
      'Anya’s personalization available',
    ])
    expect(w.findAll('table.quests tbody tr')[1].findAll('.state').map((s) => s.classes())).toEqual([
      ['state', 'done'],
      ['state', 'started'],
      ['state', 'notStarted'],
    ])
  })

  it('après les quêtes (à côté ou dessous), la grille des points de passage par acte, ✔ quand il est activé', () => {
    const w = panel()
    expect(w.get('table.quests').element.nextElementSibling).toBe(w.get('table.waypoints').element)
    expect(rows(w, 'waypoints')).toEqual([
      ['Waypoints', 'Normal', 'Nightmare', 'Hell'],
      ['Act I'],
      ['Rogue Encampment', '✔', '✔', ''],
      ['Cold Plains', '✔', '', ''],
      ['Act V'],
      ['Harrogath', '✔', '✔', '✔'],
    ])
    const cells = w.findAll('table.waypoints tbody tr')[2].findAll('td [role="img"]')
    expect(cells.map((c) => [c.attributes('aria-label'), c.attributes('title')])).toEqual([
      ['Activated', 'Activated'],
      ['Not activated', 'Not activated'],
      ['Not activated', 'Not activated'],
    ])
  })

  it('en français', () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = panel()
    expect(rows(w, 'quests')[0]).toEqual(['Quête', 'Normal', 'Cauchemar', 'Enfer'])
    expect(rows(w, 'quests')[1]).toEqual(['Acte I'])
    expect(rows(w, 'waypoints')[0]).toEqual(['Points de passage', 'Normal', 'Cauchemar', 'Enfer'])
    expect(marks(w, 'Tools of the Trade')[0].map((m) => m[1])).toEqual([
      'Terminée',
      'Imprégnation de Charsi disponible',
    ])
    expect(marks(w, 'Tools of the Trade')[1][1][1]).toBe('Récompense à prendre')
    expect(marks(w, 'Den of Evil').map((c) => c[0][1])).toEqual(['Terminée', 'Commencée', 'Non commencée'])
    expect(marks(w, 'Rescue on Mount Arreat')[0][1][1]).toBe('Trou de Larzuk disponible')
    expect(marks(w, 'Prison of Ice')[0][1][1]).toBe('Parchemin d’Anya à lire')
    expect(marks(w, 'Betrayal of Harrogath')[0][1][1]).toBe('Personnalisation d’Anya disponible')
    expect(w.findAll('table.waypoints tbody tr')[2].findAll('td [role="img"]').map((c) => c.attributes('title')))
      .toEqual(['Activé', 'Non activé', 'Non activé'])
    expect(panel([]).get('.none').text()).toBe('Quêtes illisibles pour ce personnage')
  })
})

describe('choix d’une quête', () => {
  /** lignes de quêtes (sans les titres d'acte) */
  const questRows = (w: W) => w.findAll('table.quests tbody tr:not(.act)')

  it('chaque ligne de quête se choisit au clavier ; la quête choisie est marquée', () => {
    const w = panel(ACTS, 'a1q3')
    expect(questRows(w).map((tr) => [tr.attributes('tabindex'), tr.attributes('aria-selected')])).toEqual([
      ['0', 'false'],
      ['0', 'true'],
      ['0', 'false'],
      ['0', 'false'],
      ['0', 'false'],
      ['0', 'false'],
    ])
    expect(questRows(w)[1].classes()).toContain('selected')
    expect(questRows(w)[0].classes()).not.toContain('selected')
    expect(w.findAll('table.waypoints tr[tabindex]')).toHaveLength(0)
  })

  it('un clic, Entrée ou Espace sur une ligne la choisit', async () => {
    const w = panel()
    await questRows(w)[0].trigger('click')
    await questRows(w)[2].trigger('keydown', { key: 'Enter' })
    await questRows(w)[3].trigger('keydown', { key: ' ' })
    expect(w.emitted('select')).toEqual([['a1q1'], ['a5q2'], ['a5q3']])
  })

  it('choisir de nouveau la quête choisie revient au résumé', async () => {
    const w = panel(ACTS, 'a1q1')
    await questRows(w)[0].trigger('click')
    await questRows(w)[0].trigger('keydown', { key: 'Enter' })
    expect(w.emitted('select')).toEqual([[null], [null]])
  })

  it('Espace ne fait pas défiler la page', () => {
    const w = panel()
    const e = new KeyboardEvent('keydown', { key: ' ', cancelable: true })
    questRows(w)[0].element.dispatchEvent(e)
    expect(e.defaultPrevented).toBe(true)
  })
})
