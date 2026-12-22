<script setup lang="ts">
import { dialog } from '../dialogs'
import { t } from '../i18n'
import PopWindow from './PopWindow.vue'

// Window of a question (confirmation, warning, question with a field) asked with dialogs.ts: the question is the first
// line, the text follows, then the field; the buttons are in the foot, Cancel first.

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
    <!-- a question that replaces another one opens a new window: it takes the focus -->
    <PopWindow
      v-if="dialog.current"
      :key="dialog.current.id"
      tag="form"
      :role="dialog.current.kind === 'alert' ? 'alertdialog' : 'dialog'"
      :aria-label="dialog.current.title"
      :width="500"
      above
      @submit.prevent="ok"
      @close="cancel"
    >
      <div class="question">
        <h3>{{ dialog.current.title }}</h3>
        <p v-if="dialog.current.message" class="muted">{{ dialog.current.message }}</p>
        <input
          v-if="dialog.current.kind === 'prompt'"
          v-model="dialog.current.value"
          type="text"
          autofocus
          :placeholder="dialog.current.placeholder"
        />
      </div>
      <template #foot>
        <button v-if="dialog.current.kind !== 'alert'" type="button" @click="cancel">{{ t('cancel') }}</button>
        <button
          type="submit"
          :autofocus="dialog.current.kind !== 'prompt'"
          :class="dialog.current.danger ? 'danger' : 'primary'"
        >
          {{ dialog.current.okLabel }}
        </button>
      </template>
    </PopWindow>
  </Transition>
</template>

<style scoped>
/* with the padding of the window: 20 px above, 24 px on the sides, 22 px below */
.question {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 4px 6px 6px;
}
/* the question is the first line of the window, without a title strip */
h3 {
  font-family: var(--body);
  font-size: 17px;
  line-height: 1.3;
  letter-spacing: 0;
  color: var(--gold-pale);
}
p {
  margin: 0;
  line-height: 1.5;
}
input {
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
