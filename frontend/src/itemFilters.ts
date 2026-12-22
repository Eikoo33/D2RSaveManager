/** filters of the Items tab without a value: the starting state, which "Reset filters" restores (the sort stays) */
export const NO_FILTER = {
  q: '',
  category: '',
  /** base code within the category (cm1, cm2, cm3 for the charms) */
  code: '',
  quality: '',
  scope: 'all' as 'all' | 'active' | 'archived',
  owner: '',
  ethereal: false,
  /** only the items of the move buffer */
  buffered: false,
  minSockets: '' as '' | number,
}

export type ItemFilterValues = typeof NO_FILTER
