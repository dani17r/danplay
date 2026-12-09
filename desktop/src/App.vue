<script setup>
/**
 * La ventana principal: orquesta y poco más.
 *
 * Lo que antes vivía aquí y ahora vive fuera:
 *   la cola y lo que suena   → composables/usePlayback.js (el estado está en Rust)
 *   la lista, su orden y el estado del núcleo → composables/useLibrary.js
 *   la selección y la ficha  → composables/useSelection.js
 *   los menús de clic derecho y lo que hacen → composables/useSongMenus.js
 *   los avisos               → composables/useNotices.js
 *   los diálogos             → composables/useDialog.js
 *   el menú contextual       → composables/useContextMenu.js
 *   tema, densidad y vistas  → composables/usePreferences.js
 *   bienvenida, entrada y duplicados → sus propios componentes
 *
 * Y lo que no se ve al arrancar (el modo estudio, la ficha, Transformar, las
 * otras vistas de la lista…) son islas: llegan cuando hacen falta o un poco
 * antes (ver islands.js).
 */
import { ref, onMounted, onUnmounted, watch, computed, nextTick, useTemplateRef } from 'vue'
import { api, app as tauriApp, core, errorMessage, inTauri } from './api.js'
import { useLibrary, PAGES } from './composables/useLibrary.js'
import { useSelection } from './composables/useSelection.js'
import { useSongMenus } from './composables/useSongMenus.js'
import { onClickOutside } from './composables/useClickOutside.js'
import { useHasScroll, useIsOffscreen } from './composables/useHasScroll.js'
import { useViewport } from './composables/useViewport.js'
import { useWindowShape, SHAPES } from './composables/useWindowShape.js'
import { useDragSong, onDrop } from './composables/useDragSong.js'
import { usePlayback } from './composables/usePlayback.js'
import { useClick } from './composables/useClick.js'
import { useNotices, notify } from './composables/useNotices.js'
import { useDialog, ask } from './composables/useDialog.js'
import { useContextMenu, closeMenu } from './composables/useContextMenu.js'
import {
  usePreferences,
  VIEWS,
  VIEW_NAMES,
  VIEW_ICONS,
  GROUPINGS
} from './composables/usePreferences.js'
import {
  useHotkeys,
  releaseFocusAfterPointer,
  comboOf,
  shouldIgnore
} from './composables/useHotkeys.js'
import { useFocusTrap } from './composables/useFocusTrap.js'
import { useSearch } from './composables/useSearch.js'
import { usePlaylistActions } from './composables/usePlaylistActions.js'
import { useDownloads } from './composables/useDownloads.js'
import { useSequence } from './composables/useSequence.js'
import { useBundle } from './composables/useBundle.js'
import { connectChat } from './composables/chatLink.js'
import { groupSongs } from './utils/groups.js'
import { useRouter } from 'vue-router'
import { routeFor } from './router.js'
import { DENSITIES, SIZES, KIND_LABEL, allThemes } from './themes.js'
import Drawer from './components/ui/Drawer.vue'
import CoverArt from './components/ui/CoverArt.vue'
import Sidebar from './components/Sidebar.vue'
import SongTable from './components/SongTable.vue'
import GroupedSongs from './components/GroupedSongs.vue'
import DetailsEmpty from './components/DetailsEmpty.vue'
import Player from './components/Player.vue'
import Icon from './components/Icon.vue'
import * as islands from './islands.js'
import { vPreload, preloadWhenIdle, warm } from './islands.js'
import { useTerms } from './composables/useTerms.js'
import { compareVersions } from './utils/version.js'
import { version as appVersion } from '../package.json'
import TextField from './components/ui/TextField.vue'
import SelectField from './components/ui/SelectField.vue'
import ToggleField from './components/ui/ToggleField.vue'
import SliderField from './components/ui/SliderField.vue'
import ContextMenu from './components/ui/ContextMenu.vue'
import Loading from './components/ui/Loading.vue'
import ModalDialog from './components/ui/ModalDialog.vue'

// Las islas (islands.js): cada una vale null hasta que llega su trozo, y la
// plantilla no la pinta hasta entonces (`v-if="… && StudyBar"`).
const StudyBar = islands.study.component
const DetailsPanel = islands.details.component
const TransformPanel = islands.transform.component
const TermsModal = islands.terms.component
const WelcomePage = islands.welcome.component
const SearchPanel = islands.searchPanel.component
const SearchResults = islands.searchResults.component
const SelectionBar = islands.selectionBar.component
const CompactPlayer = islands.compactPlayer.component
const SongRows = islands.listViews.rows.component
const SongCards = islands.listViews.cards.component
const SongGrid = islands.listViews.grid.component

/**
 * Trae una isla antes de abrirla. Su trozo es local y no debería fallar; si
 * falla, se dice y no se abre a medias.
 * @param {import('./islands.js').Island<any>} one
 */
async function loaded(one) {
  try {
    await one.load()
    return true
  } catch (e) {
    notify('No se pudo abrir: ' + errorMessage(e))
    return false
  }
}

const player = usePlayback()
// el clic sigue a cada canción aunque el panel de estudio esté cerrado
useClick()
// para la plantilla: dentro de un objeto los refs no se desenvuelven solos
const { shuffle, repeat } = player
const { notices, dismiss } = useNotices()
const { dialog, dialogOk, dialogCancel } = useDialog()
const { menu } = useContextMenu()
const prefs = usePreferences()
const { theme, density, appSize, layout, groupBy, cardSize, showDetails } = prefs

const view = ref({ kind: 'all' })
// El modo estudio (tramos, velocidad sin cambiar el tono, clic, marcadores,
// notas): una barra encima del reproductor. Ocultarla no toca nada de lo que
// suena (antes «Cerrar» quitaba el clic y lo demás); solo «Salir del modo
// estudio» devuelve la canción a como viene. `studyActive`: está puesto
// (montado, aplicando lo de cada canción); `studyOpen`: se ve.
const studyActive = ref(false)
const studyOpen = ref(false)
async function toggleStudy() {
  if (!studyActive.value) {
    // la primera vez, su trozo, si no se adelantó al pasar por el botón
    if (!StudyBar.value && !(await loaded(islands.study))) return
    studyActive.value = true
    studyOpen.value = true
  } else studyOpen.value = !studyOpen.value
}
function exitStudy() {
  studyOpen.value = false
  studyActive.value = false
}
// Abrir una secuencia descargada (MultiTracks…): al acabar, a sonar en el
// estudio, con sus pistas, sus partes y su clic
const sequences = useSequence()
async function openSequence(path) {
  const made = await sequences.open(typeof path === 'string' ? path : undefined)
  if (!made) return
  await refreshAll()
  const song = await api.song(made.id).catch(() => null)
  if (!song) return
  player.setQueue([song], song.id, { kind: 'all', label: 'Secuencias' })
  selection.showDetail(song.id)
  if (!StudyBar.value && !(await loaded(islands.study))) return
  studyActive.value = true
  studyOpen.value = true
}
// Abrir un `.danpista` (la canción con sus pistas, como la que va al
// celular): al acabar, a sonar en el estudio. Si ya estaba, se enseña.
const bundles = useBundle()
async function openBundle(path) {
  const made = await bundles.open(typeof path === 'string' ? path : undefined)
  if (!made) return
  if (!made.existing) await refreshAll()
  const song = await api.song(made.id).catch(() => null)
  if (!song) return
  player.setQueue([song], song.id, { kind: 'all', label: 'Todas las canciones' })
  selection.showDetail(song.id)
  if (!StudyBar.value && !(await loaded(islands.study))) return
  studyActive.value = true
  studyOpen.value = true
}
// «Transformar»: cada canción en su sitio y con su nombre, una a una
const tidyOpen = ref(false)
/** «Transformar» pide los términos aceptados (ver useTerms). */
async function openTransform() {
  if (!(await terms.requireTerms('transform'))) return
  if (TransformPanel.value || (await loaded(islands.transform))) {
    tidyOpen.value = true
  }
}

// ------------------------------------------------- acerca de DanPlay
// Los términos salen solos la primera vez (y si cambian). Las novedades se
// marcan como leídas al abrir su pestaña; tras una actualización, la barra
// lateral lo dice («Nuevo») y un aviso al arrancar.
const terms = useTerms()
// su ventana llega la primera vez que hay que enseñarla
watch(
  () => terms.state.open,
  (open) => open && warm(islands.terms),
  { immediate: true }
)
const NEWS_KEY = 'danplay.releasesSeen'
function readNewsSeen() {
  try {
    return localStorage.getItem(NEWS_KEY) || ''
  } catch {
    return ''
  }
}
const newsSeen = ref(readNewsSeen())
function markNewsSeen() {
  newsSeen.value = appVersion
  try {
    localStorage.setItem(NEWS_KEY, appVersion)
  } catch {
    /* sin almacenamiento: el «Nuevo» se irá con la próxima versión */
  }
}
/** DanPlay se actualizó desde la última vez que se miraron las novedades. */
const unreadNews = computed(
  () => !!newsSeen.value && compareVersions(newsSeen.value, appVersion) < 0
)
/** @param {string} [tab] 'about' | 'news' | 'terms' */
function openAbout(tab = 'about') {
  goTo({ kind: 'about', tab })
}
let termsChecked = false
/** Una vez por sesión, en cuanto el núcleo contesta: la primera vez, los términos. */
async function termsAtStart() {
  if (termsChecked) return
  termsChecked = true
  await terms.showIfFirstTime()
  if (!terms.state.known) termsChecked = false // el núcleo no contestó: al llegar
}
// La lista de la vista, su orden y el estado del núcleo. Lo que se busca lo
// pone el buscador, que se declara más abajo (y a su vez recarga esta lista).
const library = useLibrary({
  view,
  params: () => ({ q: query.value, ...search.filters() })
})
const { songs, listCount, loadingMore, loading, stats, status, waiting } = library
const { configured, missingFolders, sort, sortDesc } = library
const { sortBy, applySort, load, setSongs } = library
// Los repertorios y sus acciones: crear, añadir, exportar, borrar. Necesita
// `view` (para saber de que lista se quita una cancion) y `load` (para
// volver a pedirla despues).
const playlistActions = usePlaylistActions({ view, reload: (quiet) => load(quiet) })
const { playlists } = playlistActions
// Lo que se está bajando, para el número de «Descargas» en la barra lateral.
const downloads = useDownloads()
// De dónde salió lo que suena, para marcarlo en la barra lateral: la lista,
// «Todas las canciones», Favoritos… Con un punto quieto si está en pausa.
const nowPlaying = computed(() => {
  const o = player.origin.value
  if (!o?.kind || !player.track.value) return null
  return { kind: o.kind, id: o.id ?? null, playing: player.state.playing }
})

// La agrupación que se aplica de verdad: «Artistas» siempre agrupa por
// artista, pero eso no cambia la preferencia del usuario para las demás.
const effectiveGroupBy = computed(() =>
  view.value.kind === 'artists' ? groupBy.value || 'artist' : groupBy.value
)
// La lista en el orden en que se ve. Agrupada, los grupos van por orden
// alfabético y dentro de cada uno el de la lista: Mayús elige el tramo que se
// ve entre las dos pulsadas y la cola sigue ese orden. Con el de la lista sin
// agrupar, en «Artistas» ordenada por título Mayús se llevaba canciones de
// otros grupos y «siguiente» saltaba de un artista a otro.
// Los grupos se hacen aquí una vez y la lista agrupada los recibe hechos: los
// hacía cada uno por su lado, dos agrupaciones y dos ordenaciones por cada
// página que llegaba y por cada canción que cambiaba.
const grouped = computed(() =>
  effectiveGroupBy.value ? groupSongs(songs.value, effectiveGroupBy.value) : null
)
const shown = computed(() =>
  grouped.value ? grouped.value.flatMap(([, list]) => list) : songs.value
)
// Solo en los repertorios que uno crea se cambia el orden arrastrando: en
// «Todas», Favoritos o una búsqueda el orden lo dan las columnas, y en la
// lista del reproductor, el momento en que se abrió cada archivo. Agrupada
// tampoco: dentro de un grupo no hay un orden de lista que mover.
const sortable = computed(() => view.value.kind === 'playlist' && !effectiveGroupBy.value)

// Qué está elegido y la ficha de la principal (ver useSelection).
const selection = useSelection({ shown })
const { selected, selectedIds, selectedSongs, detail, select } = selection
// el modo «Seleccionar» (casillas) y lo elegido, también si es una sola
const { selectMode, chosenSongs, allSelected } = selection
const jumpToSong = ref(null)
const viewMenu = ref(false)
const viewBox = useTemplateRef('viewBox')

/** El id de lo que suena, que es lo que las listas necesitan para marcarlo. */
const playingId = computed(() => player.track.value?.id ?? null)

// La ultima vista CON canciones: el chat es una pagina propia, asi que
// cuando se abre, «lo que el usuario esta viendo» es la lista de antes (que
// sigue en `songs`). Con eso el asistente entiende «la segunda», «esta» o
// «las seleccionadas» sin que se lo expliquen.
const listView = ref({ kind: 'all' })
watch(
  view,
  (v) => {
    if (!PAGES.includes(v.kind)) listView.value = { ...v }
  },
  { immediate: true }
)
const brief = (s) => ({ id: s.id, artist: s.artist || '', title: s.title || '' })
/**
 * Lo que la persona tiene delante, para el asistente. Es una función que el
 * chat llama al mandar cada mensaje, no un `computed` que se le pasa: el
 * computed dependía de lo que suena, que Rust cuenta cuatro veces por
 * segundo, y el chat se repintaba entero (con todo su markdown) en cada tick.
 * @returns {import('./api.js').ChatContext}
 */
function chatContext() {
  const t = player.track.value
  const marked = selectedSongs.value.length
    ? selectedSongs.value
    : shown.value.filter((s) => s.id === selected.value)
  const names = {
    all: 'Todas las canciones',
    favorites: 'Favoritos',
    artists: 'Artistas',
    player: 'Reproductor'
  }
  const name =
    listView.value.kind === 'playlist'
      ? listView.value.name
      : query.value.trim()
        ? `Búsqueda «${query.value.trim()}»`
        : names[listView.value.kind] || 'la biblioteca'
  return {
    view: { kind: listView.value.kind, name, id: listView.value.id ?? undefined },
    songs: shown.value.slice(0, 20).map(brief),
    total: songs.value.length,
    selected: marked.slice(0, 20).map(brief),
    playing: t ? { ...brief(t), paused: !player.state.playing } : null
  }
}

// La canción que se lleva en la mano, para pintar el fantasma que sigue al
// puntero. Quien la recibe se declara con `data-drop`; ver useDragSong.
const { drag, cancelDrag } = useDragSong()
// En estrecho los laterales no caben: pasan a abrirse encima del contenido.
// La decisión vive aquí y no repartida en media queries porque cambia el
// COMPORTAMIENTO, no solo el aspecto.
const { isPhone, isCompact, pocket, width } = useViewport()
// la forma de la ventana (normal, completa, columna, cuadrito, barra...)
const windowShape = useWindowShape()
const navOpen = ref(false)
const detailsOpen = ref(false)

// Páginas que no tienen ninguna canción que seleccionar: ahí el panel de
// detalle solo diría «selecciona una canción». En Duplicados SÍ se queda,
// porque desde ahí se pueden escuchar las copias y la ficha se llena.
const WITHOUT_DETAILS = ['settings', 'chat', 'downloads', 'inbox', 'about']
const detailsVisible = computed(
  () => showDetails.value && !WITHOUT_DETAILS.includes(view.value.kind)
)
// Las páginas (Ajustes, el asistente, Descargas…) van por el enrutador, que
// las carga al abrirlas y deja el asistente vivo al salir (ver router.js).
// Quien manda es `view`: el enrutador lo sigue.
const router = useRouter()
const isPage = computed(() => PAGES.includes(view.value.kind))
watch(view, (v) => {
  router.push(routeFor(v)).catch((e) => notify('No se pudo abrir la página: ' + errorMessage(e)))
})
/** Lo que recibe cada página, además de lo suyo. */
const pageBindings = computed(
  () =>
    ({
      downloads: { onReload: refreshAll, initial: view.value.query || '' },
      settings: { onReindexed: refreshAll, onChanged: refreshAll },
      inbox: { waiting: waiting.value, onChanged: refreshAll, onGo: (v) => (view.value = v) },
      duplicates: { onChanged: refreshAll },
      about: { tab: view.value.tab || 'about', onTab: openAbout }
    })[view.value.kind] || {}
)

// al navegar se cierra el panel: en móvil tapa toda la pantalla. Y se sale
// del modo «Seleccionar»: lo elegido era de la otra lista
watch(view, () => {
  navOpen.value = false
  detailsOpen.value = false
  selection.clear()
  selection.setMode(false)
})
watch(isCompact, (v) => {
  if (!v) {
    navOpen.value = false
    detailsOpen.value = false
  }
})
// solo el reproductor (cuadrito, barra): los cajones se cierran; abiertos,
// tapaban el reproductor entero
watch(pocket, (p) => {
  if (p) {
    navOpen.value = false
    detailsOpen.value = false
  }
})
// tocar una canción en móvil abre su ficha: es lo que se espera. En el modo
// «Seleccionar» no: tocar es marcar, y la ficha taparía la lista a cada toque
watch(detail, (c) => {
  if (c && isPhone.value && showDetails.value && !pocket.value && !selectMode.value) {
    detailsOpen.value = true
  }
})
// La ficha es una isla: sin canción, la app pinta lo mismo que ella
// (DetailsEmpty); con la primera que se elige (si no llegó antes en tiempo
// libre), se trae.
watch(detail, (c) => c && warm(islands.details))
// el reproductor en pequeño (cuadrito, barra), al ponerse
watch(pocket, (p) => p && warm(islands.compactPlayer), { immediate: true })

// Atajo para volver a lo que suena. Solo aparece si la lista es larga: con
// pocas canciones se ve todo y el botón solo estorbaría.
const centerEl = useTemplateRef('centerEl')
// el panel que se desplaza, en cualquiera de las cuatro vistas (la lista fina
// y las fichas no estaban: ahí el atajo no salía nunca)
const scrollBox = () => centerEl.value?.querySelector('.table-wrap, .grid, .rows, .cards')
const { hasScroll, recheck: recheckScroll } = useHasScroll(scrollBox)
const { offscreen, recheck: recheckVisible } = useIsOffscreen(scrollBox, () =>
  centerEl.value?.querySelector('.playing')
)
const canJumpToPlaying = computed(
  () => !!playingId.value && hasScroll.value && offscreen.value && !isPage.value
)

const REPEAT_NAMES = {
  list: 'repetir la lista',
  one: 'repetir esta canción',
  once: 'solo esta canción',
  queue: 'la lista una vez'
}

onClickOutside(viewBox, () => {
  viewMenu.value = false
})
// al pasar a una página el menú se cierra del todo: si no, se abriría solo al volver a la lista
watch(isPage, (p) => {
  if (p) viewMenu.value = false
})

// La bienvenida sale mientras no haya nada que enseñar: sin carpetas, o con
// la biblioteca vacía porque la música se movió o se borró por fuera (ver
// WelcomePage). Nunca en Ajustes, que es donde se arregla; y con carpetas
// pero sin canciones, solo en las vistas de la biblioteca: el chat, las
// descargas o una lista con archivos de fuera siguen teniendo sentido.
const LIBRARY_VIEWS = ['all', 'favorites', 'artists']
const showWelcome = computed(() => {
  if (view.value.kind === 'settings') return false
  if (!configured.value) return !songs.value.length
  return stats.value?.total === 0 && LIBRARY_VIEWS.includes(view.value.kind)
})
watch(showWelcome, (v) => v && warm(islands.welcome), { immediate: true })

// Para no recargar en cada aviso: solo cuando el núcleo PASA a estar listo.
let coreWasReady = false
let stopCoreWatch = null
let stopExternalWatch = null
let stopSequenceWatch = null
let stopBundleWatch = null
let stopChangeWatch = null

const title = computed(
  () =>
    ({
      all: 'Todas las canciones',
      favorites: 'Favoritos',
      artists: 'Artistas',
      inbox: 'Entrada',
      settings: 'Ajustes',
      duplicates: 'Duplicados',
      chat: 'Asistente',
      downloads: 'Descargas',
      about: 'Acerca de DanPlay',
      player: 'Reproductor',
      playlist: view.value.name
    })[view.value.kind] || ''
)

// ------------------------------------------------------------------ cargar
/**
 * Recarga TODO lo que la app tiene en memoria: estado y contadores, la lista
 * de la vista, los repertorios, la ficha abierta y los datos de la cola.
 *
 * Es lo que se llama cuando algo cambia en el núcleo, venga de donde venga
 * (el asistente, una descarga que termina, Ajustes, la línea de órdenes).
 * Antes cada página refrescaba «lo suyo» y lo demás se quedaba congelado
 * hasta salir y volver a entrar: la lista decía «6 temas» con tres.
 */
async function refreshAll() {
  await Promise.all([library.refresh(), playlistActions.load(), refreshDetail()])
}

/** La ficha abierta y la copia de la cola, con lo que diga el núcleo ahora. */
async function refreshDetail() {
  const song = await selection.refreshDetail()
  if (song) player.patchItem(song)
}

// Los avisos de cambio llegan cada dos segundos como mucho, y una descarga
// de tres canciones dispara varios seguidos: se agrupan y se refresca una vez.
let changeTimer = null
function onCoreChanged() {
  clearTimeout(changeTimer)
  changeTimer = setTimeout(() => refreshAll(), 250)
}

/**
 * Pone a sonar. La cola pasa a ser la lista que se está viendo, salvo que se
 * diga otra cosa: es lo que se espera al pulsar una canción de una lista.
 */
function play(song, list = null, origin = null) {
  // una «No está» de la lista no tiene archivo: su menú dice qué hacer
  if (song.ghost) {
    selection.only(song.id)
    return notify(
      `«${song.title || song.file}» ya no está en tu biblioteca. ` +
        'Ábrele el menú para buscarla o bajarla otra vez.'
    )
  }
  // pasa a ser la principal sin desordenar lo elegido a mano (ver `follow`)
  selection.follow(song.id)
  // Sobre la que ya está puesta, el botón de la fila es pausa/reanudar: antes
  // volvía a empezar la canción, y no había forma de pararla desde la lista.
  if (!list && player.track.value?.id === song.id) return player.toggle()
  player.setQueue(list || shown.value, song.id, origin || { ...view.value, label: title.value })
  selection.showDetail(song.id)
}

// La ficha como ventana emergente: cuando el panel lateral está oculto (o
// en pantallas estrechas, donde es un cajón), «Ver detalles» la abre aquí.
const detailModal = ref(false)
const detailModalEl = useTemplateRef('detailModalEl')
// como un dialogo: el foco se queda dentro y al cerrar vuelve a donde estaba
useFocusTrap(detailModalEl, { active: detailModal })
const sidePanelShown = computed(() => detailsVisible.value && !isCompact.value)
async function showDetailsOf(song) {
  // la ficha y su trozo (si aún no llegó), a la vez
  const panel = DetailsPanel.value ? null : loaded(islands.details)
  await select(song.id)
  if (panel && !(await panel)) return
  if (isCompact.value && detailsVisible.value && !pocket.value) detailsOpen.value = true
  else detailModal.value = true
}

/** Pone a sonar una lista entera desde el principio. */
function playList(list, origin) {
  if (!list.length) return
  play(list[0], list, origin)
}

/** Play sin nada cargado: suena lo que esté seleccionado en la lista. */
function playSelected() {
  const song = shown.value.find((x) => x.id === selected.value) || shown.value[0]
  if (song) play(song)
}

/**
 * Órdenes que llegan del asistente. El audio lo maneja Rust y la cola vive
 * en `usePlayback`, así que el núcleo no puede reproducir por su cuenta:
 * manda la orden y se ejecuta aquí.
 */
async function runAction(a) {
  if (!a?.kind) return
  if (a.kind === 'play_song') {
    const song = songs.value.find((x) => x.id === a.song_id) || (await api.song(a.song_id))
    if (song) play(song)
    return
  }
  if (a.kind === 'play_playlist') {
    const pl = playlists.value.find((l) => l.id === a.playlist_id)
    const list = (await api.playlistSongs(a.playlist_id)).songs || []
    if (!list.length) return notify('Esa lista está vacía')
    playList(list, {
      kind: 'playlist',
      id: a.playlist_id,
      name: pl?.name,
      label: pl?.name || 'la lista'
    })
    return
  }
  if (a.kind === 'player') {
    const orders = {
      next: () => player.next(),
      previous: () => player.previous(),
      stop: () => player.stop(),
      toggle: () => player.toggle(),
      pause: () => player.state.playing && player.toggle(),
      resume: () => !player.state.playing && player.toggle()
    }
    await orders[a.command]?.()
  }
}

// El asistente sigue su conversacion aunque su pagina no se vea: lo que pida
// (reproducir, recargar) lo hace la app, que no se desmonta nunca.
const disconnectChat = connectChat({ reload: refreshAll, action: runAction, context: chatContext })
connectChat({ go: goTo }) // «Ajustes de IA» en la franja del asistente (se suelta con lo de arriba)

/** Guarda la lista del reproductor como una lista de DanPlay. */
async function savePlayerList() {
  const name = await ask({
    kind: 'prompt',
    title: 'Guardar la lista',
    message:
      'Se guarda tal como está, en el mismo orden. Las canciones de fuera no se copian a la biblioteca: la lista las nombra donde estén.',
    value: 'Del reproductor',
    placeholder: 'Nombre de la lista',
    okLabel: 'Guardar'
  })
  if (!name) return
  try {
    const r = await api.externalSave(String(name).trim())
    notify(`Guardada «${r.name}» con ${r.n} ${r.n === 1 ? 'canción' : 'canciones'}`)
    await playlistActions.load()
  } catch (e) {
    notify(errorMessage(e))
  }
}

/** Limpia el historial del reproductor. Ni toca los archivos ni lo ya guardado. */
async function clearPlayerList() {
  const ok = await ask({
    title: '¿Limpiar el reproductor?',
    message:
      'Se borra el historial de lo que abriste en el reproductor. Los archivos siguen donde estén, y las listas que hayas guardado no se tocan.',
    okLabel: 'Limpiar',
    danger: true
  })
  if (!ok) return
  try {
    await api.externalClear()
    setSongs([])
  } catch (e) {
    notify(errorMessage(e))
  }
}

/** Vuelve a la lista desde la que salió lo que suena y salta a la canción. */
async function goToOrigin() {
  const origin = player.origin.value
  if (!origin) return
  const { label, ...target } = origin
  void label
  if (target.kind && JSON.stringify(target) !== JSON.stringify(view.value)) {
    view.value = target
    await nextTick()
  }
  if (playingId.value != null) selection.follow(playingId.value)
  jumpToSong.value = playingId.value
  setTimeout(() => (jumpToSong.value = null), 1200)
}

// -------------------------------------------------------------- acciones
// Los menús de clic derecho y lo que se hace desde ellos (ver useSongMenus).
const menus = useSongMenus({
  view,
  player,
  playlistActions,
  selection,
  play,
  onUpdated,
  refreshAll,
  reload: (quiet) => load(quiet),
  detailsInView: () => sidePanelShown.value,
  showDetailsOf,
  // «Ver detalles» de un resultado con el panel a la vista: solo se elige, sin ventana
  previewSong: (song) => select(song.id),
  // a la papelera: la canción sale también del desplegable del buscador y de
  // lo elegido
  onRemoved: (ids) => {
    forgetResults(ids)
    selection.forget(ids)
  },
  findInLibrary,
  findToDownload
})
const { setStars, toggleFavorite, toggleBlur, songMenu, playlistMenu } = menus

// ------------------------------------------------------ selección múltiple
// El botón «Seleccionar», la barra con lo que se hace con las elegidas y las
// teclas (Ctrl+A, Supr, Escape). Lo que se hace sale de useSongMenus: lo
// mismo que el menú de clic derecho sobre varias.
const selectToggle = useTemplateRef('selectToggle')
/** La barra se ve con el modo puesto o con dos o más elegidas (Ctrl, Mayús, Ctrl+A). */
const showSelectionBar = computed(() => selectMode.value || chosenSongs.value.length > 1)
watch(showSelectionBar, (v) => v && warm(islands.selectionBar), { immediate: true })
const chosenAllFavorite = computed(
  () => chosenSongs.value.length > 0 && chosenSongs.value.every((s) => s.favorite)
)

/**
 * Todas las que se ven. Solo las cargadas: si el resto aún llega, se dice.
 * Desde la casilla de la cabecera de la tabla (sin `toggle: false`), con
 * todas ya elegidas, es «ninguna».
 * @param {{ toggle?: boolean }} [opts]
 */
function selectAllSongs(opts) {
  if (opts?.toggle !== false && allSelected.value) return selection.selectNone()
  selection.selectAll()
  if (loadingMore.value && chosenSongs.value.length) {
    notify(
      `Elegidas las ${chosenSongs.value.length} que ya han llegado; el resto sigue cargando`,
      'info'
    )
  }
}

/**
 * Supr: en un repertorio, las elegidas salen DE LA LISTA (los archivos no se
 * tocan); en las demás vistas van a la papelera con la confirmación de
 * siempre. En la lista del reproductor no: son archivos de fuera, que ni
 * están en la biblioteca.
 */
function removeChosen() {
  const list = chosenSongs.value
  if (!list.length || view.value.kind === 'player') return
  if (view.value.kind === 'playlist') return menus.removeFromView(list)
  return menus.trash(list)
}

/**
 * «Listo» y Escape: fuera del modo y nada elegido. Con el teclado la barra
 * desaparece con el foco dentro: vuelve al botón «Seleccionar», que sigue
 * ahí. Con el ratón no (el foco se suelta solo al levantar el puntero).
 * @param {Event} [ev]
 */
async function finishSelecting(ev) {
  const fromBar = !!(ev?.target instanceof Element && ev.target.closest('.sel-bar'))
  const keyboard = ev instanceof KeyboardEvent || (ev instanceof MouseEvent && ev.detail === 0)
  selection.finish()
  if (!fromBar || !keyboard) return
  await nextTick()
  if (!document.activeElement || document.activeElement === document.body) {
    selectToggle.value?.focus()
  }
}

/** El botón «Seleccionar»: pone el modo, o termina como «Listo». */
function toggleSelectMode() {
  if (selectMode.value) finishSelecting()
  else selection.setMode(true)
}

/**
 * Ctrl+A, Supr y Escape con el foco fuera de la lista (en el <body> tras un
 * clic, que suelta el foco). Con el foco en una fila los trata la propia
 * lista (useSongList); en un campo de texto, un botón, un menú o un diálogo
 * no se tocan (las reglas de useHotkeys). Solo en las vistas de canciones.
 * @param {KeyboardEvent} e
 * @returns {boolean} si la tecla era suya
 */
function onSelectionKey(e) {
  const combo = comboOf(e)
  if (combo !== 'ctrl+a' && combo !== 'delete' && combo !== 'escape') return false
  if (showWelcome.value || isPage.value || pocket.value || shouldIgnore(e)) return false
  if (combo === 'escape') {
    // sin nada que soltar (ni modo ni barra), Escape no es de la selección
    if (!showSelectionBar.value) return false
    selection.finish()
  } else if (combo === 'ctrl+a') {
    selectAllSongs({ toggle: false })
  } else if (!e.repeat) {
    removeChosen()
  }
  e.preventDefault()
  return true
}

// Qué hacer cuando se suelta lo arrastrado: una canción, o todas las elegidas
// si se agarró una de ellas (`songs`, en el orden en que se ven; con una sola
// es `[song]`). Los destinos se declaran con `data-drop` allí donde estén, así
// que aquí solo hay que decidir qué significa cada uno. Con varias, un solo
// aviso para todas.
onDrop(async (target, song, { after, songs } = {}) => {
  const many = (songs?.length ?? 0) > 1
  const name = song.title || song.file
  if (target.startsWith('sort:')) {
    // el bloque entero, en su orden; soltarlo sobre una de las suyas no hace nada
    if (sortable.value)
      library.moveInPlaylist(many ? songs : song, Number(target.slice(5)), !!after)
  } else if (target === 'favorites') {
    // las que no lo eran (lo mismo que «Favoritas» en la barra de la selección)
    if (many) return menus.favorites(songs)
    if (song.favorite) return notify(`«${name}» ya estaba en favoritos`)
    await toggleFavorite(song)
    notify(`«${name}» a favoritos`, 'ok')
  } else if (target === 'new-playlist') {
    playlistActions.create(many ? songs : song)
  } else if (target.startsWith('playlist:')) {
    const pl = playlists.value.find((l) => String(l.id) === target.slice(9))
    if (!pl) return
    if (many) playlistActions.addManyTo(songs, pl)
    else playlistActions.addTo(song, pl)
  }
})

// --------------------------------------------------------------- buscador
const searchBox = useTemplateRef('searchBox')
const resultsEl = useTemplateRef('resultsEl')
const search = useSearch({ view, reload: () => load() })
const { query, quick, quickLoading, quickOpen, advanced, facets, onlyFavorites, minStars } = search
// el desplegable y la búsqueda avanzada son islas: se adelantan al entrar en
// la caja o pasar por su botón, y si no, llegan al abrirse
watch(quickOpen, (v) => v && warm(islands.searchResults))
watch(advanced, (v) => v && warm(islands.searchPanel))

/**
 * Buscar una «No está» entre lo que ya tienes (quizá con otro nombre): el
 * buscador de arriba, con su artista y su título.
 * @param {string} q
 */
function findInLibrary(q) {
  query.value = q
  nextTick(() => searchBox.value?.querySelector('input')?.focus())
}
/** Buscarla para bajarla otra vez: Descargas, con la búsqueda puesta. @param {string} q */
function findToDownload(q) {
  goTo({ kind: 'downloads', query: q })
}

/** Al elegir un resultado: se abre su ficha sin moverte de sitio. */
async function pickResult(song) {
  quickOpen.value = false
  await select(song.id)
}
/**
 * Reproducir un resultado del desplegable.
 *
 * La cola pasa a ser LO ENCONTRADO, no la lista de la página: si no,
 * «siguiente» no recorrería los resultados, que es lo que se espera después
 * de buscar.
 */
function playResult(song) {
  quickOpen.value = false
  play(song, quick.value, { kind: 'all', label: `Búsqueda «${query.value.trim()}»` })
}
/**
 * Las opciones de un resultado (clic derecho, el «⋯» o la tecla de menú): las
 * mismas que en una fila de la lista —añadir a un repertorio, favorita,
 * estrellas…—, y el desplegable no se cierra: se pueden hacer varias cosas.
 */
function searchMenu(song, ev) {
  menuFromSearch = true
  songMenu(ev, song, {
    fromSearch: true,
    // la que suena se pausa o se reanuda (el menú ya lo dice así); las demás se
    // ponen con lo encontrado como cola, como el botón de la fila
    play: () => (player.track.value?.id === song.id ? player.toggle() : playResult(song))
  })
}
/**
 * Lo elegido en el desplegable (Ctrl/Mayús + clic, las casillas, Ctrl+Espacio):
 * el menú de grupo (el «⋯» de su barra, o el clic derecho sobre una elegida) y
 * «Añadir a una lista ▾». Lo mismo que sobre varias de la lista, pero sin
 * «quitar de esta lista» (`fromSearch`), y el desplegable no se cierra.
 * «Reproducir» pone esas, en el orden de los resultados, como cola, y ese sí
 * lo cierra (como reproducir una sola desde su fila o su menú).
 */
function searchGroupMenu(list, ev) {
  menuFromSearch = true
  menus.groupMenu(ev, list, {
    fromSearch: true,
    play: (chosen) => {
      quickOpen.value = false
      play(chosen[0], chosen, { kind: 'all', label: `Búsqueda «${query.value.trim()}»` })
    }
  })
}
function searchAddToList(list, ev) {
  menuFromSearch = true
  menus.addToList(ev, list)
}
/** Las canciones que ya no están (a la papelera): salen también del desplegable. */
function forgetResults(ids) {
  if (quick.value.some((c) => ids.includes(c.id))) {
    quick.value = quick.value.filter((c) => !ids.includes(c.id))
  }
}
// Elegida una opción del menú de un resultado con el ratón, el foco se perdía en
// el <body>: la caja dejaba de recibir lo que se escribe y las teclas pasaban a
// los atajos del reproductor (la flecha abajo bajaba el volumen). Si el
// desplegable sigue ahí y no se abrió un diálogo, el foco vuelve a la caja.
let menuFromSearch = false
function focusSearchBox() {
  searchBox.value?.querySelector('input')?.focus()
}
watch(
  () => menu.value.open,
  (open) => {
    if (open) return
    const mine = menuFromSearch
    menuFromSearch = false
    if (mine && quickOpen.value && !dialog.value.open) focusSearchBox()
  }
)
// y al cerrarse un diálogo que se abrió desde ahí (Nueva lista…, Renombrar…)
watch(
  () => dialog.value.open,
  async (open) => {
    if (open || !quickOpen.value) return
    await nextTick()
    if (!document.activeElement || document.activeElement === document.body) focusSearchBox()
  }
)
/** «Verlos todos»: se va a la biblioteca con la misma búsqueda puesta. */
function seeAllResults() {
  quickOpen.value = false
  view.value = { kind: 'all' }
}
function onSearchKey(e) {
  if (quickOpen.value && resultsEl.value?.onKey(e)) return
  if (e.key === 'Escape') search.close()
}
// El menu de opciones de un resultado cuelga del cuerpo, fuera de la caja del
// buscador: pulsar en él no es «pulsar fuera», y Escape con el menu abierto
// cierra el menu, no el desplegable (que sigue ahi para hacer otra cosa con
// lo encontrado). Lo mismo con un diálogo abierto desde ese menú (Nueva lista…,
// Renombrar…, la papelera): pulsar «Crear» o Escape no cierra el desplegable.
// Un clic en cualquier otro sitio lo cierra todo.
onClickOutside(searchBox, () => {
  if (!menu.value.open && !dialog.value.open) search.close()
})

// La vista de la lista que se pinta: la elegida en cuanto su trozo ha llegado
// (la tabla va con la app; las otras son islas). Hasta entonces sigue la de
// antes, sin un fotograma con la lista en blanco; al arrancar con otra, nada
// hasta que llega, que es mientras llegan las canciones.
const shownLayout = ref(
  layout.value === 'table' || islands.listViews[layout.value]?.component.value ? layout.value : null
)
watch(
  layout,
  async (v) => {
    const one = islands.listViews[v]
    if (one && !one.component.value && !(await loaded(one))) return
    if (layout.value === v) shownLayout.value = v
  },
  { immediate: true }
)

// Sin `deep`: solo interesa cuando cambia la LISTA (otra búsqueda, otra vista,
// otra agrupación), que es lo que altera el alto del scroll. Vigilarla en
// profundidad obligaba a recorrer las mil canciones y todos sus campos cada
// vez que se tocaba una sola —poner una estrella, por ejemplo— para acabar
// midiendo un scroll que no había cambiado.
watch([songs, shownLayout, groupBy, view], () => {
  recheckScroll()
  recheckVisible()
})
watch(playingId, recheckVisible)

/** Salir de DanPlay del todo, que con la bandeja ya no es cerrar la ventana. */
async function quit() {
  viewMenu.value = false
  await tauriApp.quit()
}
useHotkeys({ 'ctrl+q': quit, f11: () => windowShape.toggleFullscreen() }, { global: true })

function toggleAdvanced() {
  advanced.value = !advanced.value
  quickOpen.value = false
}
function goTo(v) {
  if (v.kind === 'about' && v.tab === 'news') markNewsSeen()
  view.value = v
  viewMenu.value = false
}
function goToSettings() {
  view.value = { kind: 'settings' }
  detailsOpen.value = false
}

let stopFocusRelease = null
function blockContextMenu(e) {
  e.preventDefault()
}
function onWindowKey(e) {
  // Escape cancela un arrastre o cierra la ficha en ventana; solo si no había
  // nada de eso suelta la selección
  if (e.key === 'Escape' && (drag.song || detailModal.value)) {
    if (drag.song) cancelDrag()
    if (detailModal.value) detailModal.value = false
    return
  }
  onSelectionKey(e)
}

onMounted(async () => {
  // El WebView trae su propio menú de clic derecho (recargar, inspeccionar).
  // En una app de escritorio no pinta nada: se bloquea y cada sitio pone el
  // suyo con las opciones que tengan sentido ahí.
  window.addEventListener('contextmenu', blockContextMenu)
  window.addEventListener('keydown', onWindowKey)
  // que tras pulsar un botón con el ratón el espacio siga pausando la música
  stopFocusRelease = releaseFocusAfterPointer(window)
  prefs.applyAll()

  // El núcleo puede tardar un segundo en levantarse, y arrancar la app
  // abriendo una canción desde el explorador es justo cuando más tarda:
  // todo pasa a la vez. Si se carga antes de que conteste, la biblioteca
  // sale vacía —«Nada por aquí»— y ahí se quedaba, porque nadie escuchaba
  // este aviso. Rust ya lo mandaba desde el principio.
  //
  // Se escucha ANTES de la primera carga: si el núcleo aún no contesta, esa
  // carga falla, y antes el fallo cortaba el arranque sin llegar a escuchar
  // nada. La app se quedaba vacía para siempre.
  stopCoreWatch = await core.onStatus((e) => {
    if (e?.ready && !coreWasReady) {
      refreshAll()
      termsAtStart()
    }
    coreWasReady = !!e?.ready
  })

  // Lo que llega de fuera, escuchado desde ya y todo a la vez. Iban en fila
  // (cinco esperas) y detrás de la lista: un .danpista abierto al lanzar la
  // app esperaba a que llegara la biblioteca. Uno que no se pueda escuchar
  // no deja sin los demás ni sin la lista.
  //
  // Abrir una canción desde el explorador la mete en la lista del
  // reproductor. Si esa lista está delante, tiene que aparecer sola: se
  // cargaba al entrar y se quedaba quieta mientras iban llegando canciones.
  // Una pista de una secuencia se abre entera. Un .danpista: los de antes de
  // montarse la ventana (la app estaba cerrada) y los que lleguen después. Y
  // cualquier cambio en el núcleo —lo haga quien lo haga— se refleja aquí sin
  // salir y volver a entrar: Rust avisa, esta ventana escucha.
  const opened = new Set()
  const openOnce = (file) => {
    if (!file || opened.has(file)) return
    opened.add(file)
    openBundle(file).finally(() => opened.delete(file))
  }
  const orNothing = (p) => p.catch(() => null)
  ;[stopExternalWatch, stopSequenceWatch, stopBundleWatch, stopChangeWatch] = await Promise.all([
    orNothing(
      api.onExternal(() => {
        if (view.value.kind === 'player') load(true)
      })
    ),
    orNothing(
      api.onSequence((folder) => {
        if (folder) openSequence(folder)
      })
    ),
    orNothing(
      api.onBundle(async (file) => {
        await api.takeOpenedBundles().catch(() => [])
        openOnce(file)
      })
    ),
    orNothing(core.onChanged(onCoreChanged))
  ])
  // (ya escuchando, para que no se pierda uno que llegue entre medias)
  api
    .takeOpenedBundles()
    .catch(() => [])
    .then((files) => {
      for (const file of files || []) openOnce(file)
    })

  try {
    // a la vez todo lo que no depende de otra cosa: la lista solo espera al
    // estado (`useLibrary.start`), y los repertorios, a nada
    await Promise.all([library.start(), playlistActions.load()])
  } catch {
    /* el núcleo aún no contesta: el aviso de arriba lo carga todo al llegar */
  }
  // Ya se ve la lista: en los ratos libres, lo que probablemente viene
  // (la ficha, en cuanto se elija una; la barra de la selección; el
  // desplegable del buscador). Lo demás, al pasar por su botón.
  preloadWhenIdle([islands.details, islands.selectionBar, islands.searchResults])
  offerToBeDefault()
  warnAboutSound()
  // La salida de audio y el reparto que se dejaron elegidos, desde ya. Solo
  // los ponía el modo estudio al abrirse: con una interfaz elegida, cada
  // arranque sonaba por la del sistema, y al abrir el estudio la salida se
  // reabría a mitad de canción. (`useRouting` los manda al motor la primera
  // vez que alguien lo usa; aquí, aparte, para no cargarlo con la lista.)
  if (api.inTauri) {
    import('./composables/useRouting.js').then((m) => m.useRouting()).catch(() => {})
  }
  termsAtStart()
  // la primera vez no hay nada que contar; tras actualizar, se avisa una vez
  if (!newsSeen.value) markNewsSeen()
  else if (unreadNews.value) {
    notify(
      `DanPlay se actualizó a la versión ${appVersion}. ` +
        'Lo nuevo, en «Acerca de DanPlay» → Novedades.',
      'ok',
      12
    )
  }

  menus.loadShareTargets()
  // y si había una descarga en marcha (un reinicio de la ventana), que se vea
  downloads.refresh()
})

/** La clave de «ya lo pregunté». Una vez en la vida, no en cada arranque. */
const ASKED_DEFAULT = 'danplay.default-player-asked'

/**
 * En Linux el motor suena por ALSA, y sin el puente al servidor de sonido
 * (el paquete `pipewire-alsa`) todo «suena» sin error y no se oye nada: pasó
 * con un sistema recién instalado. Rust ya ofrece instalarlo al arrancar; si
 * no se instaló, la ventana lo dice, con lo que hay que poner.
 */
async function warnAboutSound() {
  // sin saberlo (la orden falla) no se asusta a nadie
  const bridge = await tauriApp.soundBridge().catch(() => null)
  if (!bridge?.server || bridge.pcm) return
  const what =
    bridge.server === 'pipewire'
      ? 'el paquete «pipewire-alsa» (sudo apt install pipewire-alsa)'
      : 'el complemento de ALSA para PulseAudio (sudo apt install libasound2-plugins)'
  notify(
    `Puede que DanPlay no se oiga: a este sistema le falta ${what}. Instálalo y vuelve a darle a play.`,
    'info',
    90
  )
}
/**
 * La primera vez, ofrece abrir las canciones con DanPlay.
 *
 * Aquí y no en el instalador porque en Linux el reproductor predeterminado es
 * un ajuste TUYO (vive en `~/.config/mimeapps.list`): un paquete que se
 * instala como root no puede ponerlo, y si lo pusiera estaría decidiendo por
 * ti. Se pregunta una sola vez; quien diga que no lo tiene en Ajustes.
 */
async function offerToBeDefault() {
  try {
    if (localStorage.getItem(ASKED_DEFAULT)) return
  } catch {
    return // sin almacenamiento no hay forma de recordar el «no», así que ni se pregunta
  }
  const state = await tauriApp.defaultPlayer()
  if (!state?.supported || state.is_default) return
  try {
    localStorage.setItem(ASKED_DEFAULT, '1')
  } catch {
    return
  }
  const yes = await ask({
    title: '¿Abrir las canciones con DanPlay?',
    message: state.direct
      ? 'Al abrir una canción desde el explorador de archivos sonará aquí. Puedes cambiarlo cuando quieras en Ajustes.'
      : 'DanPlay quedará en «Abrir con». Windows pide que el último clic lo des tú, así que se abrirá su ventana de Ajustes.',
    okLabel: 'Sí, que las abra'
  })
  if (!yes) return
  try {
    const now = await tauriApp.makeDefaultPlayer()
    if (now?.is_default) notify('Ya se abren con DanPlay')
    else if (now?.note) notify(now.note)
  } catch (e) {
    notify(errorMessage(e))
  }
}

// si la app se va con algo en la mano, que no queden escuchas sueltas
onUnmounted(() => {
  disconnectChat()
  stopCoreWatch?.()
  stopExternalWatch?.()
  stopSequenceWatch?.()
  stopBundleWatch?.()
  stopChangeWatch?.()
  clearTimeout(changeTimer)
  cancelDrag()
  window.removeEventListener('contextmenu', blockContextMenu)
  window.removeEventListener('keydown', onWindowKey)
  stopFocusRelease?.()
})

/**
 * Una canción cambió: se refresca en la lista, en la ficha y en la cola.
 *
 * La ficha solo si es la suya. Las respuestas llegan cuando llegan: «Buscar
 * letra» de A con B ya elegida devolvía la ficha a A, y poner estrellas en
 * una fila cambiaba la ficha a esa fila sin haberla elegido.
 */
function onUpdated(song) {
  if (!song) return
  selection.patchDetail(song)
  library.patchSong(song)
  player.patchItem(song)
  // el desplegable del buscador tiene sus propias copias: sin esto, tras
  // marcar una favorita desde ahí su menú seguiría diciendo «Marcar como favorito».
  // Se parchea EN SITIO: con un array nuevo, SearchResults cree que es otra
  // búsqueda y vuelve a resaltar la primera fila.
  const hit = quick.value.find((c) => c.id === song.id)
  if (hit) Object.assign(hit, song)
}
</script>

<template>
  <div class="app" :class="{ pocketed: !!pocket }">
    <header class="topbar">
      <button
        v-if="isCompact"
        type="button"
        class="icon-btn nav-toggle"
        title="Menú"
        @click="navOpen = true"
      >
        <Icon n="viewList" :t="17" />
      </button>
      <div class="brand"><span class="brand-dot"></span> <span>DANPLAY</span></div>
      <div ref="searchBox" v-preload="islands.searchResults" class="search-box">
        <TextField
          v-model="query"
          icon="search"
          width="100%"
          placeholder="Buscar…  artista:barak  tono:Bb  bpm>100  duracion>300"
          aria-label="Buscar en la biblioteca"
          role="combobox"
          aria-autocomplete="list"
          :aria-expanded="quickOpen && !advanced"
          :aria-controls="quickOpen && !advanced ? resultsEl?.listId : undefined"
          :aria-activedescendant="quickOpen && !advanced ? resultsEl?.activeId : undefined"
          @keydown="onSearchKey"
        >
          <template #actions>
            <button
              v-preload="islands.searchPanel"
              class="field-btn search-more"
              :class="{ on: advanced }"
              type="button"
              tabindex="-1"
              title="Búsqueda avanzada: filtros y orden"
              @click.prevent="toggleAdvanced"
            >
              <Icon n="viewOptions" :t="15" />
            </button>
          </template>
        </TextField>

        <transition name="dropdown">
          <SearchPanel
            v-if="advanced && SearchPanel"
            v-model:query="query"
            v-model:only-favorites="onlyFavorites"
            v-model:min-stars="minStars"
            :facets="facets"
            :sort="sort"
            :desc="sortDesc"
            @sort="applySort"
            @close="advanced = false"
          />
        </transition>

        <transition name="dropdown">
          <SearchResults
            v-if="quickOpen && !advanced && SearchResults"
            ref="resultsEl"
            :songs="quick"
            :loading="quickLoading"
            :query="query"
            @pick="pickResult"
            @play="playResult"
            @menu="searchMenu"
            @group-menu="searchGroupMenu"
            @add-to-list="searchAddToList"
            @see-all="seeAllResults"
            @close="quickOpen = false"
          />
        </transition>
      </div>

      <!-- Estos mandos son de la LISTA: en las páginas (ajustes, asistente,
           descargas…) no pintan nada, ni el conmutador ni «Vista» ni «Transformar» -->
      <div v-if="!isPage" class="view-switch" role="group" aria-label="Cómo se ve la lista">
        <button
          v-for="v in VIEWS"
          :key="v"
          v-preload="islands.listViews[v]"
          type="button"
          :class="{ on: layout === v }"
          :title="VIEW_NAMES[v]"
          :aria-pressed="layout === v"
          @click="layout = v"
        >
          <Icon :n="VIEW_ICONS[v]" :t="15" />
        </button>
      </div>

      <button
        v-if="!isPage"
        v-preload="islands.transform"
        type="button"
        class="btn mini tidy-open"
        style="gap: 6px"
        title="Transformar: cada canción en su sitio y con su nombre, una a una"
        @click="openTransform"
      >
        <Icon n="sparkles" :t="14" /> <span class="btn-label">Transformar</span>
      </button>

      <div v-if="!isPage" ref="viewBox" style="position: relative">
        <button
          type="button"
          class="btn mini"
          style="gap: 6px"
          :aria-expanded="viewMenu"
          @click="viewMenu = !viewMenu"
        >
          <Icon n="viewOptions" :t="14" /> <span class="btn-label">Vista</span>
        </button>
        <transition name="dropdown">
          <div v-if="viewMenu" class="card view-menu">
            <!-- separado en dos: lo que cambia la LISTA que estás viendo y lo
                 que cambia la APP entera. Estaba todo revuelto y había que
                 leérselo entero para dar con lo que buscabas. -->
            <div class="menu-block">
              <div class="menu-head">Esta lista</div>
              <!-- En estrecho el conmutador de la barra no cabe y se esconde;
                   el css ya lo decía, pero aquí no había forma de elegir. -->
              <SelectField
                v-model="layout"
                label="Cómo se ve"
                :options="VIEWS.map((v) => ({ v, n: VIEW_NAMES[v] }))"
              />
              <SelectField
                v-model="groupBy"
                label="Agrupar"
                :options="GROUPINGS.map((a) => ({ v: a.v, n: a.n }))"
              />
              <!-- la densidad solo la usan la tabla y las filas: las fichas y la
                   cuadrícula tienen su propio tamaño -->
              <SelectField
                v-if="layout === 'table' || layout === 'rows'"
                v-model="density"
                label="Densidad de las filas"
                :options="Object.entries(DENSITIES).map(([k, d]) => ({ v: k, n: d.name }))"
              />
              <SliderField
                v-if="layout === 'grid'"
                v-model="cardSize"
                :min="110"
                :max="280"
                :step="10"
                label="Tamaño de ficha"
                :value-text="cardSize + ' px'"
              />
              <ToggleField
                v-model="showDetails"
                title="Panel de detalle"
                hint="La columna con la letra y los acordes"
              />
            </div>

            <div class="menu-block">
              <div class="menu-head">La app</div>
              <SelectField
                v-model="theme"
                label="Tema"
                :options="
                  Object.entries(allThemes()).map(([k, t]) => ({
                    v: k,
                    n: t.name,
                    note: KIND_LABEL[t.kind] || t.kind,
                    color: t.v.accent
                  }))
                "
              />
              <SelectField
                v-model="appSize"
                label="Tamaño de la app"
                :options="
                  Object.entries(SIZES).map(([k, s]) => ({ v: k, n: s.name, note: s.note }))
                "
              />
              <SelectField
                :model-value="windowShape.shape.value"
                label="Forma de la ventana"
                :options="
                  SHAPES.filter((s) => inTauri || !s.only).map((s) => ({
                    v: s.v,
                    n: s.n,
                    note: s.note
                  }))
                "
                @update:model-value="(v) => windowShape.setShape(v)"
              />
              <ToggleField
                v-if="inTauri"
                :model-value="windowShape.onTop.value"
                title="Siempre encima"
                hint="Por delante de las demás ventanas, en cualquier forma"
                @update:model-value="windowShape.toggleOnTop()"
              />
              <button class="btn mini mini-open" title="Salir de DanPlay (Ctrl+Q)" @click="quit">
                <Icon n="close" :t="14" /> Salir de DanPlay
              </button>
            </div>
          </div>
        </transition>
      </div>
      <span v-if="stats" class="syntax-hint">{{ stats.total }} temas</span>
    </header>

    <div class="main">
      <Sidebar
        v-if="!isCompact"
        :view="view"
        :playlists="playlists"
        :stats="stats"
        :inbox-count="waiting"
        :download="downloads.state"
        :now-playing="nowPlaying"
        :news-badge="unreadNews"
        @go="goTo"
        @open-sequence="openSequence()"
        @open-bundle="openBundle()"
        @new-playlist="playlistActions.create()"
        @playlist-menu="playlistMenu"
      />

      <Drawer v-else :open="navOpen" side="left" title="DanPlay" @close="navOpen = false">
        <Sidebar
          :view="view"
          :playlists="playlists"
          :stats="stats"
          :inbox-count="waiting"
          :download="downloads.state"
          :now-playing="nowPlaying"
          :news-badge="unreadNews"
          @go="goTo"
          @open-sequence="openSequence()"
          @open-bundle="openBundle()"
          @new-playlist="playlistActions.create()"
          @playlist-menu="playlistMenu"
        />
      </Drawer>

      <main ref="centerEl" class="center">
        <WelcomePage
          v-if="showWelcome && WelcomePage"
          :missing="missingFolders"
          :empty="configured"
          @ready="refreshAll"
        />

        <!-- Las páginas: se cargan al abrirlas, y el asistente se queda vivo
             al salir (lo que tenías escrito, por dónde ibas del hilo). El
             RouterView no se quita nunca: con él se iría lo que guarda
             <KeepAlive> -->
        <RouterView v-slot="{ Component, route }">
          <KeepAlive include="ChatPage">
            <component
              :is="Component"
              v-if="!showWelcome && isPage && Component && route.name === view.kind"
              v-bind="pageBindings"
            />
          </KeepAlive>
        </RouterView>

        <template v-if="!showWelcome && !isPage">
          <div class="filters">
            <strong style="font-size: 13px">{{ title }}</strong>
            <span class="chip" :title="loadingMore ? `llevan ${songs.length}` : undefined">{{
              listCount || songs.length
            }}</span>
            <span v-if="loadingMore" class="sort-hint">cargando el resto…</span>
            <button
              v-if="groupBy && view.kind !== 'artists'"
              type="button"
              class="chip x"
              title="Dejar de agrupar"
              :aria-label="
                'Dejar de agrupar (' + GROUPINGS.find((a) => a.v === groupBy)?.n.toLowerCase() + ')'
              "
              @click="groupBy = ''"
            >
              {{ GROUPINGS.find((a) => a.v === groupBy)?.n }} ×
            </button>
            <button
              v-if="query"
              type="button"
              class="chip x"
              title="Quitar la búsqueda"
              :aria-label="'Quitar la búsqueda «' + query + '»'"
              @click="query = ''"
            >
              «{{ query }}» ×
            </button>
            <span v-if="shuffle" class="chip on">aleatorio</span>
            <span v-if="repeat !== 'list'" class="chip on">{{ REPEAT_NAMES[repeat] }}</span>
            <!-- que se sepa que en un repertorio el orden se cambia a mano -->
            <span v-if="sortable && songs.length > 1" class="sort-hint">
              arrastra una canción para cambiar el orden
            </span>
            <!-- el modo con casillas, para elegir varias sin teclado. Va a la
                 derecha; lo que sigue (Guardar, el indicador de carga) a su lado -->
            <button
              v-if="songs.length || selectMode"
              ref="selectToggle"
              v-preload="islands.selectionBar"
              type="button"
              class="btn mini select-toggle"
              :class="{ on: selectMode }"
              :aria-pressed="selectMode"
              aria-label="Seleccionar"
              title="Seleccionar varias canciones con casillas"
              @click="toggleSelectMode"
            >
              <Icon n="check" :t="13" /> <span class="btn-label">Seleccionar</span>
            </button>
            <template v-if="view.kind === 'player' && songs.length">
              <button class="btn mini" @click="savePlayerList">
                <Icon n="save" :t="13" /> Guardar
              </button>
              <button
                class="btn mini"
                title="Borrar el historial del reproductor"
                @click="clearPlayerList"
              >
                <Icon n="broom" :t="13" /> Limpiar
              </button>
            </template>
            <Loading
              v-if="loading"
              text=""
              inline
              :style="songs.length || selectMode ? undefined : 'margin-left: auto'"
            />
          </div>

          <SelectionBar
            v-if="showSelectionBar && SelectionBar"
            :count="chosenSongs.length"
            :all-selected="allSelected"
            :playlist="view.kind === 'playlist' ? view.name || 'la lista' : ''"
            :telegram="menus.shareTargets.value.telegram"
            :all-favorite="chosenAllFavorite"
            :loading="loadingMore"
            :library="view.kind !== 'player'"
            @select-all="selectAllSongs({ toggle: false })"
            @select-none="selection.selectNone()"
            @add-to-list="(ev) => menus.addToList(ev, chosenSongs)"
            @favorites="menus.favorites(chosenSongs)"
            @telegram="menus.sendTelegram(chosenSongs)"
            @remove-from-list="menus.removeFromView(chosenSongs)"
            @trash="menus.trash(chosenSongs)"
            @more="(ev) => menus.groupMenu(ev, chosenSongs)"
            @done="finishSelecting"
          />

          <GroupedSongs
            v-if="effectiveGroupBy && shownLayout"
            :songs="songs"
            :by="effectiveGroupBy"
            :groups="grouped"
            :layout="shownLayout"
            :sort="sort"
            :desc="sortDesc"
            :selected="selected"
            :selected-ids="selectedIds"
            :select-mode="selectMode"
            :playing="playingId"
            :size="cardSize"
            :jump-to="jumpToSong"
            @sort-by="sortBy"
            @select="select"
            @select-all="selectAllSongs"
            @remove="removeChosen"
            @clear-selection="finishSelecting"
            @play="play"
            @context="songMenu"
            @set-stars="setStars"
            @toggle-favorite="toggleFavorite"
          />
          <SongRows
            v-else-if="shownLayout === 'rows'"
            :songs="songs"
            :sortable="sortable"
            :selected="selected"
            :selected-ids="selectedIds"
            :select-mode="selectMode"
            :playing="playingId"
            :jump-to="jumpToSong"
            @select="select"
            @select-all="selectAllSongs"
            @remove="removeChosen"
            @clear-selection="finishSelecting"
            @play="play"
            @set-stars="setStars"
            @toggle-favorite="toggleFavorite"
            @context="songMenu"
          />

          <SongCards
            v-else-if="shownLayout === 'cards'"
            :songs="songs"
            :sortable="sortable"
            :selected="selected"
            :selected-ids="selectedIds"
            :select-mode="selectMode"
            :playing="playingId"
            :jump-to="jumpToSong"
            @select="select"
            @select-all="selectAllSongs"
            @remove="removeChosen"
            @clear-selection="finishSelecting"
            @play="play"
            @set-stars="setStars"
            @toggle-favorite="toggleFavorite"
            @context="songMenu"
          />

          <SongGrid
            v-else-if="shownLayout === 'grid'"
            :songs="songs"
            :sortable="sortable"
            :selected="selected"
            :selected-ids="selectedIds"
            :select-mode="selectMode"
            :playing="playingId"
            :size="cardSize"
            :jump-to="jumpToSong"
            @select="select"
            @select-all="selectAllSongs"
            @remove="removeChosen"
            @clear-selection="finishSelecting"
            @play="play"
            @context="songMenu"
          />
          <SongTable
            v-else-if="shownLayout === 'table'"
            :songs="songs"
            :sortable="sortable"
            :selected="selected"
            :selected-ids="selectedIds"
            :select-mode="selectMode"
            :playing="playingId"
            :sort="sortable ? '' : sort"
            :desc="sortDesc"
            :jump-to="jumpToSong"
            @select="select"
            @select-all="selectAllSongs"
            @remove="removeChosen"
            @clear-selection="finishSelecting"
            @play="play"
            @context="songMenu"
            @set-stars="setStars"
            @toggle-favorite="toggleFavorite"
            @sort-by="sortBy"
          />
        </template>

        <transition name="pop">
          <button
            v-if="canJumpToPlaying"
            class="jump-fab"
            title="Ir a la canción que suena"
            @click="goToOrigin"
          >
            <Icon n="note" :t="17" />
          </button>
        </transition>
      </main>

      <template v-if="detailsVisible && !isCompact">
        <DetailsPanel
          v-if="DetailsPanel"
          :song="detail"
          :ai-ready="!!status?.ai"
          @updated="onUpdated"
          @toggle-blur="toggleBlur"
          @go-settings="view = { kind: 'settings' }"
        />
        <DetailsEmpty v-else />
      </template>

      <Teleport to="body">
        <transition name="fade">
          <div
            v-if="detailModal"
            class="modal-back"
            role="presentation"
            @mousedown.self="detailModal = false"
          >
            <div
              ref="detailModalEl"
              class="modal details-modal"
              role="dialog"
              aria-modal="true"
              aria-label="Ficha de la canción"
            >
              <button
                type="button"
                class="btn mini details-modal-close"
                title="Cerrar"
                @click="detailModal = false"
              >
                <Icon n="close" :t="14" />
              </button>
              <DetailsPanel
                v-if="DetailsPanel"
                :song="detail"
                :ai-ready="!!status?.ai"
                @updated="onUpdated"
                @toggle-blur="toggleBlur"
                @go-settings="((detailModal = false), goToSettings())"
              />
              <DetailsEmpty v-else />
            </div>
          </div>
        </transition>
      </Teleport>

      <Drawer
        v-if="isCompact"
        :open="detailsOpen && detailsVisible"
        side="right"
        title="Ficha"
        width="min(400px, 92vw)"
        @close="detailsOpen = false"
      >
        <DetailsPanel
          v-if="DetailsPanel"
          :song="detail"
          :ai-ready="!!status?.ai"
          @updated="onUpdated"
          @toggle-blur="toggleBlur"
          @go-settings="goToSettings"
        />
        <DetailsEmpty v-else />
      </Drawer>
    </div>

    <transition-group name="toast" tag="div" class="toasts" role="status" aria-live="polite">
      <div
        v-for="a in notices"
        :key="a.id"
        class="toast"
        :class="a.kind === 'ok' ? 'hint-ok' : 'hint-amber'"
      >
        <Icon :n="a.kind === 'ok' ? 'check' : 'warning'" :t="15" />
        <span>{{ a.message }}</span>
        <button class="close" title="Cerrar el aviso" @click="dismiss(a.id)">
          <Icon n="close" :t="13" />
        </button>
      </div>
    </transition-group>

    <teleport to="body">
      <!-- con varias en la mano: una pila detrás y cuántas son (drag.css) -->
      <div
        v-if="drag.song"
        class="drag-ghost"
        :class="{ many: drag.songs.length > 1 }"
        :style="{ left: drag.x + 'px', top: drag.y + 'px' }"
      >
        <CoverArt
          :id="drag.song.id"
          :blur="!!drag.song.blur"
          class="ghost-art"
          :icon-size="13"
          :size="96"
          :alt="drag.song.title || drag.song.file"
        />
        <span class="ghost-name">{{ drag.song.title || drag.song.file }}</span>
        <span v-if="drag.songs.length > 1" class="ghost-count">{{ drag.songs.length }}</span>
      </div>
    </teleport>

    <TransformPanel
      v-if="TransformPanel"
      :open="tidyOpen"
      @close="tidyOpen = false"
      @changed="refreshAll"
    />

    <!-- el estudio sube por encima de la lista, sin recolocar nada detrás -->
    <transition name="study">
      <StudyBar
        v-if="studyActive && StudyBar"
        v-show="studyOpen"
        :visible="studyOpen"
        @hide="studyOpen = false"
        @exit="exitStudy"
      />
    </transition>
    <Player
      :study="studyOpen"
      :study-active="studyActive"
      @go-to-origin="goToOrigin"
      @play-selected="playSelected"
      @toggle-study="toggleStudy"
    />

    <!-- tan pequeña que no cabe la biblioteca: solo el reproductor -->
    <CompactPlayer
      v-if="pocket && CompactPlayer"
      :variant="pocket"
      :roomy="width >= 560"
      @play-selected="playSelected"
    />

    <ContextMenu
      :open="menu.open"
      :x="menu.x"
      :y="menu.y"
      :items="menu.items"
      :title="menu.title"
      :keyboard="menu.keyboard"
      @close="closeMenu"
    />

    <TermsModal v-if="TermsModal" />
    <ModalDialog v-bind="dialog" @ok="dialogOk" @cancel="dialogCancel" />
  </div>
</template>
