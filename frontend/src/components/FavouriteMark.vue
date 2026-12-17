<script setup lang="ts">
import { computed } from 'vue'
import { listsOf } from '../favourites'
import { t } from '../i18n'

/**
 * Marque d'un objet d'au moins une liste de favoris, faite comme celle du tampon (`BufferMark`) : une petite ★ dorée,
 * les listes où il est en infobulle (« In: … »). Pour des exemplaires regroupés (une liste d'ids), elle compte ceux
 * qui sont dans une liste (×N) et nomme une fois chaque liste ; rien si aucun n'y est. La vue qui la montre suit les
 * favoris (`followFavourites()`).
 */
const props = defineProps<{ itemId: string | string[] }>()

const ids = computed(() => [props.itemId].flat())
const count = computed(() => ids.value.filter((id) => listsOf(id).length).length)
const label = computed(() => t('favourite.in', { lists: [...new Set(ids.value.flatMap(listsOf))].join(', ') }))
</script>

<template>
  <span v-if="count" class="favourite-mark" role="img" :title="label" :aria-label="label"
    ><span class="glyph" aria-hidden="true">★</span><template v-if="Array.isArray(itemId)">×{{ count }}</template></span
  >
</template>

<style scoped>
.favourite-mark {
  display: inline-flex;
  align-items: center;
  gap: 1px;
  color: var(--gold);
  font-size: 11px;
  line-height: 1;
  vertical-align: middle;
}
.glyph {
  font-size: 13px;
  line-height: 13px;
}
</style>
