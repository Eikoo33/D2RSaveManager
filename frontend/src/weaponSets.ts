import { t } from './i18n'

/** views of the choice of the weapon set (`ViewSelector`): I (0) and II (1), each with its full name on hover */
export const weaponSetOptions = () =>
  ['I', 'II'].map((label, value) => ({ value, label, title: t('layout.weaponSet', { n: label }) }))
