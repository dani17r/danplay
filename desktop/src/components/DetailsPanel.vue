<script setup>
import { ref, watch, computed, onMounted, onUnmounted } from 'vue'
import { notify } from '../composables/useNotices.js'
import { api, app, pickImage, projection, errorMessage } from '../api.js'
import { isMobileApp } from '../platform.js'
import StarRating from './StarRating.vue'
import Icon from './Icon.vue'
import CoverArt from './ui/CoverArt.vue'
import CopyButton from './ui/CopyButton.vue'
import DetailsEmpty from './DetailsEmpty.vue'
import Loading from './ui/Loading.vue'
import SelectField from './ui/SelectField.vue'
import TextField from './ui/TextField.vue'
import SyncedLyrics from './ui/SyncedLyrics.vue'
import { parseLrc, stripLrc } from '../utils/lrc.js'
import { formatDuration } from '../utils/format.js'
import { usePlayback } from '../composables/usePlayback.js'

const props = defineProps({
  /** la ficha completa de la cancion (la de `api.song`), o null */
  song: { type: Object, default: null },
  /** hay una IA configurada y lista */
  aiReady: Boolean
})
// «blur» a secas no: es el nombre de un evento nativo del DOM y se presta
// a confusion con el foco.
const emit = defineEmits(['updated', 'goSettings', 'toggleBlur'])

const details = ref(null)
const loading = ref('')
const failure = ref('')
// La portada se sirve siempre en la misma URL, asi que tras buscarla el
// navegador reusaba la cacheada (o la que dio 404). Subir esto la recarga.
const coverVersion = ref(0)

// Un boton que ya no hace falta estorba: si la cancion tiene letra, no se
// ofrece buscarla. Lo mismo con la portada y con la ficha.
const FIELD_LABELS = { album: 'álbum', year: 'año', genre: 'género', key: 'tono' }
const needsLyrics = computed(() => !!props.song && !props.song.lyrics)

// La letra con tiempos: la de LRCLIB (`lyrics_synced`) o, si el mp3 traia
// un LRC en su USLT, la propia `lyrics`. Con la cancion sonando se sigue
// linea a linea; la letra plana se enseña sin las marcas.
const player = usePlayback()
const lrcLines = computed(() => parseLrc(props.song?.lyrics_synced) || parseLrc(props.song?.lyrics))
const plainLyrics = computed(
  () => (props.song?.lyrics_synced ? props.song.lyrics : stripLrc(props.song?.lyrics)) || ''
)
const isPlayingThis = computed(() => !!props.song && player.track.value?.id === props.song.id)
const follow = ref(true)
const needsCover = computed(() => !!props.song && !props.song.cover)
const missingInfo = computed(() =>
  props.song ? Object.keys(FIELD_LABELS).filter((k) => !String(props.song[k] ?? '').trim()) : []
)
// Cuando la IA no puede completar, el boton no desaparece: se queda en ambar
// y deshabilitado, con el motivo debajo.
const blocked = ref(null)
const missingText = computed(() => missingInfo.value.map((k) => FIELD_LABELS[k]).join(', '))

watch(
  () => props.song?.id,
  () => {
    blocked.value = null
    cancelEdit()
  }
)

// Cada peticion sabe de que cancion era. Las respuestas llegan cuando llegan:
// los detalles de IA o la transposicion de A se pintaban en la ficha de B si
// entre medias se elegia B. Lo que llega tarde para otra cancion no se pinta.
const isCurrent = (id) => props.song?.id === id

// ---------------------------------------------------------------- edicion
// Todo lo editable se guarda DENTRO del mp3 (etiquetas ID3), no en la base:
// la base es solo un indice reconstruible.
const EDITABLE = ['title', 'artist', 'album', 'year', 'genre', 'feat', 'key', 'bpm', 'lyrics']
const editing = ref(false)
const draft = ref({})
const saving = ref(false)

function snapshot() {
  const s = props.song || {}
  return Object.fromEntries(EDITABLE.map((k) => [k, s[k] == null ? '' : String(s[k])]))
}

/** Solo lo que de verdad cambio: no se reescriben etiquetas intactas. */
const changes = computed(() => {
  if (!editing.value) return {}
  const base = snapshot()
  return Object.fromEntries(
    EDITABLE.filter((k) => (draft.value[k] ?? '') !== base[k]).map((k) => [k, draft.value[k] ?? ''])
  )
})
const dirty = computed(() => Object.keys(changes.value).length > 0)

function startEdit() {
  draft.value = snapshot()
  editing.value = true
  failure.value = ''
}
function cancelEdit() {
  editing.value = false
  draft.value = {}
}

async function saveEdit() {
  if (!dirty.value) return cancelEdit()
  const id = props.song.id
  saving.value = true
  failure.value = ''
  try {
    const payload = { ...changes.value }
    if ('bpm' in payload) payload.bpm = Number(payload.bpm) || 0
    emit('updated', await api.edit(id, payload))
    const n = Object.keys(payload).length
    notify(`${n} ${n === 1 ? 'campo guardado' : 'campos guardados'} en el archivo`, 'ok')
    if (isCurrent(id)) cancelEdit()
  } catch (e) {
    if (isCurrent(id)) failure.value = errorMessage(e)
  } finally {
    saving.value = false
  }
}

/** Escape cancela; Ctrl+Enter guarda. */
function onEditKeys(e) {
  if (!editing.value) return
  if (e.key === 'Escape') {
    e.preventDefault()
    e.stopPropagation()
    cancelEdit()
  } else if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
    e.preventDefault()
    saveEdit()
  }
}
onMounted(() => window.addEventListener('keydown', onEditKeys, true))
onUnmounted(() => window.removeEventListener('keydown', onEditKeys, true))

async function changeCover() {
  const id = props.song.id
  const path = await pickImage()
  if (!path || !isCurrent(id)) return
  loading.value = 'cover'
  failure.value = ''
  try {
    const r = await api.setCover(id, path)
    emit('updated', r.song)
    if (isCurrent(id)) coverVersion.value++
    notify(`Carátula cambiada (${r.kb} KB)`, 'ok')
  } catch (e) {
    if (isCurrent(id)) failure.value = errorMessage(e)
  } finally {
    if (isCurrent(id)) loading.value = ''
  }
}

async function autofill() {
  if (!props.aiReady) {
    blocked.value = { reason: 'Hace falta configurar la IA en Ajustes para completar la ficha.' }
    return
  }
  const id = props.song.id
  loading.value = 'autofill'
  failure.value = ''
  blocked.value = null
  try {
    const r = await api.autofill(id)
    if (r.song) emit('updated', r.song)
    if (r.missing?.length && isCurrent(id)) {
      blocked.value = { reason: r.reason || 'La IA no pudo completar toda la ficha.' }
    }
    const n = Object.keys(r.filled || {}).length
    notify(
      n
        ? `Ficha completada: ${Object.keys(r.filled)
            .map((k) => FIELD_LABELS[k] || k)
            .join(', ')}`
        : r.reason || 'No se pudo completar nada',
      n ? 'ok' : 'info'
    )
  } catch (e) {
    if (isCurrent(id)) failure.value = errorMessage(e)
  } finally {
    if (isCurrent(id)) loading.value = ''
  }
}
/** el cifrado en otro tono; lo guardado no cambia */
const transposed = ref(null)
/** el tono pedido, o los semitonos si el cifrado no dice el suyo */
const targetKey = ref('')
/** el cifrado entero (acordes sobre la letra) en vez de solo los acordes */
const fullSheet = ref(false)
// Los doce tonos por su nombre de siempre (Bb y no A#, F# y no Gb), en el
// modo del cifrado. La lista solo tenía sostenidos: no se podía elegir Bb,
// Eb ni Ab, y un cifrado en menor se llevaba «a G» y quedaba en Sol menor
// con el título «G».
const MAJOR_KEYS = ['C', 'Db', 'D', 'Eb', 'E', 'F', 'F#', 'G', 'Ab', 'A', 'Bb', 'B']
const MINOR_KEYS = ['Cm', 'C#m', 'Dm', 'Ebm', 'Em', 'Fm', 'F#m', 'Gm', 'G#m', 'Am', 'Bbm', 'Bm']
/** Si un tono es menor («Em», «F#m», «Amin»; «Edim» no). */
const isMinorKey = (key) => /m(in)?$/.test(String(key || '').trim()) && !/dim$/.test(key)
const SEMITONES = [-5, -4, -3, -2, -1, 1, 2, 3, 4, 5, 6]

watch(
  () => props.song?.id,
  () => {
    details.value = null
    transposed.value = null
    targetKey.value = ''
    fullSheet.value = false
    failure.value = ''
    coverVersion.value = 0
    // lo que siga en marcha es de la otra cancion: no bloquea esta
    loading.value = ''
  }
)

/** La columna `chords`: lo que dijo la IA y el cifrado que se encontro en la web. */
const doc = computed(() => {
  if (!props.song?.chords) return null
  try {
    const d = JSON.parse(props.song.chords)
    return d && typeof d === 'object' ? d : null
  } catch {
    return null
  }
})
/** Album, artistas y contexto segun la IA: lo pedido ahora o lo guardado. */
const aiInfo = computed(() => details.value || doc.value)
/** El cifrado: un objeto, `null` si se busco y no esta, `undefined` si no se ha buscado. */
const sheet = computed(() => doc.value?.sheet)
const shown = computed(() => transposed.value || sheet.value)
/** Los tonos a los que se puede llevar el cifrado: los de su modo. */
const KEYS = computed(() => (isMinorKey(sheet.value?.key) ? MINOR_KEYS : MAJOR_KEYS))
const withChords = computed(() => (shown.value?.sections || []).filter((x) => x.chords?.length))
const searchedIn = computed(
  () => (doc.value?.sheet_tried || []).join(' ni ') || 'las páginas de acordes'
)
/** Los acordes en texto plano, con sus secciones, listos para pegar. */
const chordsToCopy = computed(() => {
  const s = shown.value
  if (!s) return ''
  const head = [
    `${s.artist} - ${s.title}`,
    s.key ? `Tono: ${s.key}` : '',
    s.capo ? `Cejilla: ${s.capo}` : ''
  ]
  const body = fullSheet.value
    ? (s.sections || []).flatMap((x) => [
        x.name ? `[${x.name}]` : '',
        ...x.lines.map((l) => l.t),
        ''
      ])
    : withChords.value.map((x) => (x.name ? `${x.name}: ` : '') + x.chords.join(' '))
  return [...head.filter(Boolean), '', ...body, `(${s.source}: ${s.url})`].join('\n')
})

/** Busca el cifrado en la web (o lo busca otra vez). Nunca lo inventa: si no esta, lo dice. */
async function findChords(refresh = false) {
  const id = props.song.id
  const name = props.song.title || props.song.file
  loading.value = 'chords'
  failure.value = ''
  try {
    const r = await api.chords(id, refresh)
    emit('updated', r.song)
    const here = isCurrent(id)
    if (here) {
      transposed.value = null
      targetKey.value = ''
    }
    const s = r.sheet
    const msg = s
      ? `Acordes de ${s.source}` + (s.key ? ` · tono ${s.key}` : ' · sin tono')
      : r.failed?.length
        ? `No se pudo consultar ${r.failed.join(' ni ')}`
        : `No hay cifrado en ${(r.tried || []).join(' ni ')}`
    notify((here ? '' : `«${name}»: `) + msg, s ? 'ok' : 'info')
  } catch (e) {
    if (isCurrent(id)) failure.value = errorMessage(e)
  } finally {
    if (isCurrent(id)) loading.value = ''
  }
}

async function loadDetails() {
  const id = props.song.id
  loading.value = 'details'
  failure.value = ''
  try {
    const r = await api.details(id)
    if (!isCurrent(id)) return
    details.value = r.details
    if (r.details?.error) failure.value = r.details.error
  } catch (e) {
    if (isCurrent(id)) failure.value = errorMessage(e)
  } finally {
    if (isCurrent(id)) loading.value = ''
  }
}

/** Antes esto se tragaba los fallos: se quedaba igual y no decia por que. */
async function enrich(opts) {
  const id = props.song.id
  const name = props.song.title || props.song.file
  loading.value = 'enrich'
  failure.value = ''
  const before = { lyrics: !!props.song.lyrics, cover: !!props.song.cover }
  try {
    const r = await api.enrich(id, opts)
    // a la app siempre: la lista y la cola se ponen al dia; la ficha solo si
    // sigue siendo la de esta cancion (eso lo decide la app)
    emit('updated', r.song)
    const here = isCurrent(id)
    if (opts.cover && here) coverVersion.value++ // obliga a pedirla otra vez
    const done = []
    if (opts.lyrics)
      done.push(
        r.song?.lyrics && !before.lyrics
          ? 'letra encontrada'
          : r.song?.lyrics
            ? 'ya tenia letra'
            : 'no se encontro letra'
      )
    if (opts.cover) done.push(r.result?.cover ? 'portada encontrada' : 'no se encontro portada')
    // con otra cancion delante, se dice de cual era
    if (done.length)
      notify(
        (here ? '' : `«${name}»: `) + done.join(' · '),
        done.some((h) => h.includes('encontrada')) ? 'ok' : 'info'
      )
  } catch (e) {
    if (isCurrent(id)) failure.value = errorMessage(e)
  } finally {
    if (isCurrent(id)) loading.value = ''
  }
}
async function transpose() {
  const id = props.song?.id
  const to = targetKey.value
  if (!sheet.value || to === '') {
    transposed.value = null
    return
  }
  try {
    const body = sheet.value.key ? { to_key: to } : { semitones: Number(to) }
    const r = await api.chordsTransposed(id, body)
    // otra cancion, u otro tono pedido mientras tanto: esto ya no vale
    if (!isCurrent(id) || targetKey.value !== to) return
    transposed.value = r.sheet
  } catch (e) {
    if (isCurrent(id)) failure.value = errorMessage(e)
  }
}
</script>

<template>
  <aside v-if="song" class="details">
    <div class="details-head">
      <div class="cover-wrap">
        <CoverArt
          :id="song.id"
          :version="coverVersion"
          :blur="!!song.blur"
          class="cover"
          :icon-size="40"
          :alt="song.title || song.file"
        />
        <!-- Difuminar no toca el archivo: la imagen sigue entera y se puede
             volver a ver cuando se quiera. Por eso esta siempre a mano y no
             escondido tras el modo de edicion. -->
        <button
          v-if="!isMobileApp"
          type="button"
          class="cover-blur"
          :title="song.blur ? 'Ver la portada como es' : 'Difuminar esta portada'"
          @click="emit('toggleBlur', song)"
        >
          <Icon :n="song.blur ? 'eye' : 'eyeOff'" :t="14" />
        </button>
        <button
          v-if="editing"
          class="cover-change"
          :disabled="loading === 'cover'"
          title="Elegir una imagen del disco"
          @click="changeCover"
        >
          <Icon n="image" :t="15" />
          <span>{{ loading === 'cover' ? 'Poniendo…' : 'Cambiar' }}</span>
        </button>
      </div>

      <div class="details-titlebar">
        <div style="flex: 1; min-width: 0">
          <div class="copyable">
            <div class="details-title">{{ song.title || song.file }}</div>
            <CopyButton
              :text="song.title || song.file"
              what="el título"
              @copied="
                (ok) => notify(ok ? 'Título copiado' : 'No se pudo copiar', ok ? 'ok' : 'info')
              "
            />
          </div>
          <div class="copyable">
            <div class="details-artist">{{ song.artist || 'Artista sin identificar' }}</div>
            <CopyButton
              v-if="song.artist"
              :text="song.artist"
              what="el artista"
              @copied="
                (ok) => notify(ok ? 'Artista copiado' : 'No se pudo copiar', ok ? 'ok' : 'info')
              "
            />
          </div>
          <div v-if="song.feat && !editing" class="details-artist" style="font-size: 12px">
            feat. {{ song.feat }}
          </div>
        </div>
        <button
          v-if="!editing && !isMobileApp"
          class="icon-btn"
          title="Editar la ficha (se guarda en el mp3)"
          @click="startEdit"
        >
          <Icon n="pencil" :t="14" />
        </button>
      </div>
      <div style="margin-top: 10px; display: flex; align-items: center; gap: 12px">
        <StarRating
          :value="song.stars || 0"
          :t="19"
          @change="(n) => api.setStars(song.id, n).then((c) => emit('updated', c))"
        />
        <button
          type="button"
          class="heart"
          :class="{ on: song.favorite }"
          :aria-pressed="!!song.favorite"
          :title="song.favorite ? 'Quitar de favoritos' : 'Marcar como favorito'"
          @click="api.toggleFavorite(song.id, !song.favorite).then((c) => emit('updated', c))"
        >
          <Icon :n="song.favorite ? 'heartFull' : 'heart'" :t="19" />
        </button>
      </div>
    </div>

    <!-- Un archivo que no admite etiquetas (un .mp3 que por dentro es otro
         formato, un wma): estrellas, listas y estudio se guardan solo en la
         base de DanPlay, y se dice aquí, no a cada cambio. -->
    <div v-if="song.tags_supported === false" class="hint no-tags">
      Este archivo no admite etiquetas: lo que cambies se guarda solo en DanPlay.
    </div>

    <dl v-if="!editing" class="facts">
      <dt>Álbum</dt>
      <dd>{{ song.album || '—' }}</dd>
      <dt>Año</dt>
      <dd>{{ song.year || '—' }}</dd>
      <dt>Género</dt>
      <dd>{{ song.genre || '—' }}</dd>
      <dt>Duración</dt>
      <dd class="mono">{{ formatDuration(song.duration) }}</dd>
      <dt>Calidad</dt>
      <dd class="mono">{{ song.bitrate ? Math.round(song.bitrate / 1000) + ' kbps' : '—' }}</dd>
      <dt>Tono</dt>
      <dd class="mono">
        {{ song.key || (song.key_deduced ? '' : '—') }}
        <!-- sin tono propio, el que sale de los acordes de su cifrado: una
             deducción, no un dato, y se dice -->
        <span
          v-if="!song.key && song.key_deduced"
          class="deduced"
          title="Deducido de los acordes del cifrado: puede no ser el tono de la canción"
          >{{ song.key_deduced }} <i>(deducido)</i></span
        >
      </dd>
      <dt>BPM</dt>
      <dd class="mono">{{ song.bpm ? Math.round(song.bpm) : '—' }}</dd>
      <dt>Carpeta</dt>
      <dd :title="song.folder">{{ song.folder }}</dd>
      <dt v-if="song.playlists?.length">Listas</dt>
      <dd v-if="song.playlists?.length">{{ song.playlists.join(', ') }}</dd>
    </dl>

    <!-- modo edicion: todo esto se escribe en las etiquetas del propio mp3 -->
    <form v-else class="edit-form" @submit.prevent="saveEdit">
      <TextField v-model="draft.title" label="Titulo" width="100%" />
      <TextField v-model="draft.artist" label="Artista" width="100%" />
      <TextField
        v-model="draft.feat"
        label="Colaboran"
        width="100%"
        placeholder="separa con comas"
      />
      <TextField v-model="draft.album" label="Album" width="100%" />
      <div class="edit-row">
        <TextField v-model="draft.year" label="Año" width="100%" placeholder="2019" />
        <TextField v-model="draft.genre" label="Genero" width="100%" />
      </div>
      <div class="edit-row">
        <TextField v-model="draft.key" label="Tono" width="100%" placeholder="Bb" />
        <TextField v-model="draft.bpm" label="BPM" width="100%" type="number" />
      </div>
      <TextField
        v-model="draft.lyrics"
        label="Letra"
        width="100%"
        multiline
        :rows="10"
        placeholder="Se guarda dentro del mp3"
      />

      <div class="edit-actions">
        <span class="edit-state">
          {{ dirty ? Object.keys(changes).length + ' sin guardar' : 'Sin cambios' }}
        </span>
        <button type="button" class="btn mini" @click="cancelEdit">
          {{ dirty ? 'Descartar' : 'Cancelar' }}
        </button>
        <button v-if="dirty" type="submit" class="btn mini primary" :disabled="saving">
          {{ saving ? 'Guardando…' : 'Guardar' }}
        </button>
      </div>
      <div class="hint">Escape cancela · Ctrl+Enter guarda</div>
    </form>

    <!-- en el celular no se busca nada: la letra, la portada y el cifrado
         vienen de la PC con la pista -->
    <div v-if="!isMobileApp" class="section">
      <div class="btn-row">
        <button
          v-if="needsLyrics"
          class="btn mini"
          :disabled="!!loading"
          title="Se busca en LRCLIB; si no está, la completa la IA"
          @click="enrich({ lyrics: true, cover: false, details: false })"
        >
          Buscar letra
        </button>
        <button
          v-if="needsCover"
          class="btn mini"
          :disabled="!!loading"
          title="Se busca en iTunes y en Cover Art Archive"
          @click="enrich({ lyrics: false, cover: true, details: false })"
        >
          Buscar portada
        </button>
        <button
          v-if="missingInfo.length"
          class="btn mini"
          :class="{ warn: !!blocked || !aiReady }"
          :disabled="!!loading || !!blocked"
          :title="blocked ? blocked.reason : 'Completa: ' + missingText"
          @click="autofill"
        >
          Rellenar informacion con IA
        </button>
        <button
          v-if="sheet === undefined"
          class="btn mini"
          :disabled="!!loading"
          title="Se buscan en Ultimate Guitar y LaCuerda: los acordes y el tono de un cifrado publicado, con su enlace. Si no está, no se inventan"
          @click="findChords(false)"
        >
          Buscar acordes
        </button>
        <button
          class="btn mini"
          :disabled="!!loading || !aiReady"
          :title="
            aiReady
              ? 'Álbum, artistas y contexto, con IA (los acordes no: esos de un cifrado)'
              : 'Hace falta configurar la IA en Ajustes'
          "
          @click="loadDetails"
        >
          Ver detalles IA
        </button>
      </div>
      <div v-if="blocked" class="hint warn-text">
        <Icon n="warning" :t="13" /> {{ blocked.reason }}
      </div>
      <div v-else-if="missingInfo.length" class="hint">Sin rellenar: {{ missingText }}</div>
      <Loading
        v-if="loading"
        :text="loading === 'chords' ? 'buscando en Ultimate Guitar y LaCuerda…' : 'consultando…'"
        style="margin-top: 9px"
      />
      <div v-else-if="!aiReady" class="hint" style="margin-top: 8px">
        Sin IA configurada se buscan letra, portada y acordes en sus páginas.
        <button type="button" class="link" @click="emit('goSettings')">
          Elegir la IA en Ajustes
        </button>
      </div>
      <div v-if="failure" class="hint" style="color: var(--red); font-style: normal">
        {{ failure }}
      </div>
    </div>

    <div v-if="sheet" class="section copyable-section">
      <h4>
        Acordes
        <CopyButton
          :text="chordsToCopy"
          what="los acordes"
          :size="14"
          @copied="
            (ok) => notify(ok ? 'Acordes copiados' : 'No se pudo copiar', ok ? 'ok' : 'info')
          "
        />
        <button
          type="button"
          class="btn mini"
          style="margin-left: auto"
          :title="fullSheet ? 'Solo los acordes de cada parte' : 'Los acordes sobre la letra'"
          @click="fullSheet = !fullSheet"
        >
          {{ fullSheet ? 'Solo acordes' : 'Cifrado entero' }}
        </button>
      </h4>
      <div class="sheet-facts">
        <span v-if="shown.key"
          >Tono <b>{{ shown.key }}</b></span
        >
        <span v-else title="Solo se pone el tono que dice el cifrado"
          >El cifrado no dice el tono</span
        >
        <span
          v-if="!shown.key && sheet.key_deduced"
          class="deduced"
          title="Por los acordes del cifrado; no se guarda como el tono de la canción"
          >· por sus acordes, <b>{{ sheet.key_deduced }}</b> <i>(deducido)</i></span
        >
        <span v-if="sheet.capo"> · cejilla en el traste {{ sheet.capo }}</span>
      </div>
      <div v-if="!fullSheet" style="margin-top: 9px">
        <div v-for="(sec, i) in withChords" :key="i" style="margin-bottom: 7px">
          <div v-if="sec.name" class="sheet-section">{{ sec.name }}</div>
          <div class="chords">{{ sec.chords.join('   ') }}</div>
        </div>
      </div>
      <div v-else class="chords sheet-full">
        <template v-for="(sec, i) in shown.sections" :key="i">
          <div v-if="sec.name" class="sheet-section">{{ sec.name }}</div>
          <div v-for="(ln, j) in sec.lines" :key="j" :class="ln.c ? 'chord-line' : 'lyric-line'">
            {{ ln.t || ' ' }}
          </div>
        </template>
      </div>
      <div style="margin-top: 11px; display: flex; gap: 7px; align-items: center">
        <span style="font-size: 11px; color: var(--muted2)">{{
          sheet.key ? 'Transponer a' : 'Subir o bajar'
        }}</span>
        <SelectField
          :model-value="targetKey"
          width="112px"
          :options="
            sheet.key
              ? [{ v: '', n: '—' }, ...KEYS.map((t) => ({ v: t, n: t }))]
              : [
                  { v: '', n: 'como está' },
                  ...SEMITONES.map((n) => ({
                    v: String(n),
                    n: `${n > 0 ? '+' : ''}${n} ${Math.abs(n) === 1 ? 'semitono' : 'semitonos'}`
                  }))
                ]
          "
          @update:model-value="
            (v) => {
              targetKey = v
              transpose()
            }
          "
        />
      </div>
      <div v-if="transposed?.capo_hint?.length" class="hint">
        Cejilla:
        {{ transposed.capo_hint.map((c) => `traste ${c[0]} con formas de ${c[1]}`).join(' · ') }}
      </div>
      <div class="hint">
        De
        <span v-if="isMobileApp">{{ sheet.source }}</span>
        <button
          v-else
          type="button"
          class="link"
          :title="sheet.url"
          @click="app.openInBrowser(sheet.url)"
        >
          {{ sheet.source }}</button
        >: «{{ sheet.artist }} - {{ sheet.title }}»<span v-if="sheet.votes">
          · {{ sheet.votes }} votos</span
        >. Lo escribió alguien que la toca: compruébalo con la grabación.
        <button
          v-if="!isMobileApp"
          type="button"
          class="link"
          :disabled="!!loading"
          title="Volver a buscarlo, por si hay una versión mejor"
          @click="findChords(true)"
        >
          Buscar otra vez
        </button>
      </div>
    </div>
    <div v-else-if="sheet === null" class="section">
      <h4>Acordes</h4>
      <div class="hint">
        No hay cifrado de esta canción en {{ searchedIn }}. No se inventan.
        <button
          v-if="!isMobileApp"
          type="button"
          class="link"
          :disabled="!!loading"
          @click="findChords(true)"
        >
          Buscar otra vez
        </button>
      </div>
    </div>

    <div v-if="aiInfo?.involved_artists?.length" class="section">
      <h4>Artistas implicados</h4>
      <div style="display: flex; gap: 6px; flex-wrap: wrap">
        <span v-for="a in aiInfo.involved_artists" :key="a" class="chip">{{ a }}</span>
      </div>
    </div>

    <div v-if="aiInfo?.about_the_song" class="section">
      <h4>Sobre la canción</h4>
      <div style="font-size: 12.5px; color: var(--muted); line-height: 1.6">
        {{ aiInfo.about_the_song }}
      </div>
    </div>

    <div v-if="song.lyrics || song.lyrics_synced" class="section copyable-section">
      <h4>
        Letra
        <CopyButton
          :text="plainLyrics"
          what="la letra"
          :size="14"
          @copied="(ok) => notify(ok ? 'Letra copiada' : 'No se pudo copiar', ok ? 'ok' : 'info')"
        />
        <button
          v-if="!isMobileApp"
          class="btn mini"
          type="button"
          title="La letra en grande, en una ventana aparte para el proyector"
          style="margin-left: auto"
          @click="projection.show()"
        >
          <Icon n="tv" :t="12" /> Proyectar
        </button>
        <button
          v-if="lrcLines"
          class="btn mini lrc-toggle"
          type="button"
          :class="{ on: follow }"
          :title="
            isPlayingThis
              ? 'La línea que suena, resaltada; pulsa una para ir ahí'
              : 'Con tiempos: al ponerla a sonar, sigue la letra'
          "
          @click="follow = !follow"
        >
          <Icon n="play" :t="11" /> {{ follow ? 'Siguiendo' : 'Seguir la canción' }}
        </button>
      </h4>
      <SyncedLyrics
        v-if="lrcLines && follow"
        :lines="lrcLines"
        :active="isPlayingThis"
        @seek="(t) => player.seek(t)"
      />
      <div v-else class="lyrics">{{ plainLyrics }}</div>
    </div>

    <!-- en el celular la ficha se abre para leer: sin nada que leer, se dice
         (quedaba la pantalla vacía bajo el título, como si no hubiera cargado) -->
    <p v-if="isMobileApp && !sheet && !song.lyrics && !song.lyrics_synced" class="m-no-lyrics">
      Esta canción no trae letra ni acordes. Se ponen en DanPlay de la PC (en su ficha) y viajan con
      la pista: vuelve a llevarla al celular para verlos aquí.
    </p>
  </aside>

  <DetailsEmpty v-else />
</template>
