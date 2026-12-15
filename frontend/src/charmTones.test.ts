import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import type { ItemRecord } from './api'
import { charmTone, provideSourceTones, useSourceTone } from './charmTones'

/** objet décrit réduit à ce que lit le ton : sa catégorie et son unique */
const item = (category: string, uniqueId: number | null = null) => ({
  category,
  uniqueId,
})
/** fiche d'objet réduite à son identifiant et à sa description */
const record = (id: string, category: string, uniqueId: number | null = null) =>
  ({ id, item: item(category, uniqueId) }) as unknown as ItemRecord

describe('charmTone', () => {
  it('un charme, de toute qualité, a le ton des charmes', () => {
    expect(charmTone(item('char'))).toBe('charm')
    // unique quelconque (Gheed's Fortune)
    expect(charmTone(item('char', 401))).toBe('charm')
  })

  it("la Torche de l'Enfer et Annihilus ont leur ton propre", () => {
    expect(charmTone(item('char', 400))).toBe('torch')
    expect(charmTone(item('char', 381))).toBe('annihilus')
  })

  it("un objet qui n'est pas un charme n'a pas de ton", () => {
    expect(charmTone(item('ring', 381))).toBeNull()
  })
})

describe('provideSourceTones / useSourceTone', () => {
  /** classe de chaque identifiant, lue par un composant enfant du fournisseur */
  const classes = (provided: boolean, ids: (string | null | undefined)[]) => {
    const Child = defineComponent(() => {
      const tone = useSourceTone()
      return () => h('p', ids.map((id) => String(tone(id))).join(' '))
    })
    const Parent = defineComponent(() => {
      if (provided) provideSourceTones(ref([record('c', 'char'), record('t', 'char', 400), record('r', 'ring')]))
      return () => h(Child)
    })
    return mount(Parent).text()
  }

  it("la classe d'une source suit le ton de son objet parmi ceux de la fiche", () => {
    expect(classes(true, ['c', 't', 'r', 'absent', null, undefined])).toBe('tone-charm tone-torch null null null null')
  })

  it('sans fournisseur, aucune source n’a de ton', () => {
    expect(classes(false, ['c'])).toBe('null')
  })
})
