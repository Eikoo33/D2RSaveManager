<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { dialog } from '../dialogs'
import { t } from '../i18n'

const input = ref<HTMLInputElement | null>(null)
const okButton = ref<HTMLButtonElement | null>(null)

watch(
  () => dialog.current,
  async (d) => {
    if (!d) return
    await nextTick()
    if (d.kind === 'prompt') {
      input.value?.focus()
      input.value?.select()
    } else {
      okButton.value?.focus()
    }
  },
)

function ok() {
  const d = dialog.current
  if (!d) return
  d.resolve(d.kind === 'prompt' ? d.value : 'ok')
}

function cancel() {
  dialog.current?.resolve(null)
}
</script>

<template>
  <Transition name="fade">
    <div v-if="dialog.current" class="backdrop" @mousedown.self="cancel" @keydown.esc="cancel">
      <form
        class="dialog"
        :role="dialog.current.kind === 'alert' ? 'alertdialog' : 'dialog'"
        aria-modal="true"
        @submit.prevent="ok"
      >
        <h3>{{ dialog.current.title }}</h3>
        <p v-if="dialog.current.message" class="muted">{{ dialog.current.message }}</p>
        <input
          v-if="dialog.current.kind === 'prompt'"
          ref="input"
          v-model="dialog.current.value"
          type="text"
          :placeholder="dialog.current.placeholder"
          @keydown.esc="cancel"
        />
        <div class="actions">
          <button v-if="dialog.current.kind !== 'alert'" type="button" @click="cancel">{{ t('cancel') }}</button>
          <button ref="okButton" type="submit" :class="dialog.current.danger ? 'danger' : 'primary'">
            {{ dialog.current.okLabel }}
          </button>
        </div>
      </form>
    </div>
  </Transition>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  background: var(--veil);
  display: grid;
  place-items: center;
  z-index: 100;
  backdrop-filter: blur(2px);
}
.dialog {
  width: min(440px, calc(var(--screen-width) - 32px));
  gap: 12px;
}
/* the question is the first line of the window, without a title strip */
h3 {
  font-family: var(--body);
  font-size: 17px;
  letter-spacing: 0;
  color: var(--gold-pale);
}
.dialog p {
  margin: 0;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 4px;
}
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.15s;
}
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
