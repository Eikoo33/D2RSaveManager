<script setup lang="ts">
import { ref } from 'vue'
import { LOG_SOURCES, type LogSource } from '../../api'
import { t } from '../../i18n'
import LogList from './LogList.vue'

// Log tab of the settings: two sub-tabs, one for the log of the application, open first, and one for the log of the
// overlay.

/** `openGeneral`: the tab that sets the level written by the application */
const emit = defineEmits<{ openGeneral: [] }>()

const source = ref<LogSource>('application')
</script>

<template>
  <div class="log-panel">
    <!-- sub-tab bar: shared style of style.css (.subtabs) -->
    <div class="subtabs" role="tablist">
      <button
        v-for="s in LOG_SOURCES"
        :key="s"
        type="button"
        role="tab"
        :aria-selected="source === s"
        @click="source = s"
      >
        {{ t(`log.source.${s}`) }}
      </button>
    </div>
    <!-- each list is kept while the other one is shown: it finds its filters again -->
    <KeepAlive>
      <LogList :key="source" role="tabpanel" :source="source" @open-general="emit('openGeneral')" />
    </KeepAlive>
  </div>
</template>

<style scoped>
/* fills the height that its tab gives */
.log-panel {
  flex: 1 1 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
</style>
