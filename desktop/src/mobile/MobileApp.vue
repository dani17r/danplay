<script setup>
/**
 * La app del celular.
 *
 * Tiene su propio armazón, hecho para una pantalla estrecha y para los
 * dedos: una cabecera con el menú de lado (☰), la lista de canciones táctil
 * (MobileSongs), el reproductor del celular (MobilePlayer) y los ajustes. Lo
 * demás es lo mismo que en la PC: el modo estudio (StudyBar), la ficha con
 * la letra y los acordes (DetailsPanel), los menús y los diálogos; sus
 * retoques para el teléfono están en `styles/mobile.css`, que solo carga esta
 * app.
 *
 * Las pistas que se trajeron de la PC son la biblioteca. No hay nada de
 * organizar, descargar, separar, renombrar ni del asistente: eso es de la PC.
 * Sí hay listas (el repertorio del domingo) y favoritas.
 */
import { ref, shallowRef, computed, watch, nextTick, onMounted, onUnmounted } from 'vue'
import { api, errorMessage } from '../api.js'
import { usePlayback } from '../composables/usePlayback.js'
import { useClick } from '../composables/useClick.js'
import { useNotices, notify } from '../composables/useNotices.js'
import { useDialog, ask } from '../composables/useDialog.js'
import { useContextMenu, closeMenu, openMenu } from '../composables/useContextMenu.js'
import { usePreferences } from '../composables/usePreferences.js'
import { formatMinutes } from '../utils/format.js'
import { importBundles, importUri, importing } from './importer.js'
import { tapPlays, compactList, keepAwake, sortBy } from './prefs.js'
import { SORTS, sortSongs, sortLabel } from './sorting.js'
import { useMediaSession } from './mediaSession.js'
import Drawer from '../components/ui/Drawer.vue'
import DetailsPanel from '../components/DetailsPanel.vue'
import StudyBar from '../components/StudyBar.vue'
import Icon from '../components/Icon.vue'
import TextField from '../components/ui/TextField.vue'
import ContextMenu from '../components/ui/ContextMenu.vue'
import ModalDialog from '../components/ui/ModalDialog.vue'
import EmptyState from '../components/ui/EmptyState.vue'
import Loading from '../components/ui/Loading.vue'
import MobileSongs from './MobileSongs.vue'
import MobilePlayer from './MobilePlayer.vue'
import MobileMenu from './MobileMenu.vue'
import MobileFolders from './MobileFolders.vue'
import { hasMusicPermission, askMusicPermission, scanPhone } from './phoneMusic.js'
import MobileSettings from './MobileSettings.vue'
import MobileAbout from './MobileAbout.vue'

const player = usePlayback()
// el clic sigue a cada canción aunque el estudio esté cerrado (como en la PC)
useClick()
// los mandos de la bandeja de Android y de la pantalla de bloqueo
useMediaSession()
const { notices, dismiss } = useNotices()
const { dialog, dialogOk, dialogCancel } = useDialog()
const { menu } = useContextMenu()
const prefs = usePreferences()

/** Lo que se ve: las pistas, las favoritas, una lista o la música del teléfono. */
const view = ref(
  /** @type {{kind: 'all'|'favorites'|'list'|'phone', id?: number, name?: string}} */ ({
    kind: 'all'
  })
)
// sin reactividad por dentro: con la música del teléfono son miles de
// canciones, y ordenarlas a través de miles de proxies era lo más lento de
// abrir la vista. Todo lo que la cambia pone una lista nueva.
const songs = shallowRef(/** @type {any[]} */ ([]))
/** La música del teléfono entera, ya traída: la búsqueda filtra aquí. */
const phoneAll = shallowRef(/** @type {any[] | null} */ (null))
const lists = ref(/** @type {any[]} */ ([]))
const total = ref(0)
const favorites = ref(0)
/** La música del teléfono: cuántas hay, si falta el permiso, y las carpetas. */
const phoneTotal = ref(0)
const needPermission = ref(false)
const foldersOpen = ref(false)
const query = ref('')
const searchOpen = ref(false)
const loading = ref(false)
const selectedId = ref(/** @type {number|null} */ (null))
const editing = ref(false)

const menuOpen = ref(false)
const settingsOpen = ref(false)
const aboutOpen = ref(false)
// el estudio puesto (montado) y si se ve: ocultarlo no toca lo que suena
const studyActive = ref(false)
const studyOpen = ref(false)
function toggleStudy() {
  if (!studyActive.value) {
    studyActive.value = true
    studyOpen.value = true
  } else studyOpen.value = !studyOpen.value
}
const fullOpen = ref(false)
const detailsOpen = ref(false)
const detail = ref(/** @type {any} */ (null))

const playingId = computed(() => player.track.value?.id ?? null)
const playingSong = computed(
  () => songs.value.find((s) => s.id === playingId.value) || player.track.value
)

// ------------------------------------------------------------- el orden
/** Una lista lleva el orden que se le dio a mano; lo demás, el elegido. */
const sortable = computed(() => view.value.kind !== 'list')
/** El orden que vale aquí: la música del teléfono no trae tono ni tempo. */
const sortNow = computed(() => {
  const s = SORTS.find((x) => x.id === sortBy.value)
  return !s || (view.value.kind === 'phone' && s.phone === false) ? 'title' : s.id
})
/** Las canciones como se ven (y como van a la cola). */
const listed = computed(() =>
  sortable.value ? sortSongs(songs.value, sortNow.value) : songs.value
)
function sortMenu(ev) {
  openMenu(
    ev,
    SORTS.filter((x) => view.value.kind !== 'phone' || x.phone !== false).map((x) => ({
      label: x.label,
      icon: x.id === sortNow.value ? 'check' : undefined,
      action: () => (sortBy.value = x.id)
    })),
    'Ordenar por'
  )
}
const currentList = computed(() =>
  view.value.kind === 'list' ? lists.value.find((l) => l.id === view.value.id) : null
)
const title = computed(() =>
  view.value.kind === 'favorites'
    ? 'Favoritas'
    : view.value.kind === 'list'
      ? currentList.value?.name || view.value.name || 'Lista'
      : view.value.kind === 'phone'
        ? 'Música del teléfono'
        : 'Mis pistas'
)
const subtitle = computed(() => {
  const n = songs.value.length
  const what =
    view.value.kind === 'phone'
      ? n === 1
        ? '1 canción'
        : n + ' canciones'
      : n === 1
        ? '1 pista'
        : n + ' pistas'
  if (view.value.kind !== 'list' || !n) return what
  const secs = songs.value.reduce((a, s) => a + (Number(s.duration) || 0), 0)
  return what + ' · ' + formatMinutes(secs)
})
const origin = computed(() => ({
  kind: view.value.kind,
  id: view.value.id ?? null,
  label: title.value
}))

// ------------------------------------------------------------- cargar
const plain = (s) =>
  String(s || '')
    .toLowerCase()
    .normalize('NFD')
    .replace(/\p{Mn}/gu, '')

/** Las que llevan todas las palabras de lo buscado en esos campos. */
function matching(list, fields) {
  const words = plain(query.value).split(/\s+/).filter(Boolean)
  if (!words.length) return list
  return list.filter((s) => {
    const hay = plain(fields.map((f) => s[f] || '').join(' '))
    return words.every((w) => hay.includes(w))
  })
}

// cada carga lleva su número: si mientras llegaba se pidió otra (otra tecla,
// otra vista), la vieja no pisa a la nueva
let loadSeq = 0
async function load() {
  const mine = ++loadSeq
  const stale = () => mine !== loadSeq
  loading.value = true
  try {
    if (view.value.kind === 'phone') {
      needPermission.value = !hasMusicPermission()
      if (needPermission.value) {
        songs.value = []
        return
      }
      // la lista entera se trae una vez (son miles: unos MB de JSON); buscar
      // es filtrarla aquí, no volver a pedirla en cada tecla
      if (!phoneAll.value) {
        let r = await api.phoneSongs({})
        // la primera vez: a buscarla
        if (!r.total) {
          await scanPhone()
          r = await api.phoneSongs({})
        }
        if (stale()) return
        phoneAll.value = r.songs || []
      }
      phoneTotal.value = phoneAll.value.length
      songs.value = matching(phoneAll.value, ['title', 'artist', 'album'])
      return
    }
    if (view.value.kind === 'list') {
      const r = await api.playlistSongs(view.value.id)
      if (stale()) return
      songs.value = matching(r.songs || [], ['title', 'artist', 'key'])
    } else {
      const r = await api.search({ q: query.value, limit: '20000' })
      if (stale()) return
      const all = r.songs || []
      if (!query.value) total.value = all.length
      songs.value = view.value.kind === 'favorites' ? all.filter((s) => s.favorite) : all
    }
  } catch (e) {
    if (stale()) return
    notify('No se pudieron leer las pistas: ' + errorMessage(e))
    if (view.value.kind === 'list') go({ kind: 'all' })
  } finally {
    if (!stale()) loading.value = false
  }
}
async function loadLists() {
  try {
    const r = await api.playlists()
    lists.value = r.playlists || []
    favorites.value = r.favorites || 0
  } catch {
    /* sin listas: el menú enseña solo las pistas */
  }
}
async function refresh() {
  await Promise.all([load(), loadLists()])
}
let searchTimer = null
watch(query, () => {
  clearTimeout(searchTimer)
  searchTimer = setTimeout(load, 200)
})

// el menú relee las listas y las favoritas al abrirse: que cuente lo de ahora
watch(menuOpen, (open) => {
  if (open) loadLists()
})

function go(v) {
  menuOpen.value = false
  editing.value = false
  selectedId.value = null
  stopPicking()
  view.value = v
  // otra lista: desde arriba
  document.querySelector('.m-main')?.scrollTo?.(0, 0)
  return load()
}

function toggleSearch() {
  if (searchOpen.value) {
    searchOpen.value = false
    query.value = ''
  } else {
    searchOpen.value = true
    nextTick(() => document.querySelector('.m-search input')?.focus())
  }
}

async function importTracks() {
  menuOpen.value = false
  // con una en marcha no se pide otra: ya dice que está importando
  if (importing.value) return
  if (await importBundles()) await refresh()
}

// ----------------------------------------------------------- canciones
/**
 * Lo que va a la cola con esa canción: la lista que se ve; en la música del
 * teléfono, las de su carpeta (como al abrir un archivo en la PC: siguen las
 * de al lado).
 */
async function queueFor(song) {
  if (view.value.kind !== 'phone' && !song.phone) return listed.value
  try {
    const r = await api.phoneFolder(song.id)
    if (r?.songs?.length) return r.songs
  } catch {
    /* la lista que se ve */
  }
  return listed.value
}
async function play(song) {
  if (playingId.value === song.id) return player.toggle()
  player.setQueue(await queueFor(song), song.id, origin.value)
}

// ------------------------------------------------- la música del teléfono
async function givePermission() {
  if (await askMusicPermission()) {
    needPermission.value = false
    await scanPhone().catch(() => null)
    phoneAll.value = null
    await load()
  } else {
    notify('Sin el permiso, DanPlay no puede ver la música del teléfono', 'info', 5)
  }
}
async function rescan() {
  loading.value = true
  try {
    const r = await scanPhone()
    notify(`${r?.songs ?? 0} canciones en el teléfono`, 'ok', 3)
  } catch (e) {
    notify('No se pudo mirar la música: ' + errorMessage(e))
  }
  phoneAll.value = null
  await load()
}
async function foldersDone(n) {
  foldersOpen.value = false
  notify(`${n} ${n === 1 ? 'canción' : 'canciones'} en las carpetas elegidas`, 'ok', 3)
  phoneAll.value = null
  await load()
}

function select(song) {
  selectedId.value = selectedId.value === song.id ? null : song.id
}

// ------------------------------------------------------ elegir varias
// Para armar la lista del domingo sin ir canción por canción: se marcan y se
// mandan todas de una vez a una lista, a favoritas o fuera.
const picking = ref(false)
const picked = ref(/** @type {number[]} */ ([]))
const pickedSongs = computed(() => listed.value.filter((s) => picked.value.includes(s.id)))
const allPicked = computed(
  () => listed.value.length > 0 && picked.value.length >= listed.value.length
)
function startPicking(song = null) {
  editing.value = false
  selectedId.value = null
  searchOpen.value = searchOpen.value && !!query.value
  picked.value = song ? [song.id] : []
  picking.value = true
}
function stopPicking() {
  picking.value = false
  picked.value = []
}
function togglePick(song) {
  picked.value = picked.value.includes(song.id)
    ? picked.value.filter((id) => id !== song.id)
    : [...picked.value, song.id]
}
function pickAll() {
  picked.value = allPicked.value ? [] : listed.value.map((s) => s.id)
}
const countOf = (n) => (n === 1 ? '1 canción' : n + ' canciones')

/** A qué lista van las elegidas (o a una nueva). */
function pickedToList(ev) {
  const chosen = pickedSongs.value
  if (!chosen.length) return
  openMenu(
    ev,
    [
      ...lists.value
        .filter((l) => l.id !== currentList.value?.id)
        .map((l) => ({
          label: l.name,
          icon: 'list',
          note: String(l.n ?? ''),
          action: () => addTo(l, chosen).then(stopPicking)
        })),
      { label: 'Nueva lista…', icon: 'plus', action: () => newList(chosen).then(stopPicking) }
    ],
    'Añadir ' + countOf(chosen.length) + ' a'
  )
}
/** Las elegidas, a favoritas (o fuera, si ya lo son todas). */
async function favoritePicked() {
  const chosen = pickedSongs.value
  if (!chosen.length) return
  const on = !chosen.every((s) => s.favorite)
  try {
    for (const s of chosen) {
      if (!!s.favorite === on) continue
      const r = await api.toggleFavorite(s.id, on)
      onUpdated(r && r.id ? r : { ...s, favorite: on })
    }
    notify(countOf(chosen.length) + (on ? ' en favoritas' : ' fuera de favoritas'), 'ok', 3)
  } catch (e) {
    notify('No se pudo marcar: ' + errorMessage(e))
  }
  stopPicking()
  if (view.value.kind === 'favorites') load()
  loadLists()
}
/** Las elegidas, fuera: de la lista que se ve o, en Mis pistas, del teléfono. */
async function removePicked() {
  const chosen = pickedSongs.value
  if (!chosen.length) return
  const l = currentList.value
  if (!l) {
    const ok = await ask({
      kind: 'confirm',
      title: 'Quitar del celular',
      danger: true,
      message:
        'Se borran de este teléfono. En la PC no se tocan: se pueden volver a traer cuando quieras.',
      detail: countOf(chosen.length),
      okLabel: 'Quitar'
    })
    if (!ok) return
  }
  try {
    for (const s of chosen) {
      if (l) await api.removeFromPlaylist(l.id, s.id)
      else {
        if (playingId.value === s.id) await player.stop()
        await api.deleteSong(s.id)
      }
    }
    notify(
      l
        ? countOf(chosen.length) + ` fuera de «${l.name}»`
        : countOf(chosen.length) + ' fuera del celular',
      'ok',
      3
    )
  } catch (e) {
    notify('No se pudo quitar: ' + errorMessage(e))
  }
  stopPicking()
  await refresh()
}

// ------------------------------------------------------------ el estudio
const studyBar = ref(null)
const mobilePlayer = ref(null)
/** Lo oculta como su botón «Ocultar»: lo que suena sigue igual. */
function closeStudy() {
  if (studyBar.value?.hide) studyBar.value.hide()
  else studyOpen.value = false
}
// deslizar la cabecera del estudio hacia abajo lo cierra
let pull = null
function studyDown(e) {
  if (!e.target.closest?.('.study-head') || e.target.closest('button')) return
  pull = { y: e.clientY, t: Date.now(), el: e.currentTarget, dy: 0 }
  pull.el.style.transition = 'none'
  pull.el.setPointerCapture?.(e.pointerId)
}
function studyMove(e) {
  if (!pull) return
  pull.dy = Math.max(0, e.clientY - pull.y)
  pull.el.style.transform = pull.dy ? `translateY(${pull.dy}px)` : ''
}
function studyUp() {
  if (!pull) return
  const { el, dy, t } = pull
  pull = null
  const fast = dy / Math.max(1, Date.now() - t) > 0.6
  el.style.transition = 'transform 0.26s var(--ease-out)'
  if (dy > 110 || (fast && dy > 30)) {
    el.style.transform = 'translateY(100%)'
    closeStudy()
    // oculto se queda montado: al volver a verlo, en su sitio
    setTimeout(() => {
      el.style.transform = ''
      el.style.transition = ''
    }, 300)
  } else {
    el.style.transform = ''
    setTimeout(() => (el.style.transition = ''), 300)
  }
}

/** Abre la canción en el estudio (sonando o no). */
async function study(song) {
  if (playingId.value !== song.id) player.setQueue(await queueFor(song), song.id, origin.value)
  fullOpen.value = false
  studyActive.value = true
  studyOpen.value = true
}

async function lyrics(song) {
  if (!song?.id) return
  try {
    detail.value = await api.song(song.id)
    detailsOpen.value = true
  } catch (e) {
    notify('No se pudo abrir la letra: ' + errorMessage(e))
  }
}

/** Una canción cambió (estrellas, favorito): en la lista y en la ficha. */
function onUpdated(song) {
  if (!song?.id) return
  songs.value = songs.value.map((s) => (s.id === song.id ? { ...s, ...song } : s))
  if (detail.value?.id === song.id) detail.value = { ...detail.value, ...song }
  if (player.track.value?.id === song.id) player.patchItem?.(song)
}

async function toggleFavorite(song) {
  const on = !(songs.value.find((s) => s.id === song.id)?.favorite ?? song.favorite)
  try {
    const r = await api.toggleFavorite(song.id, on)
    onUpdated(r && r.id ? r : { ...song, favorite: on })
    notify(on ? 'En favoritas' : 'Fuera de favoritas', 'ok', 2)
    if (view.value.kind === 'favorites' && !on) load()
    loadLists()
  } catch (e) {
    notify('No se pudo marcar: ' + errorMessage(e))
  }
}

async function remove(song) {
  const ok = await ask({
    kind: 'confirm',
    title: 'Quitar del celular',
    danger: true,
    message: 'La pista se borra de este teléfono. En la PC no se toca: se puede volver a traer.',
    detail: song.title || song.file,
    okLabel: 'Quitar'
  })
  if (!ok) return
  try {
    if (playingId.value === song.id) await player.stop()
    await api.deleteSong(song.id)
    notify('Pista quitada del celular', 'ok')
    if (detail.value?.id === song.id) detailsOpen.value = false
    await refresh()
  } catch (e) {
    notify('No se pudo quitar: ' + errorMessage(e))
  }
}

// --------------------------------------------------------------- listas
/** @param {any | any[] | null} [songToAdd]  una canción, varias o ninguna */
async function newList(songToAdd = null) {
  menuOpen.value = false
  const inside = songToAdd ? [songToAdd].flat() : []
  const name = await ask({
    kind: 'prompt',
    title: 'Nueva lista',
    message:
      inside.length > 1
        ? `Se crea con las ${inside.length} canciones dentro.`
        : inside.length
          ? `Se crea con «${inside[0].title}» dentro.`
          : 'Por ejemplo, la del domingo o la del ensayo.',
    placeholder: 'Domingo 19 de octubre',
    okLabel: 'Crear'
  })
  if (!name) return
  try {
    const made = await api.createPlaylist(name)
    const l = { id: made.id, name: made.name || name }
    if (inside.length) {
      await api.addToPlaylist(
        l.id,
        inside.map((x) => x.id)
      )
    }
    await loadLists()
    notify(
      inside.length > 1
        ? `Lista «${l.name}» creada con ${inside.length} canciones`
        : `Lista «${l.name}» creada`,
      'ok',
      3
    )
    if (!inside.length) go({ kind: 'list', id: l.id, name: l.name })
  } catch (e) {
    notify('No se pudo crear la lista: ' + errorMessage(e))
  }
}

/** @param {any} list @param {any | any[]} song  una canción o varias */
async function addTo(list, song) {
  const several = [song].flat()
  try {
    const r = await api.addToPlaylist(
      list.id,
      several.map((x) => x.id)
    )
    const added = Number(r?.added) || 0
    notify(
      several.length > 1
        ? added
          ? `${countOf(added)} más en «${list.name}»`
          : `Ya estaban en «${list.name}»`
        : added
          ? `Añadida a «${list.name}»`
          : `Ya estaba en «${list.name}»`,
      'ok',
      3
    )
    await loadLists()
  } catch (e) {
    notify('No se pudo añadir: ' + errorMessage(e))
  }
}

async function takeOut(song) {
  const l = currentList.value
  if (!l) return
  try {
    await api.removeFromPlaylist(l.id, song.id)
    songs.value = songs.value.filter((s) => s.id !== song.id)
    await loadLists()
  } catch (e) {
    notify('No se pudo quitar de la lista: ' + errorMessage(e))
  }
}

async function moveSong(from, to) {
  const l = currentList.value
  if (!l || to < 0 || to >= songs.value.length) return
  const next = songs.value.slice()
  const [s] = next.splice(from, 1)
  next.splice(to, 0, s)
  songs.value = next
  try {
    await api.reorderPlaylist(
      l.id,
      next.map((x) => x.id)
    )
  } catch (e) {
    notify('No se pudo ordenar: ' + errorMessage(e))
    load()
  }
}

function playAll(shuffled = false) {
  if (!listed.value.length) return
  const list = listed.value
  const first = shuffled ? list[Math.floor(Math.random() * list.length)] : list[0]
  player.setShuffle(!!shuffled)
  player.setQueue(list, first.id, origin.value)
  fullOpen.value = true
}

async function renameList() {
  const l = currentList.value
  if (!l) return
  const name = await ask({
    kind: 'prompt',
    title: 'Cambiar el nombre',
    value: l.name,
    okLabel: 'Guardar'
  })
  if (!name || name === l.name) return
  try {
    await api.editPlaylist(l.id, { name })
    await loadLists()
  } catch (e) {
    notify('No se pudo cambiar el nombre: ' + errorMessage(e))
  }
}

async function deleteList() {
  const l = currentList.value
  if (!l) return
  const ok = await ask({
    kind: 'confirm',
    title: 'Borrar la lista',
    danger: true,
    message: 'Se borra la lista; las pistas siguen en el celular.',
    detail: l.name,
    okLabel: 'Borrar'
  })
  if (!ok) return
  try {
    await api.deletePlaylist(l.id)
    await loadLists()
    go({ kind: 'all' })
  } catch (e) {
    notify('No se pudo borrar: ' + errorMessage(e))
  }
}

/** El ⋮ de la cabecera de la lista: lo que se puede hacer con lo que se ve. */
function listMenu(ev) {
  const several = { label: 'Elegir varias', icon: 'checkCircle', action: () => startPicking() }
  if (view.value.kind === 'phone') {
    return openMenu(
      ev,
      [
        {
          label: 'Carpetas con música…',
          icon: 'folderOpen',
          action: () => (foldersOpen.value = true)
        },
        { label: 'Buscar música nueva', icon: 'refresh', action: rescan }
      ],
      title.value
    )
  }
  if (view.value.kind !== 'list') {
    return openMenu(
      ev,
      [several, { label: 'Importar pistas', icon: 'download', action: importTracks }],
      title.value
    )
  }
  openMenu(
    ev,
    [
      several,
      { label: 'Cambiar el orden', icon: 'list', action: () => (editing.value = true) },
      { label: 'Cambiar el nombre…', icon: 'pencil', action: renameList },
      { separator: true },
      { label: 'Borrar la lista…', icon: 'trash', danger: true, action: deleteList }
    ],
    currentList.value?.name || 'Lista'
  )
}

function songMenu(ev, song) {
  const sounding = playingId.value === song.id
  const fav = songs.value.find((s) => s.id === song.id)?.favorite ?? song.favorite
  if (song.phone || view.value.kind === 'phone') {
    // una canción del teléfono: sonar y estudiar (las listas y las favoritas
    // son de las pistas traídas)
    return openMenu(
      ev,
      [
        {
          label: sounding && player.state.playing ? 'Pausar' : 'Reproducir',
          icon: sounding && player.state.playing ? 'pause' : 'play',
          action: () => play(song)
        },
        { label: 'Estudiar', icon: 'academic', action: () => study(song) }
      ],
      song.title || song.file
    )
  }
  openMenu(
    ev,
    [
      {
        label: sounding && player.state.playing ? 'Pausar' : 'Reproducir',
        icon: sounding && player.state.playing ? 'pause' : 'play',
        action: () => play(song)
      },
      { label: 'Estudiar', icon: 'academic', action: () => study(song) },
      { label: 'Letra y acordes', icon: 'lyrics', action: () => lyrics(song) },
      {
        label: 'Añadir a una lista',
        icon: 'plus',
        children: [
          ...lists.value.map((l) => ({
            label: l.name,
            icon: 'list',
            note: String(l.n ?? ''),
            action: () => addTo(l, song)
          })),
          { label: 'Nueva lista…', icon: 'plus', action: () => newList(song) }
        ]
      },
      ...(view.value.kind === 'list'
        ? [{ label: 'Quitar de esta lista', icon: 'close', action: () => takeOut(song) }]
        : []),
      {
        label: fav ? 'Quitar de favoritas' : 'Marcar como favorita',
        icon: fav ? 'heart' : 'heartFull',
        action: () => toggleFavorite(song)
      },
      { label: 'Elegir varias', icon: 'checkCircle', action: () => startPicking(song) },
      { separator: true },
      { label: 'Quitar del celular…', icon: 'trash', danger: true, action: () => remove(song) }
    ],
    song.title || song.file
  )
}

/** «Ir a…» desde el reproductor: la lista desde la que se puso a sonar. */
const songList = ref(null)
async function goToOrigin() {
  const o = player.origin.value
  const same = o?.kind === view.value.kind && (o?.id ?? null) === (view.value.id ?? null)
  // ya se está en ella: sin recargar ni perder la búsqueda
  if (!same) {
    if (o?.kind === 'list' && o.id != null) await go({ kind: 'list', id: o.id, name: o.label })
    else if (o?.kind === 'favorites') await go({ kind: 'favorites' })
    else if (o?.kind === 'phone') await go({ kind: 'phone' })
    else await go({ kind: 'all' })
  }
  const id = playingId.value
  if (id == null) return
  selectedId.value = id
  // y hasta ella: en una lista larga quedaba elegida, pero fuera de la vista
  await nextTick()
  songList.value?.reveal?.(id)
}

function openSettings() {
  menuOpen.value = false
  settingsOpen.value = true
}

function openAbout() {
  menuOpen.value = false
  aboutOpen.value = true
}

function help() {
  menuOpen.value = false
  ask({
    kind: 'alert',
    title: 'Cómo traer pistas de la PC',
    message:
      'En DanPlay de la PC, abre el modo estudio de una canción separada y, en «Exportar…» (su menú ⋯), elige «Para el celular». Sale un archivo .danpista en la carpeta «Celular» de tu biblioteca. Con varias canciones elegidas, el clic derecho las prepara todas.',
    detail:
      'Pásalo al teléfono como quieras (WhatsApp, Drive, cable) y tócalo: «Abrir con DanPlay». O aquí, en el menú, «Importar pistas».',
    okLabel: 'Entendido'
  })
}

onMounted(() => {
  // el tema y el tamaño guardados (sin esto el celular arrancaba siempre
  // con los de fábrica)
  prefs.applyAll()
  refresh()
  // La salida de audio y el reparto que se dejaron elegidos, desde ya (como
  // en la PC, `App.vue`). Solo los ponía el modo estudio al abrirse: con una
  // interfaz o un cable en Y elegidos, cada arranque sonaba todo junto por la
  // salida del sistema, y al abrir el estudio la salida se reabría a mitad de
  // canción. (`useRouting` los manda al motor la primera vez que alguien lo usa.)
  if (api.inTauri) {
    import('../composables/useRouting.js').then((m) => m.useRouting()).catch(() => {})
  }
})

// El botón «atrás» de Android: cierra lo que haya abierto, de lo de encima a
// lo de debajo. Lo pregunta la app (MainActivity.kt); si aquí no queda nada
// que cerrar, la app pasa a segundo plano y la música sigue, como en
// cualquier reproductor.
window.__danplayBack = () => {
  if (menu.value.open) closeMenu()
  else if (dialog.value.open) dialogCancel()
  // con la cola abierta, «atrás» cierra la cola; el reproductor, a la siguiente
  else if (fullOpen.value && mobilePlayer.value?.back?.()) return true
  else if (fullOpen.value) fullOpen.value = false
  else if (detailsOpen.value) detailsOpen.value = false
  else if (settingsOpen.value) settingsOpen.value = false
  else if (aboutOpen.value) aboutOpen.value = false
  // «Carpetas» no estaba: «atrás» salía de la música del teléfono por debajo
  // y el panel se quedaba abierto encima
  else if (foldersOpen.value) foldersOpen.value = false
  else if (menuOpen.value) menuOpen.value = false
  else if (studyOpen.value) closeStudy()
  else if (picking.value) stopPicking()
  else if (editing.value) editing.value = false
  else if (searchOpen.value) toggleSearch()
  else if (selectedId.value != null) selectedId.value = null
  else if (view.value.kind !== 'all') go({ kind: 'all' })
  else return false
  return true
}
onUnmounted(() => delete window.__danplayBack)

// Mientras suena, la pantalla no se apaga (si así se quiere en Ajustes): se
// toca encima con el teléfono en el atril.
let wake = null
async function holdScreen(on) {
  try {
    if (on && !wake && navigator.wakeLock) {
      wake = await navigator.wakeLock.request('screen')
      wake.addEventListener?.('release', () => (wake = null))
    } else if (!on && wake) {
      await wake.release()
      wake = null
    }
  } catch {
    /* sin permiso o sin la API: la pantalla hace lo de siempre */
  }
}
watch(
  () => !!player.state.playing && keepAwake.value,
  (on) => holdScreen(on)
)
function onVisible() {
  if (document.visibilityState === 'visible' && player.state.playing && keepAwake.value) {
    holdScreen(true)
  }
}
document.addEventListener('visibilitychange', onVisible)
onUnmounted(() => document.removeEventListener('visibilitychange', onVisible))

// «Abrir con DanPlay» desde WhatsApp o Descargas: Android le pasa el
// archivo a la página por aquí (MainActivity.kt) y se importa como con el botón
window.__danplayOpen = async (uri) => {
  if (await importUri(uri)) await refresh()
}
onUnmounted(() => delete window.__danplayOpen)
</script>

<template>
  <div
    class="m-app"
    :class="{ 'm-studying': studyOpen, 'm-compact': compactList, 'm-playing': !!playingId }"
  >
    <!-- eligiendo varias: cuántas van, todas de una vez y salir -->
    <header v-if="picking" class="m-top m-top-pick">
      <button type="button" class="m-icon" aria-label="Dejar de elegir" @click="stopPicking">
        <Icon n="close" :t="24" />
      </button>
      <div class="m-top-title" role="status">
        <strong>{{
          picked.length
            ? picked.length === 1
              ? '1 elegida'
              : picked.length + ' elegidas'
            : 'Elegir'
        }}</strong>
        <span>Toca las canciones para marcarlas</span>
      </div>
      <button
        type="button"
        class="m-chip-btn m-pick-all"
        :class="{ on: allPicked }"
        :aria-pressed="allPicked"
        @click="pickAll"
      >
        Todas
      </button>
    </header>
    <header v-else class="m-top">
      <button type="button" class="m-icon" aria-label="Abrir el menú" @click="menuOpen = true">
        <Icon n="menu" :t="24" />
      </button>
      <div class="m-top-title">
        <strong>{{ title }}</strong>
        <span>{{ subtitle }}</span>
      </div>
      <button
        type="button"
        class="m-icon"
        :class="{ on: searchOpen }"
        :aria-label="searchOpen ? 'Cerrar la búsqueda' : 'Buscar'"
        :aria-expanded="searchOpen"
        @click="toggleSearch"
      >
        <Icon :n="searchOpen ? 'close' : 'search'" :t="22" />
      </button>
      <button
        type="button"
        class="m-icon"
        aria-label="Importar pistas (.danpista) hechas en DanPlay de la PC"
        :disabled="importing > 0"
        @click="importTracks"
      >
        <Icon n="download" :t="22" />
      </button>
    </header>

    <transition name="m-expand">
      <div v-if="searchOpen" class="m-search">
        <TextField
          v-model="query"
          icon="search"
          width="100%"
          :placeholder="view.kind === 'list' ? 'Buscar en esta lista…' : 'Título, artista o tono…'"
          aria-label="Buscar en tus pistas"
        />
      </div>
    </transition>

    <main class="m-main">
      <!-- eligiendo varias: qué hacer con ellas -->
      <div v-if="picking" class="m-list-head m-pick-actions">
        <button
          type="button"
          class="m-chip-btn m-primary"
          :disabled="!picked.length"
          @click="pickedToList"
        >
          <Icon n="plus" :t="16" /> A una lista
        </button>
        <button type="button" class="m-chip-btn" :disabled="!picked.length" @click="favoritePicked">
          <Icon n="heart" :t="16" /> Favoritas
        </button>
        <button
          type="button"
          class="m-chip-btn m-danger"
          :disabled="!picked.length"
          @click="removePicked"
        >
          <Icon :n="currentList ? 'close' : 'trash'" :t="16" /> Quitar
        </button>
      </div>
      <div v-else-if="editing" class="m-list-head">
        <span class="m-list-note">Sube, baja o quita canciones</span>
        <button type="button" class="m-chip-btn m-primary" @click="editing = false">
          <Icon n="check" :t="16" /> Listo
        </button>
      </div>
      <!-- lo de toda la vista: tocarla entera, el orden y lo demás -->
      <div
        v-else-if="
          view.kind === 'phone'
            ? !needPermission && (songs.length || !query)
            : songs.length || view.kind === 'list'
        "
        class="m-list-head"
      >
        <button
          type="button"
          class="m-chip-btn m-primary"
          :disabled="!songs.length"
          @click="playAll(false)"
        >
          <Icon n="play" :t="16" /> {{ view.kind === 'list' ? 'Tocar en orden' : 'Tocar todo' }}
        </button>
        <button
          type="button"
          class="m-icon m-round-line"
          aria-label="Tocar en orden aleatorio"
          :disabled="!songs.length"
          @click="playAll(true)"
        >
          <Icon n="shuffle" :t="20" />
        </button>
        <button
          v-if="sortable"
          type="button"
          class="m-icon m-list-more"
          :aria-label="'Ordenar la lista. Ahora por: ' + sortLabel(sortNow)"
          @click="sortMenu"
        >
          <Icon n="sort" :t="20" />
        </button>
        <button
          type="button"
          class="m-icon"
          :class="{ 'm-list-more': !sortable }"
          :aria-label="'Opciones de ' + title"
          @click="listMenu"
        >
          <Icon n="moreVertical" :t="20" />
        </button>
      </div>

      <div v-if="view.kind === 'phone' && needPermission" class="m-empty">
        <EmptyState
          icon="music"
          title="La música de tu teléfono"
          hint="Para tocar aquí tus canciones (MP3, M4A, FLAC…), Android pide permiso de «Música y audio». DanPlay solo las lee: no sube nada a ningún sitio."
        />
        <button type="button" class="m-chip-btn m-primary" @click="givePermission">
          <Icon n="check" :t="16" /> Dar permiso
        </button>
      </div>
      <Loading v-else-if="loading && !songs.length" text="Leyendo tus pistas…" />
      <EmptyState
        v-else-if="!songs.length && query"
        icon="search"
        title="Nada con eso"
        :hint="'No hay pistas con «' + query + '»'"
      />
      <div v-else-if="!songs.length && view.kind === 'phone'" class="m-empty">
        <EmptyState
          icon="music"
          title="No hay música en las carpetas elegidas"
          hint="Elige las carpetas del teléfono donde guardas tu música."
        />
        <button type="button" class="m-chip-btn m-primary" @click="foldersOpen = true">
          <Icon n="folderOpen" :t="16" /> Elegir carpetas
        </button>
      </div>
      <div v-else-if="!songs.length && view.kind === 'all'" class="m-empty">
        <EmptyState
          icon="mixer"
          title="Todavía no hay pistas en el celular"
          hint="En DanPlay de la PC: el modo estudio de una canción separada › «Exportar…» › «Para el celular». Pasa el archivo .danpista al teléfono (WhatsApp, Drive, cable) y tócalo, o tráelo desde aquí."
        />
        <button
          type="button"
          class="m-chip-btn m-primary"
          :disabled="importing > 0"
          @click="importTracks"
        >
          <Icon n="download" :t="16" /> Importar pistas
        </button>
      </div>
      <EmptyState
        v-else-if="!songs.length && view.kind === 'favorites'"
        icon="heart"
        title="Sin favoritas"
        hint="Mantén pulsada una canción (o su ⋮) › «Marcar como favorita»."
      />
      <div v-else-if="!songs.length" class="m-empty">
        <EmptyState
          icon="list"
          title="La lista está vacía"
          hint="Ve a «Mis pistas», mantén pulsada una canción (o toca su ⋮) › «Añadir a una lista»."
        />
        <button type="button" class="m-chip-btn" @click="go({ kind: 'all' })">
          <Icon n="music" :t="16" /> Ir a Mis pistas
        </button>
      </div>
      <MobileSongs
        v-else
        ref="songList"
        :songs="listed"
        :selected-id="selectedId"
        :playing-id="playingId"
        :playing="!!player.state.playing"
        :tap-plays="tapPlays"
        :editing="editing"
        :picking="picking"
        :picked="picked"
        :label="title"
        :reset-key="view.kind + '|' + (view.id ?? '') + '|' + query + '|' + sortNow"
        @pick="togglePick"
        @select="select"
        @play="play"
        @study="study"
        @lyrics="lyrics"
        @menu="songMenu"
        @move="moveSong"
        @remove="takeOut"
      />
    </main>

    <Drawer
      :open="menuOpen"
      side="left"
      title=""
      width="min(320px, 86vw)"
      @close="menuOpen = false"
    >
      <MobileMenu
        :view="view"
        :lists="lists"
        :total="total"
        :favorites="favorites"
        :phone="phoneTotal"
        @go="go"
        @new-list="newList()"
        @import="importTracks"
        @settings="openSettings"
        @help="help"
        @about="openAbout"
      />
    </Drawer>
    <Drawer
      :open="foldersOpen"
      side="right"
      title="Carpetas con música"
      width="min(420px, 94vw)"
      @close="foldersOpen = false"
    >
      <MobileFolders v-if="foldersOpen" @done="foldersDone" />
    </Drawer>
    <Drawer
      :open="settingsOpen"
      side="left"
      title="Ajustes"
      width="min(420px, 100vw)"
      @close="settingsOpen = false"
    >
      <MobileSettings :total="total" />
    </Drawer>
    <Drawer
      :open="aboutOpen"
      side="left"
      title="Acerca de DanPlay"
      width="min(460px, 100vw)"
      @close="aboutOpen = false"
    >
      <MobileAbout v-if="aboutOpen" />
    </Drawer>
    <Drawer
      :open="detailsOpen"
      side="right"
      title="Letra y acordes"
      width="100vw"
      @close="detailsOpen = false"
    >
      <DetailsPanel :song="detail" @updated="onUpdated" />
    </Drawer>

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

    <transition name="study">
      <StudyBar
        v-if="studyActive"
        v-show="studyOpen"
        ref="studyBar"
        :visible="studyOpen"
        @hide="studyOpen = false"
        @exit="
          () => {
            studyOpen = false
            studyActive = false
          }
        "
        @pointerdown="studyDown"
        @pointermove="studyMove"
        @pointerup="studyUp"
        @pointercancel="studyUp"
      />
    </transition>
    <MobilePlayer
      ref="mobilePlayer"
      v-model:full="fullOpen"
      :study="studyOpen"
      :song="playingSong"
      :study-active="studyActive"
      @toggle-study="toggleStudy"
      @lyrics="lyrics(playingSong)"
      @favorite="toggleFavorite"
      @go-to-origin="goToOrigin"
    />
    <transition name="m-fade">
      <div v-if="menu.open" class="m-scrim" aria-hidden="true"></div>
    </transition>
    <ContextMenu
      :open="menu.open"
      :x="menu.x"
      :y="menu.y"
      :items="menu.items"
      :title="menu.title"
      :keyboard="menu.keyboard"
      @close="closeMenu"
    />
    <ModalDialog v-bind="dialog" @ok="dialogOk" @cancel="dialogCancel" />
  </div>
</template>
