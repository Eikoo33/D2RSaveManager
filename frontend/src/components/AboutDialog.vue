<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { store } from '../store'
import { t } from '../i18n'

const emit = defineEmits<{ close: [] }>()
const closeButton = ref<HTMLButtonElement | null>(null)

const REPOSITORY = 'https://github.com/Eikoo33/D2RSaveManager'

// le focus dans la fenêtre : Échap la ferme aussitôt
onMounted(() => closeButton.value!.focus())
</script>

<template>
  <div class="backdrop" @mousedown.self="emit('close')" @keydown.esc="emit('close')">
    <div class="dialog" role="dialog" aria-modal="true">
      <h3>{{ t('about') }}</h3>
      <p class="name">D2R Save Manager</p>
      <p v-if="store.status" class="version">
        {{ t('about.version', { version: store.status.version }) }}
      </p>
      <p class="license">{{ t('about.license') }}</p>
      <p class="links">
        <a :href="REPOSITORY" target="_blank" rel="noopener">{{ t('about.repository') }}</a>
        <a :href="`${REPOSITORY}/releases`" target="_blank" rel="noopener">{{ t('about.releases') }}</a>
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
.name {
  font-size: 17px;
  color: var(--gold);
}
.actions {
  display: flex;
  justify-content: flex-end;
}
.links {
  display: flex;
  gap: 16px;
}
</style>
