import { onMounted, onUnmounted, reactive, watch } from 'vue'
import { api, type BufferedItem, type BufferReference, type BufferView, type ItemRecord, type UnverifiedBufferItem } from './api'
import { t } from './i18n'
import { store, toast } from './store'

/** pictogramme du tampon (un bac où entre une flèche), pour son bouton et sa marque : chemins d'un viewBox 24 × 24 */
export const BUFFER_ICON = ['M4 13v6h16v-6', 'M4 13h4.5l1.5 2.5h4l1.5-2.5H20', 'M12 3v9', 'M8.5 8.5 12 12l3.5-3.5']

/** message du panneau du tampon, gardé jusqu'à ce que l'utilisateur le ferme */
export interface BufferNotice {
  /** clé anti-doublon : `removed|<nom>|<raison>` ou `unverified|<référence>` */
  key: string
  kind: 'removed' | 'unverified'
  name: string
  /** objet retiré : la raison donnée par le backend */
  message?: string
  /** référence non vérifiée : le fichier illisible, et la référence que le message permet de retirer du tampon */
  file?: string
  reference?: BufferReference
}

/**
 * Tampon de déplacement, partagé par le panneau de l'onglet Transfert, les tuiles des objets et les lignes des fiches
 * et de l'onglet Objets (bouton et marque du tampon). Le tampon est indépendant de la sélection de « Déplacer vers… ».
 * Chaque route du tampon renvoie la vue entière relue par le backend : elle remplace les objets et les références non
 * vérifiées, et ajoute ses messages à ceux encore ouverts, sans doublon. Les messages restent jusqu'à leur fermeture.
 */
export const moveBuffer = reactive({
  entries: [] as BufferedItem[],
  unverified: [] as UnverifiedBufferItem[],
  notices: [] as BufferNotice[],
  loadError: null as string | null,
})

/**
 * applique une vue du backend (routes du tampon, ou liste de favoris mise dans le tampon) ; un message encore ouvert
 * (même clé) n'est pas répété
 */
export function showBuffer(view: BufferView): void {
  moveBuffer.entries = view.entries
  moveBuffer.unverified = view.unverified
  const notices: BufferNotice[] = [
    ...view.removed.map((r) => ({
      key: `removed|${r.name}|${r.reason}`,
      kind: 'removed' as const,
      name: r.name,
      message: r.message,
    })),
    ...view.unverified.map((u) => ({
      key: `unverified|${u.reference}`,
      kind: 'unverified' as const,
      name: u.name,
      file: u.file,
      reference: u.reference,
    })),
  ]
  for (const n of notices) if (!moveBuffer.notices.some((o) => o.key === n.key)) moveBuffer.notices.push(n)
}

/** lit le tampon ; un échec est gardé jusqu'à la lecture suivante réussie */
export async function readBuffer(): Promise<void> {
  try {
    showBuffer(await api.buffer())
    moveBuffer.loadError = null
  } catch (e) {
    moveBuffer.loadError = (e as Error).message
  }
}

/** met l'objet dans le tampon (dépôt sur le panneau du tampon) ; renvoie le refus, qui nomme l'objet, ou null */
export async function putInBuffer(item: { id: string; name: string }): Promise<string | null> {
  try {
    showBuffer(await api.addToBuffer(item.id))
    return null
  } catch (e) {
    return t('itemMove.refused', { name: item.name, message: (e as Error).message })
  }
}

/** ferme un message */
export function closeNotice(key: string): void {
  moveBuffer.notices = moveBuffer.notices.filter((n) => n.key !== key)
}

/** retire une référence du tampon (l'objet reste dans sa sauvegarde) et ferme son message s'il en a un */
export async function takeOutOfBuffer(reference: BufferReference): Promise<void> {
  showBuffer(await api.removeFromBuffer(reference))
  closeNotice(`unverified|${reference}`)
}

/** vide le tampon ; les messages des références non vérifiées n'ont plus d'objet, ceux des objets retirés restent */
export async function emptyBuffer(): Promise<void> {
  showBuffer(await api.clearBuffer())
  moveBuffer.notices = moveBuffer.notices.filter((n) => n.kind !== 'unverified')
}

/** objet du tampon qui a cet id (l'id de l'objet là où il est maintenant) */
export function bufferEntryOf(itemId: string): BufferedItem | undefined {
  return moveBuffer.entries.find((e) => e.itemId === itemId)
}

/**
 * Bouton du tampon d'une ligne : met l'objet dans le tampon (un toast le confirme), ou l'en retire s'il y est (sans
 * toast : sa marque disparaît). Un refus est un toast d'erreur qui nomme l'objet. La sélection n'est pas touchée.
 */
export async function toggleBuffer(item: ItemRecord): Promise<void> {
  const name = item.item.name
  const entry = bufferEntryOf(item.id)
  try {
    if (entry) await takeOutOfBuffer(entry.reference)
    else {
      showBuffer(await api.addToBuffer(item.id))
      toast(t('buffer.putOne', { name }))
    }
  } catch (e) {
    toast(t('itemMove.refused', { name, message: (e as Error).message }), 'error', 7000)
  }
}

/** nombre de vues ouvertes qui montrent le tampon */
let followers = 0
// une seule relecture par changement des sauvegardes, quel que soit le nombre de vues ouvertes
watch(
  () => store.revision,
  () => {
    if (followers > 0) void readBuffer()
  },
)

/** vue qui montre le tampon (panneau, bouton, marques) : elle le lit à son ouverture et le suit ensuite */
export function followBuffer(): void {
  onMounted(() => {
    followers++
    void readBuffer()
  })
  onUnmounted(() => followers--)
}
