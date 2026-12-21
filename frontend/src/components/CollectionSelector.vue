<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { CollectionChoice } from '../api'
import { chooseCollection, collection, deleteDatedCollection, startDatedCollection } from '../collection'
import { confirmDialog } from '../dialogs'
import { formatDate, formatDays, formatNumber, t, tCount } from '../i18n'
import { modeName } from '../gameMode'
import { store, toast } from '../store'

// Haut de l'onglet Collection : la liste des collections à montrer (la globale, la collection datée, chaque trophée),
// les boutons de début et de suppression de la collection datée, et la ligne de son état. Rien ne se montre tant que
// la collection datée n'est pas lue, ni quand le réglage des collections datées est coupé.
const dated = computed(() => (collection.dated?.enabled ? collection.dated : null))

/** une entrée de la liste : sa valeur dans le `select`, la collection qu'elle montre, son libellé */
interface Option {
  value: string
  choice: CollectionChoice
  label: string
}

/** valeur d'une collection dans le `select` */
const valueOf = (c: CollectionChoice) => (c.which === 'trophy' ? `trophy:${c.started}` : c.which)

/** la collection globale, la collection datée si elle se lit, puis chaque trophée */
const options = computed<Option[]>(() => {
  const d = dated.value!
  const list: Option[] = [{ value: 'global', choice: { which: 'global' }, label: t('collection.choice.global') }]
  const { state, startedAt } = d.dated
  if (state === 'inProgress' || state === 'paused' || state === 'complete') {
    const label = t('collection.choice.dated', { date: formatDate(startedAt!) })
    list.push({
      value: 'dated',
      choice: { which: 'dated' },
      label: state === 'inProgress' ? label : t(`collection.choice.${state}`, { label }),
    })
  }
  for (const trophy of d.trophies) {
    const choice: CollectionChoice = { which: 'trophy', started: trophy.startedAt }
    const label = t('collection.choice.trophy', {
      start: formatDate(trophy.startedAt),
      end: formatDate(trophy.endedAt),
      duration: formatDays(trophy.endedAt - trophy.startedAt),
    })
    list.push({ value: valueOf(choice), choice, label })
  }
  return list
})

const selected = computed({
  get: () => valueOf(collection.choice),
  set: (value: string) => void chooseCollection(options.value.find((o) => o.value === value)!.choice),
})

/**
 * la suppression se propose sur la collection datée montrée, en cours ou en pause ; illisible, elle ne se montre pas
 * dans la liste : la suppression se propose alors quelle que soit la collection montrée
 */
const deletable = computed(() => {
  const state = dated.value!.dated.state
  if (state === 'unreadable') return true
  return collection.choice.which === 'dated' && (state === 'inProgress' || state === 'paused')
})

/** un début ou une suppression attend sa réponse */
const busy = ref(false)
/** refus du dernier début ou de la dernière suppression : le message du backend, effacé quand le mode change */
const error = ref('')
watch([() => store.status?.gameMode.gameKind, () => store.status?.gameMode.hardcore], () => (error.value = ''))

/** lance une action : les boutons attendent sa réponse, un refus montre son message */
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

/** commence une collection datée, après une confirmation qui dit ce qu'elle est */
async function start() {
  const ok = await confirmDialog(
    t('collection.dated.startTitle'),
    t('collection.dated.startText'),
    t('collection.dated.startOk'),
  )
  if (ok) await run(startDatedCollection)
}

/** supprime la collection datée, après une confirmation de danger qui nomme le mode */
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
    // il peut donner un chemin complet : il reste jusqu'à ce que l'utilisateur le ferme
    toast(setAside ? `${done} ${t('collection.dated.setAside', { path: setAside })}` : done, 'ok', null)
  })
}
</script>

<template>
  <div v-if="dated" class="collection-selector">
    <div class="line">
      <label v-if="options.length > 1">
        <span>{{ t('collection.choice.label') }}</span>
        <select v-model="selected">
          <option v-for="o in options" :key="o.value" :value="o.value">{{ o.label }}</option>
        </select>
      </label>
      <button v-if="dated.dated.state === 'none'" type="button" class="start small" :disabled="busy" @click="start">
        {{ t('collection.dated.start') }}
      </button>
      <button v-if="deletable" type="button" class="delete danger small" :disabled="busy" @click="remove">
        {{ t('collection.dated.delete') }}
      </button>
    </div>
    <p v-if="dated.dated.state === 'complete'" class="state muted">{{ t('collection.dated.complete') }}</p>
    <p v-else-if="dated.dated.state === 'paused'" class="state muted">{{ t('collection.dated.paused') }}</p>
    <p v-else-if="dated.dated.state === 'unreadable'" class="error-text">{{ t('collection.dated.unreadable') }}</p>
    <p v-if="!dated.trophiesReadable" class="error-text">{{ t('collection.dated.trophiesUnreadable') }}</p>
    <p v-if="error" class="error-text">{{ error }}</p>
  </div>
</template>

<style scoped>
.collection-selector {
  margin-top: 14px;
}
/* la liste et les boutons sur une ligne, alignés en bas : le libellé de la liste au-dessus d'elle */
.line {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 8px 14px;
}
label {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
label > span {
  color: var(--muted);
  font-size: 12.5px;
}
/* même hauteur et même ligne de base que les boutons small voisins (comme GameModePicker) : mêmes marges, même
   police ; alignés en bas, le libellé au-dessus ne compte pas */
select {
  min-width: 220px;
  padding: 3px 8px;
  font-size: 12.5px;
}
p {
  margin: 8px 0 0;
  font-size: 13px;
}
</style>
