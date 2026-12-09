<script setup>
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { notify } from '../composables/useNotices.js'
import { useDownloads } from '../composables/useDownloads.js'
import { usePlayback } from '../composables/usePlayback.js'
import { ask } from '../composables/useDialog.js'
import { api, errorMessage, JOBS } from '../api.js'
import { formatDuration } from '../utils/format.js'
import { chooseDownloadFolder, ensureDownloadFolder } from '../utils/downloadFolder.js'
import Icon from './Icon.vue'
import TextField from './ui/TextField.vue'
import SelectField from './ui/SelectField.vue'
import ToggleField from './ui/ToggleField.vue'
import Card from './ui/Card.vue'
import JobProgress from './ui/JobProgress.vue'
import { useYoutubeSession, hasSession } from '../composables/useYoutubeSession.js'

const props = defineProps({
  /** con qué búsqueda abrir (p. ej. una canción de una lista que ya no está) */
  initial: { type: String, default: '' }
})
const emit = defineEmits(['reload'])

const query = ref('')
const quality = ref(localStorage.getItem('danplay.ytQuality') || 'high')
const fileIt = ref(localStorage.getItem('danplay.ytFileIt') !== '0')
const results = ref(Number(localStorage.getItem('danplay.ytResults') || 5))

// El estado de la descarga es de toda la app (lo comparte con el chat y con
// la barra lateral): aqui solo se lee y se arranca.
const downloads = useDownloads()
const status = downloads.state // lo que devuelve /api/youtube
const preview = ref(null) // lo que se bajaria
const looking = ref(false)
const error = ref('')
const askAgain = ref(null) // la que ya tienes y preguntamos si bajar igual
// Una Drum Cam, un tutorial, una secuencia: entra en Artistas/ como todas y
// aqui se ofrece llevarla a su carpeta. Solo se sugiere (`names.video_kind`):
// el titulo puede engañar, y la persona decide.
const suggest = ref(null)
const moving = ref(0) // la que se esta moviendo
// Donde se guarda lo que se baja: se pregunta la primera vez y aqui se ve
// (y se cambia).
const folder = ref(null)
async function loadFolder() {
  try {
    folder.value = await api.downloadFolder()
  } catch {
    folder.value = null
  }
}
async function changeFolder() {
  if (await chooseDownloadFolder(folder.value || {})) await loadFolder()
}
const history = ref([])
const historyTotal = ref(0)
// El historial se trae por tandas: la lista tiene scroll a partir de una
// docena, y «Cargar mas» trae las siguientes. Paginar era mas botones para lo
// mismo.
const PAGE = 30

// Lo descargado se puede poner a sonar desde aqui mismo, y pararlo.
const player = usePlayback()
const playingId = computed(() => player.track.value?.id ?? null)
const historyIcon = (id) => (playingId.value === id && player.playing.value ? 'pause' : 'play')
const historyTitle = (id) =>
  playingId.value !== id ? 'Reproducir' : player.playing.value ? 'Pausar' : 'Reanudar'
async function playFromHistory(id) {
  if (!id) return
  if (playingId.value === id) return player.toggle()
  try {
    const song = await api.song(id)
    player.setQueue([song], song.id, { kind: 'downloads', label: 'Descargas' })
  } catch (e) {
    notify('No se pudo poner: ' + errorMessage(e))
  }
}

const SOURCE_LABEL = { manual: 'a mano', assistant: 'asistente' }
const when = (at) => {
  if (!at) return ''
  const d = new Date(at * 1000)
  const today = new Date()
  const sameDay = d.toDateString() === today.toDateString()
  return sameDay
    ? d.toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' })
    : d.toLocaleDateString('es', { day: '2-digit', month: 'short' }) +
        ' ' +
        d.toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' })
}

async function loadHistory(more = false) {
  try {
    const offset = more ? history.value.length : 0
    const r = await api.downloadHistory(PAGE, offset)
    history.value = more ? history.value.concat(r.items || []) : r.items || []
    historyTotal.value = r.total || 0
  } catch {
    /* el nucleo aun no responde */
  }
}

// Como en un navegador: se puede vaciar, pero no mientras baja algo, que lo
// que esta entrando se apunta ahi al terminar.
async function clearHistory() {
  if (running.value) return
  const ok = await ask({
    kind: 'confirm',
    title: 'Vaciar el historial de descargas',
    message: 'Se borra la lista de lo descargado. Las canciones no se tocan.',
    okLabel: 'Vaciar'
  })
  if (!ok) return
  try {
    await api.clearDownloadHistory()
    await loadHistory()
    notify('Historial vaciado', 'ok')
  } catch (e) {
    notify('No se pudo vaciar: ' + errorMessage(e))
  }
}
const QUALITIES = [
  { v: 'high', n: 'Alta', note: '320 kbps' },
  { v: 'medium', n: 'Media', note: '192 kbps' },
  { v: 'variable', n: 'Variable', note: 'VBR, la mejor relación tamaño/calidad' }
]
const HOW_MANY = [1, 3, 5, 10, 20].map((n) => ({ v: n, n: String(n) }))

// El nucleo publica `active`. Antes esto miraba `running`, que no existe, asi
// que la barra nunca salia y el boton nunca se bloqueaba.
const running = computed(() => !!status.active)
const ready = computed(() => !!status.available)
// mientras baja no se toca nada: ni el enlace, ni la calidad, ni el archivado
const locked = computed(() => running.value || !ready.value)

const isSearch = computed(() => {
  const t = query.value.trim().toLowerCase()
  return !!t && !t.startsWith('http://') && !t.startsWith('https://')
})

const done = computed(() => status.results || [])

// sin sesión de YouTube, tras varias seguidas pide «no eres un robot»
const yt = useYoutubeSession()
const noSession = computed(() => !!yt.session.value && !hasSession(yt.session.value))

const PHASES = {
  // yt-dlp no viaja con la app: la primera descarga lo instala antes
  installing: 'Instalando yt-dlp',
  starting: 'Preparando',
  downloading: 'Bajando',
  converting: 'Convirtiendo a mp3',
  filing: 'Identificando y archivando',
  waiting: 'YouTube pidió una pausa: reintento en un momento',
  done: 'Terminado',
  canceled: 'Cancelado'
}

async function showPreview() {
  const q = query.value.trim()
  if (!q) return
  looking.value = true
  error.value = ''
  preview.value = null
  try {
    const r = await api.youtubeInfo(q, results.value)
    if (r.ok) preview.value = r
    else error.value = r.reason || 'no se encontro nada'
  } catch (e) {
    error.value = String(e).replace(/^Error:\s*/, '')
  } finally {
    looking.value = false
  }
}

/** `what` y `force` permiten relanzar una concreta como repetida. */
async function startDownload(what = null, force = false) {
  const q = (what ?? query.value).trim()
  if (!q || running.value) return
  // la primera vez, donde guardarlo; sin carpeta no se baja nada
  const ready = await ensureDownloadFolder()
  await loadFolder()
  if (!ready) return
  error.value = ''
  askAgain.value = null
  localStorage.setItem('danplay.ytQuality', quality.value)
  localStorage.setItem('danplay.ytFileIt', fileIt.value ? '1' : '0')
  localStorage.setItem('danplay.ytResults', String(results.value))
  try {
    await api.youtubeDownload({
      query: q,
      quality: quality.value,
      file_it: fileIt.value,
      results: force ? 1 : results.value,
      force
    })
    preview.value = null
    downloads.wake() // que la barra aparezca al momento
  } catch (e) {
    error.value = String(e).replace(/^Error:\s*/, '')
  }
}

function dropSuggestion(r) {
  const rest = (suggest.value || []).filter((x) => x !== r)
  suggest.value = rest.length ? rest : null
}

async function moveTo(r) {
  moving.value = r.id
  try {
    await api.moveSong(r.id, r.kind.category)
    notify(`Movida a ${r.kind.folder}`, 'ok')
    dropSuggestion(r)
    emit('reload')
  } catch (e) {
    notify('No se pudo mover: ' + errorMessage(e))
  } finally {
    moving.value = 0
  }
}

async function cancelDownload() {
  try {
    await api.youtubeCancel()
  } catch {
    /* da igual: ya habra terminado */
  }
}

// ---- yt-dlp
// Es lo que baja de YouTube, y YouTube cambia a menudo: el que viaja dentro
// de la app se queda viejo y empieza a fallar. Se puede traer el mas nuevo
// sin reinstalar nada (una tarea larga del nucleo), y se avisa si falta el
// motor de JavaScript que YouTube ya exige.
const updating = ref(false)
const ytJob = ref(null)
const noJsRuntime = computed(() => status.known && status.js_runtime === null)
async function updateYtdlp() {
  updating.value = true
  ytJob.value = null
  try {
    const r = await api.runJob(() => api.youtubeUpdate(), JOBS.ytdlp, {
      onProgress: (j) => (ytJob.value = j)
    })
    notify(
      r?.updated
        ? `yt-dlp actualizado: ${r.previous || '?'} → ${r.version}`
        : `yt-dlp ya estaba al día (${r?.version || status.version})`,
      'ok'
    )
    await downloads.refresh()
  } catch (e) {
    notify('No se pudo actualizar yt-dlp: ' + errorMessage(e))
  } finally {
    updating.value = false
    ytJob.value = null
  }
}

// Al terminar una descarga (esta o la del asistente): la biblioteca ha
// cambiado y hay que contar como fue.
const stopFollowing = downloads.onFinished((s) => {
  // lo que la paró entera (sin red no se puede instalar yt-dlp): dicho
  // debajo del enlace, que «1 sin suerte» no explica nada
  if (s.error) error.value = s.error
  const results = s.results || []
  const ok = results.filter((r) => r.ok).length
  const already = results.filter((r) => r.already_there).length
  const failed = results.filter((r) => !r.ok && !r.already_there).length
  if (ok) emit('reload')
  const parts = []
  if (ok) parts.push(`${ok} descargada${ok > 1 ? 's' : ''}`)
  if (already) parts.push(`${already} ya la tenias`)
  if (failed) parts.push(`${failed} sin suerte`)
  if (parts.length) notify(parts.join(' · '), ok ? 'ok' : 'info')
  // si hubo repetidas, se ofrece bajarlas igualmente
  const rep = results.filter((r) => r.already_there && r.url)
  askAgain.value = rep.length ? rep : null
  const kinds = results.filter((r) => r.ok && r.id && r.kind)
  suggest.value = kinds.length ? kinds : null
  loadHistory() // el asistente tambien escribe aqui
})

/** La búsqueda con la que se abrió: puesta, y ya buscando qué bajar. */
function lookUp(q) {
  if (!q || running.value) return
  query.value = q
  showPreview()
}
watch(
  () => props.initial,
  (q) => lookUp(q)
)

onMounted(async () => {
  await downloads.refresh()
  lookUp(props.initial)
  await Promise.all([loadHistory(), loadFolder()])
})
onUnmounted(stopFollowing)
</script>

<template>
  <div class="page">
    <h2>Descargas</h2>
    <div class="desc">
      Pega el enlace de un video o de una lista de YouTube, o escribe lo que buscas. DanPlay baja el
      audio, lo pasa a mp3 con su caratula y lo archiva por artista igual que todo lo demas.
    </div>

    <!-- En una ventana ancha, lado a lado: lo que se baja, yt-dlp y el
         historial (dos columnas, y tres en un monitor grande); sin sitio, una
         debajo de otra en este mismo orden (responsive.css). -->
    <div class="page-cols">
      <div class="page-col">
        <div v-if="status.known && !ready" class="card">
          <h3>Falta una pieza</h3>
          <div class="note">{{ status.reason }}</div>
          <div class="hint">Mientras tanto el resto de DanPlay funciona igual.</div>
        </div>

        <Card title="Que quieres bajar">
          <div class="note">
            Un enlace trae exactamente ese video o esa lista. Si escribes texto suelto, se busca en
            YouTube.
          </div>

          <TextField
            v-model="query"
            width="100%"
            icon="search"
            :disabled="locked"
            placeholder="https://youtu.be/…  ·  o:  barak sera llena la tierra"
            @enter="startDownload()"
          />

          <div class="dl-options">
            <SelectField
              v-model="quality"
              label="Calidad"
              :options="QUALITIES"
              :disabled="locked"
              width="220px"
            />
            <SelectField
              v-if="isSearch"
              v-model="results"
              label="Cuantos traer"
              :options="HOW_MANY"
              :disabled="locked"
              width="120px"
            />
          </div>

          <ToggleField
            v-model="fileIt"
            :disabled="locked"
            title="Archivar al terminar"
            hint="Identifica la canción, limpia el nombre y la deja en Artistas/.
                         Si lo apagas, se queda en Entrada/ para que la revises tu."
          />

          <div v-if="folder" class="dl-folder">
            <Icon n="folder" :t="13" />
            <span v-if="folder.ready"
              >Se guarda en <span class="mono">{{ folder.path }}</span></span
            >
            <span v-else>La primera vez que descargues te pregunto dónde guardarlo.</span>
            <button class="btn mini" :disabled="locked" @click="changeFolder">
              {{ folder.ready ? 'Cambiar' : 'Elegir ahora' }}
            </button>
          </div>

          <div v-if="noSession" class="dl-folder">
            <Icon n="key" :t="13" />
            <span
              >Sin tu sesión de YouTube, tras varias seguidas pide confirmar que no eres un
              robot.</span
            >
            <button v-if="yt.canSignIn" class="btn mini" @click="yt.signIn()">
              Entrar en YouTube…
            </button>
          </div>

          <div class="btn-row" style="margin-top: 12px">
            <button
              class="btn primary"
              :disabled="locked || !query.trim()"
              style="gap: 7px"
              @click="startDownload()"
            >
              <Icon n="download" :t="15" />
              {{ running ? 'Bajando…' : 'Descargar' }}
            </button>
            <button class="btn" :disabled="locked || !query.trim() || looking" @click="showPreview">
              {{ looking ? 'Mirando…' : 'Ver que se bajaria' }}
            </button>
            <button v-if="running" class="btn" @click="cancelDownload">Cancelar</button>
          </div>

          <div v-if="running" class="hint">
            Mientras baja no se puede cambiar el enlace ni las opciones.
          </div>
          <div v-if="noJsRuntime" class="hint warn-text">
            <Icon n="warning" :t="13" /> Sin motor de JavaScript algunas descargas pueden fallar:
            mira «yt-dlp», abajo.
          </div>
          <div v-if="error" class="hint" style="color: var(--red); font-style: normal">
            {{ error }}
          </div>
        </Card>

        <!-- en marcha -->
        <Card v-if="running">
          <template #title>
            <h3>
              {{ PHASES[status.phase] || 'Trabajando' }}
              <span v-if="status.total > 1" class="chip" style="margin-left: 8px">
                {{ status.index }} de {{ status.total }}</span
              >
            </h3>
          </template>
          <div class="dl-current">{{ status.name || '…' }}</div>
          <div class="track" style="cursor: default">
            <div class="track-fill" :style="{ width: (status.percent || 0) + '%' }"></div>
          </div>
          <div class="dl-pct">
            <span class="mono">{{ (status.percent || 0).toFixed(0) }}%</span>
            <span class="sub">{{ PHASES[status.phase] || '' }}</span>
          </div>
        </Card>

        <!-- ya la tienes: preguntar si bajarla igualmente -->
        <div v-if="askAgain && !running" class="card dl-dup">
          <h3><Icon n="warning" :t="15" /> Esa ya la tienes</h3>
          <div v-for="(r, i) in askAgain" :key="i" class="dl-result">
            <strong>{{ r.title }}</strong>
            <div v-for="m in r.matches" :key="m.id" class="hint">
              en tu biblioteca: {{ m.artist ? m.artist + ' — ' : '' }}{{ m.title }}
            </div>
            <div class="btn-row" style="margin-top: 9px">
              <button class="btn" :disabled="locked" @click="startDownload(r.url, true)">
                Descargar igualmente como repetida
              </button>
              <button class="btn mini" @click="askAgain = null">No, dejalo</button>
            </div>
          </div>
          <div class="hint">
            La copia se guarda con el sufijo « - r» para que puedas compararlas y borrar la que no
            quieras desde Duplicados.
          </div>
        </div>

        <!-- una Drum Cam, un tutorial, una secuencia: ¿a su carpeta? -->
        <div v-if="suggest && !running" class="card dl-kind">
          <h3><Icon n="folder" :t="15" /> ¿A su carpeta?</h3>
          <div v-for="r in suggest" :key="r.id" class="dl-result">
            <strong>{{ r.artist ? r.artist + ' — ' : '' }}{{ r.song || r.title }}</strong>
            <div class="hint">Parece {{ r.kind.what }}: ¿moverla a {{ r.kind.folder }}?</div>
            <div class="btn-row" style="margin-top: 9px">
              <button class="btn" :disabled="!!moving" @click="moveTo(r)">
                Mover a {{ r.kind.folder }}
              </button>
              <button class="btn mini" :disabled="moving === r.id" @click="dropSuggestion(r)">
                No, déjala en Artistas
              </button>
            </div>
          </div>
        </div>

        <!-- lo que se bajaria -->
        <Card v-if="preview && !running" note="Todavía no se ha bajado nada.">
          <template #title>
            <h3>
              {{ preview.name || 'Resultados' }}
              <span class="chip" style="margin-left: 8px">{{ preview.items.length }}</span>
            </h3>
          </template>
          <div v-for="t in preview.items" :key="t.id" class="dl-row">
            <span class="dl-title">{{ t.title }}</span>
            <span class="sub">{{ t.channel }}</span>
            <span class="mono sub dl-dur">{{ formatDuration(t.duration) }}</span>
          </div>
        </Card>
      </div>

      <div class="page-col page-col-split">
        <div class="page-col">
          <!-- yt-dlp: que version se usa, traer la nueva y el motor de JavaScript -->
          <Card
            title="yt-dlp"
            note="Es lo que baja de YouTube. YouTube cambia a menudo y una versión vieja deja de poder bajar."
          >
            <div class="setting-row">
              <div>
                <div>
                  Versión en uso: <span class="mono yt-version">{{ status.version || '—' }}</span>
                </div>
                <div
                  v-if="status.bundled_version && status.bundled_version !== status.version"
                  class="hint"
                >
                  La que trae DanPlay es la <span class="mono">{{ status.bundled_version }}</span
                  >.
                </div>
              </div>
              <button
                type="button"
                class="btn"
                :disabled="updating || running"
                :title="
                  running
                    ? 'Cuando termine lo que está bajando'
                    : 'Traer la versión más nueva de yt-dlp'
                "
                @click="updateYtdlp"
              >
                <Icon n="refresh" :t="14" /> {{ updating ? 'Actualizando…' : 'Actualizar yt-dlp' }}
              </button>
            </div>
            <div
              v-if="status.known && !status.version && !updating && !running"
              class="hint yt-missing"
            >
              Todavía no está: se instala solo (unos 38 MB) la primera vez que bajes algo, o ahora
              con «Actualizar yt-dlp».
            </div>
            <JobProgress v-if="updating" :job="ytJob" label="trayendo el yt-dlp más nuevo…" />
            <div v-if="noJsRuntime" class="hint warn-text yt-js">
              <Icon n="warning" :t="13" />
              {{
                status.js_runtime_hint ||
                'Falta un motor de JavaScript (Deno, Node, Bun o QuickJS): YouTube lo exige y sin él algunas descargas fallan.'
              }}
            </div>
            <div v-else-if="status.js_runtime" class="hint">
              Motor de JavaScript: <span class="mono">{{ status.js_runtime }}</span>
            </div>
          </Card>
        </div>

        <div class="page-col">
          <!-- historial: aqui cae todo, del boton y del asistente. Siempre a la
         vista (antes habia una tarjeta de «Resultado» aparte que decia lo
         mismo). Cada fila se puede poner a sonar y parar desde aqui. -->
          <Card v-if="historyTotal || done.length">
            <template #title>
              <h3 style="display: flex; align-items: center; gap: 8px">
                Historial
                <span class="chip">{{ historyTotal }}</span>
                <button
                  class="btn mini"
                  style="margin-left: auto"
                  :disabled="running"
                  :title="
                    running
                      ? 'Cuando termine lo que está bajando'
                      : 'Borrar la lista de lo descargado'
                  "
                  @click="clearHistory"
                >
                  Vaciar
                </button>
              </h3>
            </template>
            <div class="note">
              Queda registrado todo lo que se baja, tanto desde aquí como cuando se lo pides al
              asistente.
            </div>

            <div class="hist">
              <div
                v-for="h in history"
                :key="h.id"
                class="hist-row"
                :class="{ sounding: playingId === h.song_id }"
              >
                <button
                  v-if="h.song_id && h.ok"
                  class="row-go hist-play"
                  :title="historyTitle(h.song_id)"
                  @click="playFromHistory(h.song_id)"
                >
                  <Icon :n="historyIcon(h.song_id)" :t="12" />
                </button>
                <span v-else class="hist-play-gap"></span>
                <span class="badge" :class="h.ok ? 'ok' : h.already ? '' : 'bad'">
                  {{ h.ok ? 'bajada' : h.already ? 'ya la tenias' : 'fallo' }}</span
                >
                <span class="hist-title" :title="h.target || h.reason || h.title">
                  {{ h.artist ? `${h.artist} — ${h.song}` : h.title || h.query }}</span
                >
                <span class="hist-src" :title="'Pedida ' + (SOURCE_LABEL[h.source] || h.source)">
                  {{ SOURCE_LABEL[h.source] || h.source }}</span
                >
                <span class="mono hist-when">{{ when(h.at) }}</span>
              </div>
              <div v-if="!history.length" class="hint">Todavía no se ha bajado nada.</div>
            </div>
            <div v-if="history.length < historyTotal" class="btn-row" style="margin-top: 8px">
              <button class="btn mini" @click="loadHistory(true)">
                Cargar mas ({{ historyTotal - history.length }} antes)
              </button>
            </div>
          </Card>
        </div>
      </div>
    </div>
  </div>
</template>
