<script setup lang="ts">
import { openOwner } from '../store'
import { t } from '../i18n'

/** Nom d'un personnage (ou d'un coffre partagé) cliquable : ouvre sa fiche dans l'onglet Characters. */
defineProps<{ ownerType: string; ownerId: string; name: string }>()
</script>

<template>
  <span
    class="owner-link"
    role="link"
    tabindex="0"
    :title="ownerType === 'stash' ? t('link.openStash') : t('link.openCharacter')"
    @click.stop="openOwner(ownerType, ownerId)"
    @keydown.enter.stop.prevent="openOwner(ownerType, ownerId)"
    >{{ name }}</span
  >
</template>

<style scoped>
.owner-link {
  cursor: pointer;
  text-decoration: underline;
  text-decoration-color: transparent;
  text-underline-offset: 2px;
  transition:
    color 0.15s,
    text-decoration-color 0.15s;
}
.owner-link:hover,
.owner-link:focus-visible {
  color: var(--gold);
  text-decoration-color: currentColor;
  outline: none;
}
</style>
