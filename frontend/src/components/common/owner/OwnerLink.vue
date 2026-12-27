<script setup lang="ts">
import { openOwner } from '../../../store'
import { t } from '../../../i18n'

/**
 * Name of a character (or of a shared stash) as a link: opens its sheet in the Characters tab.
 * With `itemId`, the item is selected there; `detail` (its place, for example) is part of the link. With `plain`
 * (read-only sheet of a character of a backup), the name and the detail are plain text that opens nothing.
 */
defineProps<{ ownerType: string; ownerId: string; name: string; itemId?: string; detail?: string; plain?: boolean }>()
</script>

<template>
  <span v-if="plain"
    ><span class="name">{{ name }}</span
    ><span v-if="detail" class="detail"> · {{ detail }}</span></span
  >
  <span
    v-else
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
.detail {
  color: var(--faint);
}
/* the name is underlined at rest, so that it reads as a link; its place only on hover and focus */
.owner-link .name {
  text-decoration: underline 1px var(--gold-deep);
  text-underline-offset: 3px;
}
.owner-link .detail {
  text-decoration: underline 1px transparent;
  text-underline-offset: 3px;
}
.owner-link .name,
.owner-link .detail {
  transition:
    color 0.15s,
    text-decoration-color 0.15s;
}
.owner-link:is(:hover, :focus-visible) :is(.name, .detail) {
  color: var(--gold);
  text-decoration-color: currentColor;
}
.owner-link:focus-visible {
  outline: none;
}
</style>
