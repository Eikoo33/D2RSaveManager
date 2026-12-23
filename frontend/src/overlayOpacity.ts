/** opacity of the overlay as long as the user has not chosen another one */
const DEFAULT_OPACITY = 0.5

/**
 * Writes the opacity of the surfaces of the overlay, from 0.1 to 1, on the root of the page. Every surface reads it in
 * `--overlay-opacity`, on the layer of its texture (OverlayTexture). The texts, the images and the outlines stay
 * opaque.
 */
export function applyOverlayOpacity(opacity = DEFAULT_OPACITY) {
  const value = Math.min(1, Math.max(0.1, opacity))
  document.documentElement.style.setProperty('--overlay-opacity', String(value))
}
