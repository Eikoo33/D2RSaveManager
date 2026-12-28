<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord } from '../../../api'
import { type Key, t } from '../../../i18n'
import { recordOwner } from '../../../ownerLabel'
import { differentValues } from '../../../spareCopies'
import OwnerLink from '../owner/OwnerLink.vue'

/**
 * Why the copy of a row is there, compared with another copy of the item: the values that differ, one line per copy,
 * the better one last and in green, and where the other copy is. `against` tells the other copy: the kept one, at least
 * as good, or the worn one, which the copy of the row beats. Two equal copies have one line. With `plain`, the owner is
 * a plain text.
 */
const props = defineProps<{ copy: ItemRecord; other: ItemRecord; against: 'kept' | 'worn'; plain?: boolean }>()

const LABELS: Record<typeof props.against, Key> = { kept: 'spare.kept', worn: 'spare.worn' }
const lines = computed(() => {
  const [own, others] = differentValues(props.copy, props.other)
  const other = { label: LABELS[props.against], values: others.join(' · ') || t('spare.sameValues'), place: props.other }
  if (!own.length) return [other]
  const copy = { label: 'spare.thisOne' as Key, values: own.join(' · '), place: null }
  return props.against === 'kept' ? [copy, other] : [other, copy]
})
</script>

<template>
  <dl class="spare-values">
    <template v-for="{ label, values, place } in lines" :key="label">
      <dt>{{ t(label) }}</dt>
      <dd>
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
.other {
  margin-left: 6px;
  color: var(--muted);
}
</style>
