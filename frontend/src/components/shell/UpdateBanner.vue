<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { store } from '../../store'
import { t } from '../../i18n'
import { checkForUpdate, dismissedVersion, dismissVersion, newerRelease } from '../../updateCheck'
import ExternalIcon from '../common/ExternalIcon.vue'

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
    <span class="said">
      <strong>{{ t('update.available', { version: release.version }) }}</strong>
      {{ t('update.current', { version: store.status!.version }) }}
    </span>
    <a class="button small" :href="release.url" target="_blank" rel="noopener">
      {{ t('update.download') }}
      <ExternalIcon />
    </a>
    <button type="button" class="small ignore" @click="dismiss(release.version)">{{ t('update.dismiss') }}</button>
  </div>
</template>

<style scoped>
.update {
  border-bottom: 1px solid #1d5b61;
  background: #0f3236;
  color: #8fe3dc;
}
.said strong {
  font-weight: 600;
  color: #d4f7f3;
}
/* narrow window: the sentence wraps, never a button */
.update :is(.button, .ignore) {
  flex: none;
  white-space: nowrap;
}
.update .button {
  border-color: #3d8f96;
  color: #d4f7f3;
}
.update .ignore {
  margin-left: auto;
  border-color: #1d5b61;
  color: inherit;
}
.update :is(.button, .ignore):hover {
  border-color: var(--gold);
}
</style>
