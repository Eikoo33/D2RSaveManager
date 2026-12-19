<script setup lang="ts">
import { ref, useId } from 'vue'
import { ApiError, type CollectionStartChoice, type CollectionView } from '../api'
import { loadCollection, startCollection } from '../collection'
import { confirmDialog } from '../dialogs'
import { formatNumber, t } from '../i18n'
import { toast, toastError } from '../store'

// Collection pas commencée : ce qu'il y a à trouver, puis le choix du démarrage (nouvelle collection ou reprise de
// l'existant), confirmé car rien ne remet une collection à zéro. La réussite est dite dans un toast ; la vue relue
// montre alors la collection commencée.
const props = defineProps<{ view: CollectionView }>()

const CHOICES: CollectionStartChoice[] = ['new', 'takeOver']
const id = useId()

/** choix en cours de démarrage ; null sinon */
const running = ref<CollectionStartChoice | null>(null)
/** message du dernier refus, dans la langue de l'interface */
const error = ref<string | null>(null)

/** explication d'un choix : la reprise dépend du type de partie (la Chronique n'existe qu'en Reign of the Warlock) */
function hint(choice: CollectionStartChoice): string {
  return choice === 'new'
    ? t('collection.start.hint.new')
    : t(`collection.start.hint.takeOver.${props.view.gameMode.gameKind}`)
}

/** ce qui a été repris, pour le toast de la réussite */
function done(choice: CollectionStartChoice, fromChronicle: number, foundBefore: number): string {
  if (choice === 'new') return t('collection.start.done.new')
  return t(`collection.start.done.takeOver.${props.view.gameMode.gameKind}`, {
    chronicle: formatNumber(fromChronicle),
    before: formatNumber(foundBefore),
  })
}

async function start(choice: CollectionStartChoice) {
  const { gameKind, hardcore } = props.view.gameMode
  const mode = t('collection.start.mode', {
    kind: t(`gameMode.kind.${gameKind}`),
    hardcore: t(`gameMode.hardcore.${hardcore}`),
  })
  const ok = await confirmDialog(
    t('collection.start.confirmTitle'),
    t(`collection.start.confirm.${choice}`, { mode }),
    t(`collection.start.${choice}`),
  )
  if (!ok) return
  running.value = choice
  error.value = null
  try {
    const result = await startCollection(choice)
    toast(done(choice, result.fromChronicle, result.foundBefore))
  } catch (e) {
    // une autre fenêtre l'a commencée : le refus dans un toast, qui survit à l'écran de démarrage que la vue relue
    // remplace par la collection commencée
    if (e instanceof ApiError && e.code === 'COLLECTION_ALREADY_STARTED') {
      toastError(e)
      await loadCollection()
    } else error.value = (e as Error).message
  } finally {
    running.value = null
  }
}
</script>

<template>
  <div class="collection-start">
    <p class="state">{{ t('collection.notStarted') }}</p>
    <ul class="to-find">
      <li v-for="c in view.categories" :key="c.key">
        {{ t('collection.toFind', { label: c.label, n: formatNumber(c.total) }) }}
      </li>
    </ul>
    <p class="question">{{ t('collection.start.question') }}</p>
    <div class="choices">
      <div v-for="choice in CHOICES" :key="choice" class="choice">
        <button
          :class="choice"
          :disabled="running !== null"
          :aria-describedby="`${id}-${choice}`"
          @click="start(choice)"
        >
          {{ t(`collection.start.${choice}`) }}
        </button>
        <p :id="`${id}-${choice}`" class="hint muted">{{ hint(choice) }}</p>
      </div>
    </div>
    <p v-if="running" class="progress muted" role="status">{{ t(`collection.start.running.${running}`) }}</p>
    <p v-if="error" class="error-text">{{ error }}</p>
  </div>
</template>

<style scoped>
.collection-start > p,
.to-find,
.choices {
  margin: 14px 0 0;
}
.to-find {
  padding-left: 20px;
}
.question {
  font-weight: 600;
}
.choices {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
  gap: 14px;
}
.choice {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 6px;
  padding: 12px 14px;
  border: 1px solid var(--border);
  border-radius: 8px;
}
.hint {
  margin: 0;
  font-size: 13px;
  max-width: 520px;
}
</style>
