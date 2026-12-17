import { onMounted, onUnmounted, reactive, watch } from 'vue'
import { api, type FavouriteList, type FavouritesView, type ItemRecord } from './api'
import { t } from './i18n'
import { showBuffer } from './moveBuffer'
import { store, toast, toastError } from './store'

/**
 * Listes de favoris, partagées par les boutons ★ et + des lignes d'objets (fiches, onglet Objets), le sous-onglet
 * Favoris de Transfert et le panneau des favoris sous le tampon. API :
 * - `followFavourites()`, dans le `setup` d'une vue : lit les listes à l'ouverture de la première vue qui les suit,
 *   puis une fois par changement des sauvegardes (`store.revision`) tant qu'une vue est ouverte, quel que soit leur
 *   nombre ;
 * - `favourites.lists` (réactif), `favourites.loadError`, `listNames()`, `listsOf(id)` : ce qu'on lit ;
 * - `toggleFavourite(liste, objet, coché)`, `createFavouriteList(nom, objet?)` : ce que changent les lignes ; chaque
 *   échec est un toast d'erreur qui donne le message du backend ;
 * - `createList`, `renameList`, `deleteList`, `addToList`, `removeFromList`, `favouritesToBuffer` : ce que changent
 *   les vues des favoris ; chaque refus est levé, pour que la vue l'affiche à sa place ;
 * - `addToFavouriteList(liste, objets, créer?)` : ce que change la barre de sélection ; chaque refus est un toast
 *   d'erreur.
 * Chaque route des favoris renvoie la vue entière : elle remplace les listes.
 */
export const favourites = reactive({ lists: [] as FavouriteList[], loadError: null as string | null })

/**
 * lit les listes ; un échec est un toast d'erreur et son message est gardé (`loadError`, effacé par la lecture
 * suivante réussie), les listes restent alors telles quelles
 */
async function readFavourites(): Promise<void> {
  try {
    favourites.lists = (await api.favourites()).lists
    favourites.loadError = null
  } catch (e) {
    favourites.loadError = (e as Error).message
    toastError(e)
  }
}

/** applique les listes renvoyées par une route des favoris ; un refus est levé, les listes restent telles quelles */
async function apply(change: Promise<FavouritesView>): Promise<void> {
  favourites.lists = (await change).lists
}
export const createList = (name: string) => apply(api.createFavouriteList(name))
export const renameList = (name: string, newName: string) => apply(api.renameFavouriteList(name, newName))
export const deleteList = (name: string) => apply(api.deleteFavouriteList(name))
/** ajoute l'objet lu `itemId` à la liste */
export const addToList = (list: string, itemId: string) => apply(api.addFavourite(list, itemId))
/** retire de la liste l'objet qui porte l'identifiant du jeu `id` (`FavouriteItem.id`) */
export const removeFromList = (list: string, id: string) => apply(api.removeFavourite(list, id))

/**
 * Met les objets trouvés de la liste dans le tampon (la liste ne change pas) : montre le nouveau tampon, applique les
 * listes reçues, et un toast résume le sort de chaque objet, un succès si au moins un objet est entré dans le tampon,
 * une information sinon. Un refus est levé.
 */
export async function favouritesToBuffer(list: string): Promise<void> {
  const r = await api.favouritesToBuffer(list)
  favourites.lists = r.favourites.lists
  showBuffer(r.buffer)
  const parts = (
    [
      ['favourites.added', r.added],
      ['favourites.alreadyInBuffer', r.alreadyInBuffer],
      ['favourites.notFoundNames', r.notFound],
      ['favourites.firstCopyOnly', r.firstCopyOnly],
    ] as const
  )
    .filter(([, names]) => names.length > 0)
    .map(([key, names]) => t(key, { names: names.join(', ') }))
  toast(parts.join(' '), r.added.length > 0 ? 'ok' : 'info')
}

/** noms des listes, dans l'ordre du backend (par nom, sans tenir compte de la casse) */
export function listNames(): string[] {
  return favourites.lists.map((l) => l.name)
}

/** noms des listes où l'objet est : celles dont un objet a un exemplaire qui porte cet id */
export function listsOf(itemId: string): string[] {
  return favourites.lists
    .filter((l) => l.entries.some((e) => e.copies.some((c) => c.id === itemId)))
    .map((l) => l.name)
}

/**
 * Case d'une liste dans le menu + d'une ligne : ajoute l'objet à la liste par son id, ou l'en retire par l'identifiant
 * du jeu de l'objet de la liste qui porte cet exemplaire (la case n'est cochée que s'il y en a un). Un refus est un
 * toast d'erreur, le message du backend ; les listes restent alors telles quelles.
 */
export async function toggleFavourite(list: string, record: ItemRecord, on: boolean): Promise<void> {
  try {
    if (on) await addToList(list, record.id)
    else {
      const entries = favourites.lists.find((l) => l.name === list)!.entries
      await removeFromList(list, entries.find((e) => e.copies.some((c) => c.id === record.id))!.id)
    }
  } catch (e) {
    toastError(e)
  }
}

/**
 * Crée la liste, puis y ajoute l'objet s'il est donné (« Nouvelle liste… » du menu + d'une ligne). Un refus (nom
 * invalide ou déjà pris, objet refusé) est un toast d'erreur, le message du backend ; une liste refusée ne reçoit rien.
 */
export async function createFavouriteList(name: string, record?: ItemRecord): Promise<void> {
  try {
    await createList(name)
    if (record) await addToList(name, record.id)
  } catch (e) {
    toastError(e)
  }
}

/**
 * Ajoute plusieurs objets à une liste (« Ajouter à une liste… » de la barre de sélection), après l'avoir créée si
 * `create`. Les objets sont ajoutés un à un ; un objet compact (sans identifiant du jeu) ou déjà dans la liste (même
 * après un ajout de la même série : deux exemplaires d'un objet) est passé. Un toast résume ensuite le sort de chacun :
 * un succès si au moins un objet est entré, une information sinon. Un refus du backend est un toast d'erreur, son
 * message, et arrête la série ; les listes gardent ce qui a déjà été ajouté.
 */
export async function addToFavouriteList(list: string, records: ItemRecord[], create = false): Promise<void> {
  const added: string[] = []
  const already: string[] = []
  const cannot: string[] = []
  try {
    if (create) await createList(list)
    for (const r of records) {
      if (r.compact) cannot.push(r.item.name)
      else if (listsOf(r.id).includes(list)) already.push(r.item.name)
      else {
        await addToList(list, r.id)
        added.push(r.item.name)
      }
    }
  } catch (e) {
    toastError(e)
    return
  }
  const parts = [
    added.length ? t('favourite.addedTo', { list, names: added.join(', ') }) : '',
    already.length ? t('favourite.alreadyInNames', { names: already.join(', ') }) : '',
    cannot.length ? t('favourite.cannotNames', { names: cannot.join(', ') }) : '',
  ]
  toast(parts.filter((p) => p).join(' '), added.length ? 'ok' : 'info')
}

/** nombre de vues ouvertes qui montrent les favoris */
let followers = 0
// une seule relecture par changement des sauvegardes (les exemplaires des objets ont pu changer), quel que soit le
// nombre de vues ouvertes
watch(
  () => store.revision,
  () => {
    if (followers > 0) void readFavourites()
  },
)

/**
 * vue qui montre les favoris : la première vue ouverte (aucune autre ne les suit) les lit, puis toutes les suivent ;
 * une vue ouverte à côté d'une autre ne relit rien
 */
export function followFavourites(): void {
  onMounted(() => {
    if (followers++ === 0) void readFavourites()
  })
  onUnmounted(() => followers--)
}
