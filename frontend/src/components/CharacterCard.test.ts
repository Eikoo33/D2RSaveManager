import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { CharacterInfo, Status } from '../api'
import { store } from '../store'
import HardcoreBanner from './HardcoreBanner.vue'
import CharacterCard from './CharacterCard.vue'

function character(over: Partial<CharacterInfo> = {}): CharacterInfo {
  return {
    id: '/Azula',
    name: 'Azula',
    folder: '',
    archived: false,
    classId: 0,
    className: 'Amazon',
    level: 90,
    hardcore: false,
    dead: false,
    ladder: false,
    gameVersion: 2,
    gameVersionLabel: 'LoD',
    gameKind: 'expansion',
    saveVersion: 99,
    lastModified: 0,
    gold: 0,
    stashGold: 0,
    itemCount: 3,
    files: [],
    error: null,
    hasMercenary: false,
    hasCube: false,
    homonymFolders: [],
    ...over,
  }
}

const text = (s: string) => s.replace(/\s+/g, ' ').trim()

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '^Mule' } as Status
})

describe('carte de personnage', () => {
  it.each([
    ['en', 1, '1 item'],
    ['fr', 1, '1 objet'],
    ['fr', 0, '0 objet'],
    ['fr', 2, '2 objets'],
  ] as const)('accorde le nombre d’objets en %s pour %i', (language, n, said) => {
    store.status = { ...store.status!, language }
    const w = mount(CharacterCard, { props: { character: character({ itemCount: n }) } })
    expect(w.findAll('.tags .badge').map((b) => text(b.text())).at(-1)).toBe(said)
  })

  it('affiche le portrait, le nom teinté par la classe, la classe, le niveau, les badges et la date', () => {
    const w = mount(CharacterCard, {
      props: {
        character: character({ hardcore: true, dead: true, ladder: true, gameVersion: 3, lastModified: 1 }),
      },
    })
    const img = w.get('img.avatar')
    expect(img.attributes('alt')).toBe('Amazon')
    expect(img.attributes('title')).toBe('Amazon')
    expect(img.attributes('src')).toContain('amazon')
    expect(img.attributes('style')).toContain('border-color: #d9b04e')
    expect(w.get('.name').text()).toBe('Azula')
    expect(w.get('.name').attributes('style')).toContain('color: #d9b04e')
    expect(text(w.get('.muted').text())).toBe('Amazon · lvl 90')
    // hardcore : le bandeau rouge du coin haut droit remplace la pastille ; la mort reste signalée
    expect(w.findAll('.tags .badge').map((b) => text(b.text()))).toEqual(['Dead', 'Ladder', 'RotW', '3 items'])
    expect(w.get('article.card').classes()).toContain('hardcore')
    expect(w.findComponent(HardcoreBanner).exists()).toBe(true)
    expect(w.get('.badge[title="Reign of the Warlock"]').text()).toBe('RotW')
    expect(w.get('.date').text()).not.toBe('')
    expect(w.find('.homonym').exists()).toBe(false)
  })

  it("sans bandeau hardcore pour un personnage softcore", () => {
    const w = mount(CharacterCard, { props: { character: character({ dead: true }) } })
    expect(w.findComponent(HardcoreBanner).exists()).toBe(false)
    expect(w.get('article.card').classes()).not.toContain('hardcore')
    expect(w.find('.badge.dead').exists()).toBe(false)
  })

  it('signale un personnage présent dans d’autres dossiers, entre le badge partiel et le nombre d’objets', () => {
    const w = mount(CharacterCard, {
      props: { character: character({ error: 'boom', homonymFolders: ['', 'Mules'] }) },
    })
    expect(w.findAll('.tags .badge').map((b) => text(b.text()))).toEqual(['⚠ partial read', '⧉ 3 copies', '3 items'])
    expect(w.get('.homonym').attributes('title')).toBe('Also in: Active characters, Mules')
  })

  it('sans image de classe, les deux premières lettres du nom de la classe envoyé par le backend', () => {
    // classe ajoutée au jeu, que le front ne connaît pas encore
    const w = mount(CharacterCard, { props: { character: character({ classId: 8, className: 'Bard' }) } })
    expect(w.find('img').exists()).toBe(false)
    expect(w.get('div.avatar').text()).toBe('Ba')
  })

  it('« ? » pour une classe inconnue (nommée « ? » par le backend) ; lecture partielle signalée', () => {
    const w = mount(CharacterCard, {
      props: { character: character({ classId: 9, className: '?', error: 'fin de fichier' }) },
    })
    expect(w.find('img').exists()).toBe(false)
    expect(w.get('div.avatar').text()).toBe('?')
    expect(w.get('.badge.warn').attributes('title')).toBe('fin de fichier')
    expect(w.get('.date').text()).toBe('')
  })

  it('une mule porte son badge, suivi du contenu de la fente (place libre)', () => {
    const w = mount(CharacterCard, {
      props: { character: character({ name: 'MuleA' }) },
      slots: { default: '<span class="badge space">2 free spots</span>' },
    })
    expect(w.findAll('.tags .badge').map((b) => text(b.text()))).toEqual(['Mule', '2 free spots', '3 items'])
  })

  it('reflète la sélection et la fiche ouverte', () => {
    const w = mount(CharacterCard, { props: { character: character(), selectable: true, selected: true, open: true } })
    expect(w.classes()).toEqual(expect.arrayContaining(['card', 'selected', 'open']))
    expect((w.get('input[type="checkbox"]').element as HTMLInputElement).checked).toBe(true)
  })

  it('sélectionnable et déplaçable : case à cocher au survol, clic, coche et glisser émis au parent', async () => {
    const w = mount(CharacterCard, { props: { character: character(), selectable: true, draggable: true } })
    expect(w.classes()).toContain('hover-check-host')
    expect(w.classes()).not.toContain('selected')
    expect(w.classes()).not.toContain('open')
    expect(w.attributes('draggable')).toBe('true')
    expect(w.get('label.check').classes()).toContain('hover-check')
    expect((w.get('input[type="checkbox"]').element as HTMLInputElement).checked).toBe(false)

    await w.get('input[type="checkbox"]').trigger('click', { shiftKey: true })
    expect(w.emitted('toggle')).toHaveLength(1)
    expect((w.emitted('toggle')![0][0] as MouseEvent).shiftKey).toBe(true)
    // la case ne compte pas comme un clic sur la carte
    expect(w.emitted('click')).toBeUndefined()

    await w.trigger('click', { ctrlKey: true })
    expect((w.emitted('click')![0][0] as MouseEvent).ctrlKey).toBe(true)

    await w.trigger('dragstart')
    expect(w.emitted('dragstart')![0][0]).toBeInstanceOf(Event)
  })

  it('en lecture seule (sauvegarde) : ni case à cocher ni glisser, le clic reste émis', async () => {
    const w = mount(CharacterCard, { props: { character: character() } })
    expect(w.find('input[type="checkbox"]').exists()).toBe(false)
    expect(w.classes()).not.toContain('hover-check-host')
    expect(w.attributes('draggable')).toBe('false')
    await w.trigger('click')
    expect(w.emitted('click')).toHaveLength(1)
  })
})
