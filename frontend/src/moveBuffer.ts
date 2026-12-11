import { reactive } from 'vue'
import { api, type BufferedItem, type BufferReference, type BufferView, type UnverifiedBufferItem } from './api'
import { t } from './i18n'
import { unpick } from './selection'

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
 * Tampon de déplacement, partagé par le panneau de l'onglet Transfert et la barre de sélection (de toute fiche).
 * Chaque route du tampon renvoie la vue entière relue par le backend : elle remplace les objets et les références non
 * vérifiées, et ajoute ses messages à ceux encore ouverts, sans doublon. Les messages restent jusqu'à leur fermeture.
 */
export const moveBuffer = reactive({
  entries: [] as BufferedItem[],
  unverified: [] as UnverifiedBufferItem[],
  notices: [] as BufferNotice[],
  loadError: null as string | null,
})

/** applique une vue du backend ; un message encore ouvert (même clé) n'est pas répété */
function show(view: BufferView): void {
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
    show(await api.buffer())
    moveBuffer.loadError = null
  } catch (e) {
    moveBuffer.loadError = (e as Error).message
  }
}

/**
 * Met les objets dans le tampon un par un, sans s'arrêter à un refus ; ceux qui y entrent quittent la sélection.
 * Renvoie les noms des objets ajoutés et chaque refus, qui nomme l'objet.
 */
export async function putInBuffer(items: { id: string; name: string }[]) {
  const added: string[] = []
  const refused: string[] = []
  for (const item of items) {
    try {
      show(await api.addToBuffer(item.id))
      unpick(item.id)
      added.push(item.name)
    } catch (e) {
      refused.push(t('itemMove.refused', { name: item.name, message: (e as Error).message }))
    }
  }
  return { added, refused }
}

/** ferme un message */
export function closeNotice(key: string): void {
  moveBuffer.notices = moveBuffer.notices.filter((n) => n.key !== key)
}

/** retire une référence du tampon (l'objet reste dans sa sauvegarde) et ferme son message s'il en a un */
export async function takeOutOfBuffer(reference: BufferReference): Promise<void> {
  show(await api.removeFromBuffer(reference))
  closeNotice(`unverified|${reference}`)
}

/** vide le tampon ; les messages des références non vérifiées n'ont plus d'objet, ceux des objets retirés restent */
export async function emptyBuffer(): Promise<void> {
  show(await api.clearBuffer())
  moveBuffer.notices = moveBuffer.notices.filter((n) => n.kind !== 'unverified')
}
