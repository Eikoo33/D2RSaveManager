<script setup lang="ts">
import { openOwner } from '../store'
import { t } from '../i18n'

/**
 * Nom d'un personnage (ou d'un coffre partagé) cliquable : ouvre sa fiche dans l'onglet Characters.
 * Avec `itemId`, l'objet y est sélectionné ; `detail` (son emplacement, par exemple) fait partie du lien.
 */
defineProps<{ ownerType: string; ownerId: string; name: string; itemId?: string; detail?: string }>()
</script>

<template>
  <span
    class="owner-link"
    role="link"
    tabindex="0"
    :title="ownerType === 'stash' ? t('link.openStash') : t('link.openCharacter')"
    @click.stop="openOwner(ownerType, ownerId, itemId)"
    @keydown.enter.stop.prevent="openOwner(ownerType, ownerId, itemId)"
    ><span class="name">{{ name }}</span
    ><span v-if="detail" class="detail"> · {{ detail }}</span></span
  >
</template>

<style scoped>
.owner-link {
  cursor: pointer;
}
.name,
.detail {
  text-decoration: underline;
  text-decoration-color: transparent;
  text-underline-offset: 2px;
  transition:
    color 0.15s,
    text-decoration-color 0.15s;
}
.detail {
  color: var(--faint);
}
.owner-link:hover .name,
.owner-link:hover .detail,
.owner-link:focus-visible .name,
.owner-link:focus-visible .detail {
  color: var(--gold);
  text-decoration-color: currentColor;
}
.owner-link:focus-visible {
  outline: none;
}
</style>
