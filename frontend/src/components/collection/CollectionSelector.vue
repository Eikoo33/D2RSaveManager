<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  chooseCollection,
  collection,
  collectionKey,
  collectionOptions,
  deleteDatedCollection,
  startDatedCollection,
} from '../../collection'
import { confirmDialog } from '../../dialogs'
import { formatNumber, t, tCount } from '../../i18n'
import { modeName } from '../../gameMode'
import { store, toast } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'

/**
 * Collections of the mode shown: the list of those that can be shown (the global one, the dated one, each trophy), the
 * start of a dated collection when there is none, and the state of the current one. Below, "Restore a backup…" (emits
 * `restore`) and "Delete the dated collection" are always there: the one that does not apply is disabled, and a line
 * tells why.
 */
const emit = defineEmits<{ restore: [] }>()

const options = computed(collectionOptions)
const shownKey = computed(() => collectionKey(collection.choice))

/** icon of each kind of collection: a grid, a calendar, a cup */
const ICONS = {
  global: 'M4 5h16v14H4z M4 10h16 M9 5v14',
  dated: 'M4 5h16v15H4z M4 10h16 M8 3v4 M16 3v4',
  trophy: 'M7 4h10v5a5 5 0 0 1-10 0z M7 6H4c0 3 1 5 3.5 5 M17 6h3c0 3-1 5-3.5 5 M12 14v4 M8 20h8',
}

/** the dated collection and the trophies, once they are read and turned on */
const dated = computed(() => (collection.dated?.enabled ? collection.dated : null))

/** why no backup can be restored now; empty when it can */
const restoreHelp = computed(() => {
  if (collection.choice.which !== 'global') return t('collection.restore.helpGlobal')
  return collection.view && !collection.error ? '' : t('collection.restore.helpNotRead')
})

/**
 * why the dated collection cannot be deleted now; empty when it can: in progress or paused, it is deleted while it is
 * shown; unreadable, it is not in the list and is deleted whatever the collection shown
 */
const deleteHelp = computed(() => {
  if (!collection.dated) return t('collection.dated.deleteHelp.notRead')
  if (!dated.value) return t('collection.dated.deleteHelp.off')
  const { state } = dated.value.dated
  if (state === 'none' || state === 'complete') return t(`collection.dated.deleteHelp.${state}`)
  return state === 'unreadable' || collection.choice.which === 'dated' ? '' : t('collection.dated.deleteHelp.notShown')
})

/** a start or a deletion waits for its answer */
const busy = ref(false)
/** refusal of the last start or deletion: the message of the backend, cleared when the mode changes */
const error = ref('')
watch([() => store.status?.gameMode.gameKind, () => store.status?.gameMode.hardcore], () => (error.value = ''))

/** runs an action: the buttons wait for its answer, a refusal shows its message */
async function run(action: () => Promise<void>) {
  busy.value = true
  error.value = ''
  try {
    await action()
  } catch (e) {
    error.value = (e as Error).message
  } finally {
    busy.value = false
  }
}

/** starts a dated collection, after a confirmation that tells what it is */
async function start() {
  const ok = await confirmDialog(
    t('collection.dated.startTitle'),
    t('collection.dated.startText'),
    t('collection.dated.startOk'),
  )
  if (ok) await run(startDatedCollection)
}

/** deletes the dated collection, after a danger confirmation that names the mode */
async function remove() {
  const unreadable = dated.value!.dated.state === 'unreadable'
  const ok = await confirmDialog(
    t('collection.dated.deleteTitle', { mode: modeName(store.status!.gameMode) }),
    t(unreadable ? 'collection.dated.deleteUnreadableText' : 'collection.dated.deleteText'),
    t('collection.dated.deleteOk'),
    true,
  )
  if (!ok) return
  await run(async () => {
    const { found, setAside } = await deleteDatedCollection()
    const done =
      found === null
        ? t('collection.dated.deleted')
        : tCount('collection.dated.deletedFound', found, { found: formatNumber(found) })
    // it can give a full path: it stays until the user closes it
    toast(setAside ? `${done} ${t('collection.dated.setAside', { path: setAside })}` : done, 'ok', null)
  })
}
</script>

<template>
  <div class="collection-selector">
    <p class="choices-label field-label">{{ t('collection.choice.label') }}</p>
    <!-- .lists: the open line has the veil of the open row of a side window (textures.css) -->
    <ul class="choices lists" :aria-label="t('collection.choice.label')">
      <li v-for="o in options" :key="o.key" :class="{ on: o.key === shownKey }">
        <button
          type="button"
          class="choice row"
          :aria-current="o.key === shownKey || undefined"
          @click="o.key !== shownKey && chooseCollection(o.choice)"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true"><path :d="ICONS[o.choice.which]" /></svg>
          <span>{{ o.label }}</span>
        </button>
      </li>
    </ul>
    <button v-if="dated?.dated.state === 'none'" type="button" class="start small" :disabled="busy" @click="start">
      <ButtonIcon name="newDated" />
      {{ t('collection.dated.start') }}
    </button>
    <template v-if="dated">
      <p v-if="dated.dated.state === 'complete'" class="state muted">{{ t('collection.dated.complete') }}</p>
      <p v-else-if="dated.dated.state === 'paused'" class="state muted">{{ t('collection.dated.paused') }}</p>
      <p v-else-if="dated.dated.state === 'unreadable'" class="error-text">{{ t('collection.dated.unreadable') }}</p>
      <p v-if="!dated.trophiesReadable" class="error-text">{{ t('collection.dated.trophiesUnreadable') }}</p>
    </template>
    <button type="button" class="restore small" :disabled="!!restoreHelp" @click="emit('restore')">
      <ButtonIcon name="restore" />
      {{ t('collection.restore.open') }}
    </button>
    <button type="button" class="delete danger small" :disabled="busy || !!deleteHelp" @click="remove">
      <ButtonIcon name="delete" />
      {{ t('collection.dated.delete') }}
    </button>
    <p v-if="restoreHelp" class="help field-hint">{{ restoreHelp }}</p>
    <p v-if="deleteHelp" class="help field-hint">{{ deleteHelp }}</p>
    <p v-if="error" class="error-text">{{ error }}</p>
  </div>
</template>

<style scoped>
.collection-selector {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 6px;
}
p {
  margin: 0;
  overflow-wrap: anywhere;
}
.state,
.error-text {
  font-size: 13px;
}
.choices {
  list-style: none;
  margin: 0 0 6px;
  padding: 0;
}
.choices li {
  border-bottom: 1px solid var(--border);
}
/* the collection shown: gold, with a gold mark on its left */
.choices li.on {
  background: var(--panel-2);
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
  color: var(--gold-pale);
}
/* a line of the list, without the frame of a button; a long label wraps */
.choice {
  display: grid;
  grid-template-columns: 16px minmax(0, 1fr);
  gap: 8px;
  width: 100%;
  padding: 7px 8px;
  border: 0;
  color: inherit;
  font-size: 13.5px;
  line-height: 1.3;
  text-align: left;
}
.choice,
.choice:hover:not(:disabled) {
  background: none;
}
.choices li:not(.on):hover {
  background: var(--panel-3);
}
.choice svg {
  width: 16px;
  height: 16px;
  margin-top: 1px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.6;
}
</style>
