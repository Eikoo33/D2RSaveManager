<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { store } from '../store'
import { t } from '../i18n'

const emit = defineEmits<{ close: [] }>()
const closeButton = ref<HTMLButtonElement | null>(null)

const REPOSITORY = 'https://github.com/Eikoo33/D2RSaveManager'
const LINKS = [
  { href: REPOSITORY, label: 'about.repository' },
  { href: `${REPOSITORY}/releases`, label: 'about.releases' },
  { href: `${REPOSITORY}/issues`, label: 'about.issues' },
] as const

// le focus dans la fenêtre : Échap la ferme aussitôt
onMounted(() => closeButton.value!.focus())
</script>

<template>
  <div class="backdrop" @mousedown.self="emit('close')" @keydown.esc="emit('close')">
    <div class="dialog" role="dialog" aria-modal="true">
      <h3>{{ t('about') }}</h3>
      <header>
        <img class="logo" src="/favicon.svg" alt="" aria-hidden="true" />
        <h2 class="name">D2R Save Manager</h2>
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
      <div class="actions">
        <button ref="closeButton" type="button" @click="emit('close')">
          {{ t('close') }}
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.6);
  display: grid;
  place-items: center;
  z-index: 90;
}
.dialog {
  width: min(460px, calc(100vw - 32px));
  background: var(--panel-2);
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  box-shadow: var(--shadow);
}
.dialog p {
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
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
