<script setup lang="ts">
// Shown in place of a view whose file could not be loaded (onDemand.ts). Mostly, the application was updated since the
// page was opened: the file is gone, only the new page knows the name of the new one.
import { t } from '../../i18n'
import ButtonIcon from './ButtonIcon.vue'

const reload = () => location.reload()
</script>

<template>
  <div class="empty">
    <p class="error-text" role="alert">{{ t('view.failed') }}</p>
    <button type="button" class="small" @click="reload">
      <ButtonIcon name="refresh" />
      {{ t('view.reload') }}
    </button>
  </div>
</template>

<style scoped>
p {
  margin: 0 0 12px;
}
</style>
