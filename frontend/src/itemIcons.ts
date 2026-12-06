/** Icônes des runes, gemmes et matériaux, nommées par code d'objet (assets/items), intégrées au build. */
const ITEM_ICONS: Record<string, string> = Object.fromEntries(
  Object.entries(
    import.meta.glob<string>('./assets/items/*.{png,webp,gif,jpg}', { eager: true, import: 'default' }),
  ).map(([path, url]) => [path.split('/').pop()!.replace(/\.\w+$/, ''), url]),
)

export const itemIcon = (code: string): string | undefined => ITEM_ICONS[code]
