import { defineAsyncComponent, type Component } from 'vue'
import ViewFailed from './components/common/ViewFailed.vue'
import ViewLoading from './components/common/ViewLoading.vue'

/** time before "Loading…" shows, in milliseconds: a load from this machine ends before, and nothing flashes */
const LOADING_DELAY_MS = 200

/**
 * a view whose file is loaded the first time it is shown. "Loading…" takes its place when the load is long, and an error
 * with a button that reloads the page when it fails
 */
export function onDemand<T extends Component>(loader: () => Promise<{ default: T }>): T {
  return defineAsyncComponent({
    loader,
    loadingComponent: ViewLoading,
    errorComponent: ViewFailed,
    delay: LOADING_DELAY_MS,
  })
}
