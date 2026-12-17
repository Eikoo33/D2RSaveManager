import { onMounted, onUnmounted, reactive, watch } from 'vue'
import { api, type FavouriteList, type ItemRecord } from './api'
import { t } from './i18n'
import { store, toast, toastError } from './store'

/**
 * Listes de favoris, partagées par les boutons ★ et + des lignes d'objets (fiches, onglet Objets) ; le sous-onglet
 * Favoris de Transfert pourra s'en servir aussi. API :
 * - `followFavourites()`, dans le `setup` d'une vue : lit les listes à son ouverture, puis une fois par changement des
 *   sauvegardes (`store.revision`) tant qu'une vue est ouverte, quel que soit leur nombre ;
 * - `favourites.lists` (réactif), `listNames()`, `listsOf(id)` : ce qu'on lit ;
 * - `toggleFavourite(liste, objet, coché)`, `createFavouriteList(nom, objet?)`,
 *   `addToFavouriteList(liste, objets, créer?)` : ce qu'on change.
 * Chaque route des favoris renvoie la vue entière : elle remplace les listes. Chaque échec est un toast d'erreur qui
 * donne le message du backend.
 */
export const favourites = reactive({ lists: [] as FavouriteList[] })

/** lit les listes ; un échec est un toast d'erreur, les listes restent alors telles quelles */
async function readFavourites(): Promise<void> {
  try {
    favourites.lists = (await api.favourites()).lists
  } catch (e) {
    toastError(e)
  }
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
    if (on) favourites.lists = (await api.addFavourite(list, record.id)).lists
    else {
      const entries = favourites.lists.find((l) => l.name === list)!.entries
      const entry = entries.find((e) => e.copies.some((c) => c.id === record.id))!
      favourites.lists = (await api.removeFavourite(list, entry.id)).lists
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
    favourites.lists = (await api.createFavouriteList(name)).lists
    if (record) favourites.lists = (await api.addFavourite(name, record.id)).lists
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
    if (create) favourites.lists = (await api.createFavouriteList(list)).lists
    for (const r of records) {
      if (r.compact) cannot.push(r.item.name)
      else if (listsOf(r.id).includes(list)) already.push(r.item.name)
      else {
        favourites.lists = (await api.addFavourite(list, r.id)).lists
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

/** vue qui montre les favoris : elle les lit à son ouverture et les suit ensuite */
export function followFavourites(): void {
  onMounted(() => {
    followers++
    void readFavourites()
  })
  onUnmounted(() => followers--)
}
