<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { store } from '../store'
import { t } from '../i18n'
import { checkForUpdate, dismissedVersion, dismissVersion, newerRelease } from '../updateCheck'

const dismissed = ref(dismissedVersion())

/** newer release to announce, not ignored (EF-ETAT-04) */
const release = computed(() => (newerRelease.value?.version === dismissed.value ? null : newerRelease.value))

// a single check per page load, as soon as the first status gives the running version
let asked = false
watch(
  () => store.status?.version,
  (version) => {
    if (!version || asked) return
    asked = true
    void checkForUpdate(version)
  },
  { immediate: true },
)

function dismiss(version: string) {
  dismissVersion(version)
  dismissed.value = version
}
</script>

<template>
  <!-- common shape of the banners (.banner): style of App.vue, which applies to the root of this component -->
  <div v-if="release" class="banner update">
    {{ t('update.available', { version: release.version }) }}
    <a :href="release.url" target="_blank" rel="noopener">{{ t('update.download') }}</a>
    <button
      class="ghost"
      :title="t('update.dismiss')"
      :aria-label="t('update.dismiss')"
      @click="dismiss(release.version)"
    >
      ✕
    </button>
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
