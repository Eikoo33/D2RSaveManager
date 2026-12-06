import type { DescribedItem } from './api'
import { t } from './i18n'

/**
 * Icônes d'état affichées dans les listes d'objets à la place des statistiques.
 *
 * Pour ajouter une icône : écrire une règle (objet -> badge ou null) et l'ajouter à RULES.
 * L'ordre de RULES est l'ordre d'affichage.
 */
export interface ItemBadge {
  /** identifiant stable (clé de rendu, classe CSS `badge-<key>`) */
  key: string
  /** tracés SVG (viewBox 0 0 16 16, trait), dessinés dans l'ordre ; vide = texte seul */
  paths: string[]
  /** texte court affiché à côté de l'icône (un nombre, par exemple) */
  text?: string
  /** infobulle, et texte lu par les lecteurs d'écran */
  title: string
}

type Rule = (item: DescribedItem) => ItemBadge | null

/** objet éthéré */
const ethereal: Rule = (item) =>
  item.ethereal
    ? {
        key: 'ethereal',
        // silhouette de spectre
        paths: ['M4 14 V7 a4 4 0 0 1 8 0 V14 l-2 -1.5 -2 1.5 -2 -1.5 Z', 'M6.5 7.5 h0.01 M9.5 7.5 h0.01'],
        title: t('badge.ethereal'),
      }
    : null

/** sockets : seulement s'il y en a, avec leur nombre */
const sockets: Rule = (item) =>
  item.sockets > 0
    ? {
        key: 'sockets',
        // trou de châsse
        paths: ['M8 2.5 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z', 'M8 5.5 a2.5 2.5 0 1 1 0 5 a2.5 2.5 0 1 1 0 -5 Z'],
        text: String(item.sockets),
        title: t('badge.sockets', { total: item.sockets, used: item.socketed.length }),
      }
    : null

/** propriété « +N aux compétences d'un arbre (classe uniquement) », en anglais ou en français */
const SKILL_TAB = /^\+\d+ .*\(.+ (Only|uniquement)\)$/i

/** grand charme : son « +1 to … Skills (Classe Only) », la propriété qui fait sa valeur */
const grandCharmSkill: Rule = (item) => {
  if (item.code !== 'cm3') return null
  const prop = item.properties.find((p) => SKILL_TAB.test(p))
  return prop ? { key: 'skilltab', paths: [], text: prop, title: prop } : null
}

const RULES: Rule[] = [grandCharmSkill, ethereal, sockets]

export function itemBadges(item: DescribedItem): ItemBadge[] {
  return RULES.map((rule) => rule(item)).filter((b): b is ItemBadge => b !== null)
}
