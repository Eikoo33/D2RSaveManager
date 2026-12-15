<script setup lang="ts">
import { ref, watch } from 'vue'
import { store } from '../store'
import { t } from '../i18n'
import { dismissedVersion, dismissVersion, latestRelease, type Release } from '../updateCheck'

/** version publiée plus récente, à annoncer (EF-ETAT-04) */
const release = ref<Release | null>(null)

// une seule demande par chargement de la page, dès que le premier statut donne la version courante
let asked = false
watch(
  () => store.status?.version,
  async (version) => {
    if (!version || asked) return
    asked = true
    const found = await latestRelease(version)
    if (found?.version !== dismissedVersion()) release.value = found
  },
  { immediate: true },
)

function dismiss() {
  dismissVersion(release.value!.version)
  release.value = null
}
</script>

<template>
  <!-- forme commune des bandeaux (.banner) : style de App.vue, qui s'applique à la racine de ce composant -->
  <div v-if="release" class="banner update">
    {{ t('update.available', { version: release.version }) }}
    <a :href="release.url" target="_blank" rel="noopener">{{ t('update.download') }}</a>
    <button class="ghost" :title="t('update.dismiss')" :aria-label="t('update.dismiss')" @click="dismiss">✕</button>
  </div>
</template>

<style scoped>
.update {
  background: #0f3236;
  color: #8fe3dc;
}
.update a {
  color: #b5f0ea;
  text-decoration: underline;
}
.update button.ghost {
  margin-left: auto;
  padding: 0 6px;
  color: inherit;
}
</style>
