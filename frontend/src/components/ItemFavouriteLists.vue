<script setup lang="ts">
import { computed } from 'vue'
import { listsOf } from '../favourites'
import { t } from '../i18n'

/**
 * Cadre des listes de favoris où est un objet lu (`itemId` : `ItemRecord.id`), posé sous sa fiche partout où une fiche
 * a un objet lu : un titre à ★ dorée, puis une liste par ligne, dans l'ordre des listes. Absent quand l'objet n'est
 * dans aucune liste ; en lecture seule. La vue qui le montre suit les favoris (`followFavourites()`).
 */
const props = defineProps<{ itemId: string }>()

const lists = computed(() => listsOf(props.itemId))
</script>

<template>
  <section v-if="lists.length" class="item-favourite-lists">
    <h4 class="panel-title title">
      <span class="star" aria-hidden="true">★</span>{{ ' ' }}{{ t('favourite.listsTitle') }}
    </h4>
    <ul>
      <li v-for="name in lists" :key="name">{{ name }}</li>
    </ul>
  </section>
</template>

<style scoped>
/* le cadre de la fiche (ItemTooltip), plus serré, 8 px sous elle ; centré comme elle */
.item-favourite-lists {
  margin-top: 8px;
  background: rgba(8, 7, 6, 0.96);
  border: 1px solid var(--border-strong);
  border-radius: 8px;
  padding: 10px 16px;
  text-align: center;
  font-size: 13px;
  box-shadow: var(--shadow);
}
.star {
  color: var(--gold);
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
</style>
