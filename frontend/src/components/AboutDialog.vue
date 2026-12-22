<script setup lang="ts">
import { store } from '../store'
import { t } from '../i18n'
import PopWindow from './PopWindow.vue'

const emit = defineEmits<{ close: [] }>()

const REPOSITORY = 'https://github.com/Eikoo33/D2RSaveManager'
const LINKS = [
  { href: REPOSITORY, label: 'about.repository' },
  { href: `${REPOSITORY}/releases`, label: 'about.releases' },
  { href: `${REPOSITORY}/issues`, label: 'about.issues' },
] as const
</script>

<template>
  <PopWindow :title="t('about')" :width="540" @close="emit('close')">
    <header>
      <img class="logo" src="/favicon.svg" alt="" aria-hidden="true" />
      <h2 class="name app-name">D2R Save Manager</h2>
      <span v-if="store.status" class="version badge">
        {{ t('about.version', { version: store.status.version }) }}
      </span>
    </header>
    <p class="license">{{ t('about.license') }}</p>
    <p class="links">
      <a
        v-for="link in LINKS"
        :key="link.href"
        class="button small"
        :href="link.href"
        target="_blank"
        rel="noopener"
      >
        {{ t(link.label) }}
        <svg class="external" viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
          <path d="M9 2h5v5M14 2L7 9M12 10v4H2V4h4" />
        </svg>
      </a>
    </p>
    <p class="third-party muted">{{ t('about.thirdParty') }}</p>
    <template #foot>
      <!-- the focus goes into the window: Escape closes it at once -->
      <button type="button" autofocus @click="emit('close')">{{ t('close') }}</button>
    </template>
  </PopWindow>
</template>

<style scoped>
p {
  margin: 0;
}
header {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 4px 0 14px;
  border-bottom: 1px solid var(--border);
}
.logo {
  width: 64px;
  height: 64px;
  display: block;
}
.name {
  font-size: 22px;
  letter-spacing: 0.02em;
  color: var(--gold);
}
.license,
.third-party {
  text-align: center;
}
.links {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
}
.external {
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
  color: var(--muted);
}
.third-party {
  font-size: 12.5px;
}
</style>
