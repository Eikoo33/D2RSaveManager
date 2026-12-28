/** @module-tag integration */
import { describe, expect, it } from 'vitest'
import html from '../index.html?raw'

// files of public/, served at the root of the site: only the keys matter, none is loaded
const publicFiles = Object.keys(import.meta.glob('../public/*')).map((path) => path.replace('../public', ''))

const tabIcons = () =>
  [...new DOMParser().parseFromString(html, 'text/html').querySelectorAll('link[rel="icon"]')].map((link) => ({
    type: link.getAttribute('type'),
    sizes: link.getAttribute('sizes'),
    href: link.getAttribute('href')!,
  }))

describe('icon of the browser tab', () => {
  it('declares the simplified drawing in PNG at 16 and 32 px, without the detailed drawing', () => {
    // a browser prefers an SVG icon to the PNG ones: declaring it would cancel the simplified drawing
    expect(tabIcons()).toEqual([
      { type: 'image/png', sizes: '16x16', href: '/favicon-16.png' },
      { type: 'image/png', sizes: '32x32', href: '/favicon-32.png' },
    ])
  })

  it('names files that are in public/', () => {
    for (const { href } of tabIcons()) expect(publicFiles).toContain(href)
  })
})
