<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord } from '../../../api'
import { type Against, ROW_SIDES } from '../../../cardPair'
import { t } from '../../../i18n'
import { recordOwner } from '../../../ownerLabel'
import { differentValues } from '../../../spareCopies'
import OwnerLink from '../owner/OwnerLink.vue'

/**
 * Why the copy of a row is there, compared with another copy of the item: the values that differ, one line per copy,
 * the better one last and in green, and where the other copy is. `against` tells the other copy: the kept one, at least
 * as good, or the worn one, which the copy of the row beats. Two equal copies have one line. With `plain`, the owner is
 * a plain text. With `toned`, the label and
 * the values of each copy have the colour of its card (`ComparedCards`).
 */
const props = defineProps<{
  copy: ItemRecord
  other: ItemRecord
  against: Against
  plain?: boolean
  toned?: boolean
}>()

const lines = computed(() => {
  const [own, others] = differentValues(props.copy, props.other)
  const lines = ROW_SIDES[props.against].map(({ of, title, tone }) => ({
    label: title,
    tone: props.toned && tone,
    values: (of === 'copy' ? own : others).join(' · ') || t('spare.sameValues'),
    place: of === 'other' && props.other,
  }))
  return own.length ? lines : lines.filter(({ place }) => place)
})
</script>

<template>
  <dl class="spare-values">
    <template v-for="{ label, tone, values, place } in lines" :key="label">
      <dt :class="tone">{{ t(label) }}</dt>
      <dd :class="tone">
        <span class="values">{{ values }}</span>
        <template v-if="place">
          {{ ' ' }}<OwnerLink
            class="other"
            :owner-type="place.ownerType"
            :owner-id="place.ownerId"
            :name="recordOwner(place)"
            :item-id="place.id"
            :detail="place.locationLabel"
            :plain="plain"
          />
        </template>
      </dd>
    </template>
  </dl>
</template>

<style scoped>
/* the values of the two copies start at the same place, one above the other */
.spare-values {
  display: grid;
  grid-template-columns: max-content minmax(0, 1fr);
  column-gap: 8px;
  margin: 0;
  font-size: 13px;
  line-height: 1.35;
}
dt {
  color: var(--muted);
}
dd {
  margin: 0;
  overflow-wrap: anywhere;
}
dd:last-child .values {
  color: var(--ok);
}
dt.worse,
.worse .values {
  color: var(--worse);
}
dt.better {
  color: var(--ok);
}
.other {
  margin-left: 6px;
  color: var(--muted);
}
</style>
