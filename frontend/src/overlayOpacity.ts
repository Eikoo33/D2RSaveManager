/** opacity of the overlay in percent, as long as the settings are not read */
const DEFAULT_OPACITY = 50

/**
 * Writes the opacity of the surfaces of the overlay on the root of the page: `percent` goes from 10 to 100, like the
 * setting `overlayOpacity`. Every surface reads it in `--overlay-opacity`, on the layer of its texture (OverlayTexture).
 * The texts, the images and the outlines stay opaque.
 */
export function applyOverlayOpacity(percent = DEFAULT_OPACITY) {
  const value = Math.min(100, Math.max(10, percent)) / 100
  document.documentElement.style.setProperty('--overlay-opacity', String(value))
}
