import { describe, expect, it } from 'vitest'
import html from '../index.html?raw'

// fichiers de public/, servis à la racine du site : seules les clés comptent, aucun n'est chargé
const publicFiles = Object.keys(import.meta.glob('../public/*')).map((path) => path.replace('../public', ''))

const tabIcons = () =>
  [...new DOMParser().parseFromString(html, 'text/html').querySelectorAll('link[rel="icon"]')].map((link) => ({
    type: link.getAttribute('type'),
    sizes: link.getAttribute('sizes'),
    href: link.getAttribute('href')!,
  }))

describe("icône de l'onglet du navigateur", () => {
  it('déclare le dessin simplifié en PNG à 16 et 32 px, sans le dessin détaillé', () => {
    // un navigateur préfère une icône SVG aux PNG : la déclarer annulerait le dessin simplifié
    expect(tabIcons()).toEqual([
      { type: 'image/png', sizes: '16x16', href: '/favicon-16.png' },
      { type: 'image/png', sizes: '32x32', href: '/favicon-32.png' },
    ])
  })

  it('nomme des fichiers présents dans public/', () => {
    for (const { href } of tabIcons()) expect(publicFiles).toContain(href)
  })
})
