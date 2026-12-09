<script setup>
import { ref, computed, onMounted } from 'vue'
import { api, app, pickFolder, errorMessage, JOBS, inTauri } from '../api.js'
import { addFolder } from '../utils/folders.js'
import { chooseDownloadFolder } from '../utils/downloadFolder.js'
import { usePreferences } from '../composables/usePreferences.js'
import { usePlayback, CROSSFADES } from '../composables/usePlayback.js'
import { notify } from '../composables/useNotices.js'
import { ask, tell } from '../composables/useDialog.js'
import { useSeparation } from '../composables/useSeparation.js'
import { useAiSetup } from '../composables/useAiSetup.js'
import { formatAgo, formatGigabytes } from '../utils/format.js'
import { DENSITIES, KIND_LABEL, allThemes, deleteCustomTheme } from '../themes.js'
import ThemeEditor from './ThemeEditor.vue'
import AiProviderModal from './AiProviderModal.vue'
import Icon from './Icon.vue'
import Loading from './ui/Loading.vue'
import TextField from './ui/TextField.vue'
import SelectField from './ui/SelectField.vue'
import ToggleField from './ui/ToggleField.vue'
import Card from './ui/Card.vue'
import JobProgress from './ui/JobProgress.vue'
import YoutubeSession from './YoutubeSession.vue'

const status = ref(null)
const settings = ref({})
const folders = ref({ folders: [], exclusions: [], always_excluded: [] })
const convertibles = ref(null)
const newPath = ref('')
const newPattern = ref('')
const busy = ref('')
/** Cómo va la tarea larga en marcha (analizar o convertir), según el núcleo. */
const job = ref(null)
const fingerprintKey = ref('')
// «tengo la clave puesta» y «la clave funciona» no son lo mismo: esto hace la
// llamada mas barata posible contra el proveedor para saberlo de verdad, y
// de paso comprueba que el modelo de conversacion sabe usar herramientas.
const checkingKey = ref(false)
const keyState = ref(null)
// El proveedor de IA se elige en un modal aparte: son sesenta y pico
// servicios con sus campos, y aqui solo se enseña cual esta en uso y los
// que ya estan configurados, para saltar entre ellos con un clic. Lo mismo
// que ofrece el asistente en su panel de opciones (useAiSetup).
const {
  aiInfo,
  aiModal,
  aiInitial,
  aiProfiles,
  activeAi,
  loadAi,
  openAi,
  afterAiSaved,
  activateAi,
  tryingFree,
  freeResult,
  tryFree: tryAiFree
} = useAiSetup({
  onSaved: async () => {
    keyState.value = null
    settings.value = await api.settings()
    status.value = await api.status()
  }
})
// Lo que gasta la IA (tokens y coste segun el catalogo): hoy y este mes.
const usage = ref(null)
async function loadUsage() {
  try {
    usage.value = await api.aiUsage()
  } catch {
    usage.value = null
  }
}
function money(v) {
  if (v == null) return '—'
  if (v === 0) return '$0'
  return '$' + (v < 0.01 ? v.toFixed(4) : v.toFixed(2)).replace('.', ',')
}
function tokens(u) {
  const n = (u?.prompt || 0) + (u?.completion || 0)
  return n >= 1_000_000
    ? (n / 1e6).toFixed(1).replace('.', ',') + ' M'
    : n >= 1000
      ? (n / 1000).toFixed(1).replace('.', ',') + ' k'
      : String(n)
}
async function setFallback(v) {
  try {
    aiInfo.value = await api.aiFallback(v)
  } catch (e) {
    notify(errorMessage(e))
  }
}
// el tope mensual: solo avisa (en Ajustes y en el chat), no corta la IA
const budgetDraft = ref('')
async function saveBudget() {
  const v = Number(String(budgetDraft.value).replace(',', '.')) || 0
  try {
    usage.value = await api.aiBudget(v)
    budgetDraft.value = ''
  } catch (e) {
    notify(errorMessage(e))
  }
}

// «Probar gratis, sin clave»: lo que dijo «Probar» deja de valer ya al
// empezar, no solo si sale bien
function tryFree() {
  keyState.value = null
  return tryAiFree()
}
async function removeAi(p) {
  const ok = await ask({
    kind: 'confirm',
    title: 'Quitar este proveedor',
    danger: true,
    message: `Se borra la clave y los ajustes de ${p.provider_name}.`,
    okLabel: 'Quitar'
  })
  if (!ok) return
  try {
    await afterAiSaved(await api.aiDeleteProfile(p.id))
  } catch (e) {
    notify(errorMessage(e))
  }
}
// Si el sistema abre las canciones con DanPlay. Se pregunta al entrar y
// despues de pedirlo: es un ajuste del SISTEMA, no nuestro, y puede haberlo
// cambiado otro programa desde fuera.
const player = ref(null)
const claiming = ref(false)

async function checkKey() {
  checkingKey.value = true
  keyState.value = null
  try {
    keyState.value = await api.checkAi()
  } catch (e) {
    keyState.value = { ok: false, reason: errorMessage(e) }
  } finally {
    checkingKey.value = false
  }
}
const folderNotice = ref(null)
const editor = ref(null) // null | '' (isNew) | key (editar)
const catalog = ref(allThemes())
// El tema y la densidad viven en las preferencias, no en props que suben y
// bajan por eventos hasta App.
const { theme, density } = usePreferences()

// El zoom automático de la interfaz (lo lleva Rust: ui_scale.rs). Solo en la
// app de escritorio: en el navegador manda el zoom del propio navegador.
const uiScale = ref(/** @type {{ auto: boolean, zoom: number } | null} */ (null))
async function loadUiScale() {
  if (!inTauri) return
  try {
    const [auto, zoom] = await app.uiScale()
    uiScale.value = { auto, zoom }
  } catch {
    uiScale.value = null
  }
}
async function setUiScale(/** @type {boolean} */ auto) {
  try {
    const zoom = await app.setUiScale(auto)
    uiScale.value = { auto, zoom }
  } catch (e) {
    notify(errorMessage(e))
  }
}
const uiScaleHint = computed(() => {
  const z = uiScale.value
  const now =
    z && z.auto && z.zoom > 1.001
      ? ` Ahora mismo, al ${Math.round(z.zoom * 100)} %.`
      : ' Con esta ventana no hace falta.'
  return (
    'Con una pantalla grande, todo se ve un poco más grande para que no quede chiquito: ' +
    'según el tamaño de la ventana, hasta un 30 % más. En una ventana como la de un portátil no cambia nada.' +
    now
  )
})

// Lo que se abre desde el explorador suena sin enseñar la ventana (open.rs).
// null: fuera de la app de escritorio, donde no aplica.
const openInBackground = ref(/** @type {boolean | null} */ (null))
async function loadOpenInBackground() {
  try {
    openInBackground.value = await app.openInBackground()
  } catch {
    openInBackground.value = null
  }
}
async function setOpenInBackground(/** @type {boolean} */ on) {
  try {
    openInBackground.value = await app.setOpenInBackground(on)
  } catch (e) {
    notify(errorMessage(e))
  }
}

// ---- separar en pistas: si se puede, lo bajado de cada modelo y la cola
const separation = useSeparation()
const sep = separation.state
/** Borra lo bajado del separador: se vuelve a bajar la próxima vez que se use. */
async function removeSeparator() {
  const ok = await ask({
    kind: 'confirm',
    title: 'Borrar el separador',
    message:
      `Libera ${separation.megabytes(sep.bytes)}. Las pistas ya separadas no se tocan; ` +
      'si vuelves a separar, se baja otra vez.',
    okLabel: 'Borrar'
  })
  if (!ok) return
  try {
    await api.removeSeparator()
    await separation.refresh()
    notify('Separador borrado', 'ok')
  } catch (e) {
    notify('No se pudo borrar: ' + errorMessage(e))
  }
}
/** En qué se guardan las pistas desde ahora (las ya separadas no cambian). */
async function saveStemsFormat(v) {
  await save('stems_format', v)
  await separation.refresh()
}
function afterSave(key) {
  catalog.value = allThemes()
  editor.value = null
  theme.value = key
}
async function removeTheme(key) {
  const ok = await ask({
    kind: 'confirm',
    title: 'Borrar el tema',
    danger: true,
    message: 'Se borrará este tema tuyo. Los del catálogo no se tocan.',
    okLabel: 'Borrar'
  })
  if (!ok) return
  deleteCustomTheme(key)
  catalog.value = allThemes()
  if (theme.value === key) theme.value = 'night'
}
const emit = defineEmits(['reindexed', 'changed'])

async function load() {
  status.value = await api.status()
  settings.value = await api.settings()
  folders.value = await api.folders()
  convertibles.value = await api.convertible()
  player.value = await app.defaultPlayer()
  // Consulta el catalogo de modelos en segundo plano si hace rato: asi el
  // apartado de IA abre ya con la lista de hoy.
  await loadAi()
  loadUsage()
  loadDownloadFolder()
}
onMounted(load)
onMounted(loadUiScale)
onMounted(loadOpenInBackground)

// Donde va lo descargado: se pregunta la primera vez que se baja algo, y
// aqui se ve y se cambia (utils/downloadFolder.js).
const downloadFolder = ref(null)
async function loadDownloadFolder() {
  try {
    downloadFolder.value = await api.downloadFolder()
  } catch {
    downloadFolder.value = null
  }
}
async function changeDownloadFolder() {
  if (!(await chooseDownloadFolder(downloadFolder.value || {}))) return
  await loadDownloadFolder()
  folders.value = await api.folders() // si era nueva, ya es de tus carpetas de musica
}

/** Pide que el sistema abra las canciones con DanPlay. */
async function claimDefault() {
  claiming.value = true
  try {
    player.value = await app.makeDefaultPlayer()
    if (player.value?.is_default) notify('Ya se abren con DanPlay')
    else if (player.value?.note) notify(player.value.note)
  } catch (e) {
    notify(errorMessage(e))
    // Puede haber cambiado a medias: se vuelve a preguntar al sistema en vez
    // de dejar en pantalla lo que creíamos antes de intentarlo.
    player.value = await app.defaultPlayer()
  } finally {
    claiming.value = false
  }
}

/** La clave de AcoustID: se guarda y la caja se vacía (nunca vuelve entera). */
async function saveFingerprintKey() {
  if (!fingerprintKey.value) return
  await save('fingerprint_key', fingerprintKey.value)
  fingerprintKey.value = ''
}

async function save(key, value) {
  settings.value[key] = value
  settings.value = await api.saveSettings({ [key]: value })
  status.value = await api.status()
}
async function browseFolder() {
  const r = await pickFolder('Añadir carpeta de música')
  if (r) {
    newPath.value = r
    await addNewFolder()
  }
}

// Los nombres de `action` los traduce `utils/folders.js`, que es el mismo
// codigo que usa la bienvenida. Aqui se comparaban con los nombres en
// castellano que la API dejo de usar, asi que no salia ningun aviso y el
// caso «parece una copia» vaciaba el campo sin añadir nada.
async function addNewFolder(force = false) {
  if (!newPath.value.trim()) return
  busy.value = 'folder'
  folderNotice.value = null
  try {
    const r = await addFolder(newPath.value, { force, scan: false })
    if (r.action === 'confirm' || r.action === 'error') {
      folderNotice.value = r
      return
    }
    folderNotice.value = r.action === 'added' ? null : r
    folders.value = await api.folders()
    newPath.value = ''
    notify(r.message, r.kind)
    emit('changed')
  } finally {
    busy.value = ''
  }
}

// Una carpeta que ya no está (se movió, o es un disco sin conectar): se le
// dice dónde está ahora y sus canciones vuelven con su id, sus listas y sus
// notas. Quitarla y añadir la nueva también funciona, pero esto lo dice claro.
async function relocate(from) {
  const to = await pickFolder('¿Dónde está ahora esta carpeta?')
  if (!to) return
  busy.value = 'folder'
  try {
    const r = await api.relocateFolder(from, to)
    folders.value = {
      folders: r.folders,
      exclusions: r.exclusions,
      always_excluded: r.always_excluded
    }
    notify(
      r.back
        ? `Encontrada: vuelven ${r.back} canciones con sus listas y sus notas`
        : 'Carpeta cambiada de sitio',
      'ok'
    )
    emit('changed')
  } catch (e) {
    notify('No se pudo: ' + errorMessage(e))
  } finally {
    busy.value = ''
  }
}

/** Deja de gestionar una carpeta (sus archivos no se tocan). */
async function removeFolder(path) {
  busy.value = 'folder'
  try {
    folders.value = await api.removeFolder(path)
    emit('changed')
  } catch (e) {
    notify('No se pudo quitar: ' + errorMessage(e))
  } finally {
    busy.value = ''
  }
}
async function addExclusion() {
  const pattern = newPattern.value.trim()
  if (!pattern) return
  try {
    folders.value = await api.addExclusion(pattern)
    newPattern.value = ''
  } catch (e) {
    notify('No se pudo omitir: ' + errorMessage(e))
  }
}
async function removeExclusion(pattern) {
  try {
    folders.value = await api.removeExclusion(pattern)
  } catch (e) {
    notify(errorMessage(e))
  }
}

// Analizar y convertir son tareas largas del núcleo: se arrancan y se va
// contando cómo van (ver api.runJob). Esperaban dentro de una sola petición
// y, pasado un minuto, el puente de Rust la cortaba con un error aunque el
// trabajo siguiera.
async function scan() {
  busy.value = 'scan'
  job.value = null
  try {
    const r = await api.runJob(() => api.scan(), JOBS.scan, { onProgress: (j) => (job.value = j) })
    status.value = await api.status()
    folders.value = await api.folders()
    notify(
      job.value?.message ? 'Análisis terminado: ' + job.value.message : 'Análisis terminado',
      'ok'
    )
    emit('reindexed', r)
  } catch (e) {
    notify('No se pudo analizar: ' + errorMessage(e))
  } finally {
    busy.value = ''
    job.value = null
  }
}
async function convert(dry_run) {
  busy.value = 'convert'
  job.value = null
  // OJO: la API lee `keep`, no `keepOne`. Con el nombre mal, «conservar el
  // original» se ignoraba siempre y los archivos de partida se borraban.
  const body = { dry_run, quality: settings.value.quality, keep: settings.value.keep_original }
  try {
    // en prueba contesta al momento; de verdad es una tarea larga
    const r = dry_run
      ? await api.convert(body)
      : await api.runJob(() => api.convert(body), JOBS.convert, {
          onProgress: (j) => (job.value = j)
        })
    tell(
      dry_run
        ? `Se convertirían ${r.converted} archivos`
        : `Convertidos ${r.converted}, fallos ${r.failures}`,
      { title: 'Conversión a mp3' }
    )
    convertibles.value = await api.convertible()
    if (!dry_run) emit('changed')
  } catch (e) {
    notify('No se pudo convertir: ' + errorMessage(e))
  } finally {
    busy.value = ''
    job.value = null
  }
}
const gb = formatGigabytes

// el fundido entre canciones (se guarda en el navegador y se manda a Rust)
const playback = usePlayback()
const crossfade = playback.crossfade
const CROSSFADE_OPTIONS = CROSSFADES.map((s) => ({
  v: s,
  n: s ? `${s} segundos` : 'Sin transición: una detrás de otra'
}))
// el clic de las canciones que no tienen su compás ajustado
const ACCENT_OPTIONS = [
  { v: 'accent', n: 'Acento en el «1» (como viene)' },
  { v: 'plain', n: 'Sin acento: todos los golpes iguales' }
]
</script>

<template>
  <div v-if="status" class="page">
    <h2>Ajustes</h2>
    <div class="desc">
      DanPlay · {{ status.stats.total }} canciones · {{ gb(status.stats.bytes) }} GB ·
      {{ Math.round(status.stats.seconds / 3600) }} horas
    </div>

    <!-- Las tarjetas, en tres grupos: en una ventana ancha van lado a lado
         (dos columnas, y tres en un monitor grande: el segundo grupo se abre
         en sus dos mitades); sin sitio son bloques y todo sigue en una
         columna, en este mismo orden (responsive.css). -->
    <div class="page-cols">
      <div class="page-col">
        <Card title="Apariencia" note="El tema se aplica al instante y se recuerda.">
          <!-- Cada tarjeta es un boton (elegir) y, si el tema es tuyo, dos mas
           al lado (editar, borrar): antes era un div pulsable con botones
           dentro, que con el teclado no se podia elegir. -->
          <div class="theme-grid" role="group" aria-label="Temas">
            <div
              v-for="(t, k) in catalog"
              :key="k"
              class="theme-card"
              :style="{ background: t.v.panel, borderColor: theme === k ? t.v.accent : t.v.border }"
            >
              <button
                type="button"
                class="theme-pick"
                :aria-pressed="theme === k"
                :title="'Usar el tema «' + t.name + '»'"
                @click="theme = k"
              >
                <span class="theme-swatches">
                  <span
                    v-for="(c, i) in [t.v.accent, t.v.text, t.v.muted, t.v.panel2]"
                    :key="i"
                    class="theme-swatch"
                    :style="{ background: c, borderColor: t.v.border2 }"
                  ></span>
                </span>
                <span
                  class="theme-name"
                  :style="{ color: t.v.text, fontWeight: theme === k ? 600 : 400 }"
                  >{{ t.name }}</span
                >
                <span v-if="!t.custom" class="theme-kind" :style="{ color: t.v.muted2 }">
                  {{ KIND_LABEL[t.kind] || t.kind }}</span
                >
              </button>
              <div v-if="t.custom" class="theme-actions">
                <button type="button" class="btn mini" @click="editor = k">Editar</button>
                <button type="button" class="btn mini" @click="removeTheme(k)">Borrar</button>
              </div>
            </div>
            <button type="button" class="theme-new" @click="editor = ''">
              <span style="font-size: 20px" aria-hidden="true">＋</span>
              <span style="font-size: 11.5px">Crear el mio</span>
            </button>
          </div>

          <ToggleField
            v-if="uiScale"
            :model-value="uiScale.auto"
            title="Agrandar la interfaz en pantallas grandes"
            :hint="uiScaleHint"
            @update:model-value="setUiScale"
          />

          <div style="display: flex; align-items: center; gap: 9px; margin-top: 13px">
            <SelectField
              :model-value="density"
              width="220px"
              label="Densidad de las listas"
              :options="Object.entries(DENSITIES).map(([k, d]) => ({ v: k, n: d.name }))"
              @update:model-value="(v) => (density = v)"
            />
          </div>
        </Card>

        <!-- con `key`: editar otro tema con el editor abierto lo empieza de nuevo
         con los colores de ese, en vez de guardarle los del anterior -->
        <ThemeEditor
          v-if="editor !== null"
          :key="editor || 'new'"
          :active-theme="theme"
          :editing="editor || null"
          @close="editor = null"
          @saved="afterSave"
        />

        <Card
          title="Reproducción"
          note="Al pasar de una canción a otra, la que se va baja mientras sube la siguiente. Con el clic del metrónomo o tramos puestos no se funden; al cambiar tú de canción, como mucho 2 segundos."
        >
          <SelectField
            :model-value="crossfade"
            width="260px"
            label="Transición entre canciones"
            :options="CROSSFADE_OPTIONS"
            @update:model-value="(v) => playback.setCrossfade(v)"
          />
          <ToggleField
            :model-value="playback.formants.value"
            title="Conservar el timbre de la voz al cambiar el tono"
            hint="Con el tono subido o bajado, la voz no suena a «ardilla» ni a «gigante». Cuesta un poco más de cálculo y solo cuenta con el tono cambiado; si algo suena raro, apágalo."
            @update:model-value="(v) => playback.setFormants(v)"
          />
        </Card>

        <Card
          title="Clic del metrónomo"
          note="Cómo suena el clic en las canciones que no tienen su compás ajustado. Lo que pongas en una canción, en el modo estudio, manda siempre; las que ya ajustaste no cambian."
        >
          <SelectField
            :model-value="playback.accentDefault.value ? 'accent' : 'plain'"
            width="260px"
            label="Acento del clic por defecto"
            :options="ACCENT_OPTIONS"
            @update:model-value="(v) => playback.setDefaultAccent(v === 'accent')"
          />
        </Card>

        <Card title="Atajos de teclado">
          <div
            style="display: grid; grid-template-columns: auto 1fr; gap: 5px 14px; font-size: 12px"
          >
            <span class="mono" style="color: var(--accent)">espacio</span
            ><span>reproducir / pausar</span>
            <span class="mono" style="color: var(--accent)">← →</span
            ><span>retroceder / avanzar 10 s (con Shift, 30 s)</span>
            <span class="mono" style="color: var(--accent)">↑ ↓</span><span>volumen</span>
            <span class="mono" style="color: var(--accent)">N / P</span
            ><span>siguiente / anterior</span>
            <span class="mono" style="color: var(--accent)">M</span><span>silenciar</span>
            <span class="mono" style="color: var(--accent)">S</span><span>aleatorio</span>
            <span class="mono" style="color: var(--accent)">R</span><span>repetir</span>
          </div>
        </Card>

        <Card
          title="Carpetas gestionadas"
          note="DanPlay analiza e indexa todo lo que haya dentro de estas carpetas."
        >
          <div
            v-if="folders.folders.length > 1"
            class="hint"
            style="margin-bottom: 9px; color: var(--amber)"
          >
            Si dos carpetas contienen la misma música, cada canción aparecerá dos veces.
          </div>
          <div v-for="c in folders.folders" :key="c.path" class="path-row">
            <span class="path" :title="c.path">{{ c.path }}</span>
            <span
              v-if="c.exists === false"
              class="badge"
              style="color: var(--amber)"
              title="Ya no está donde estaba: sus canciones quedan apartadas hasta que vuelva o le digas dónde está ahora"
            >
              no está</span
            >
            <span v-else class="badge">{{ c.n }} temas</span>
            <button
              v-if="c.exists === false"
              class="btn mini"
              :disabled="busy === 'folder'"
              @click="relocate(c.path)"
            >
              ¿Dónde está?
            </button>
            <button
              type="button"
              class="btn mini"
              :disabled="busy === 'folder'"
              @click="removeFolder(c.path)"
            >
              Quitar
            </button>
          </div>
          <div style="display: flex; gap: 8px; margin-top: 10px">
            <button
              class="btn"
              :disabled="busy === 'folder'"
              style="gap: 7px"
              @click="browseFolder"
            >
              <Icon n="folderOpen" :t="15" /> Examinar…
            </button>
            <TextField
              v-model="newPath"
              width="100%"
              icon="folder"
              placeholder="o escribe la ruta"
              @enter="addNewFolder()"
            />
            <button
              class="btn"
              :disabled="busy === 'folder' || !newPath.trim()"
              @click="addNewFolder()"
            >
              Agregar
            </button>
          </div>
          <div
            v-if="folderNotice"
            class="hint"
            :style="{ color: folderNotice.confirmable ? 'var(--amber)' : 'var(--muted)' }"
          >
            {{ folderNotice.message }}
            <div v-if="folderNotice.confirmable" class="btn-row" style="margin-top: 8px">
              <button class="btn mini" @click="addNewFolder(true)">Añadir igualmente</button>
              <button class="btn mini" @click="folderNotice = null">Cancelar</button>
            </div>
          </div>
          <div style="margin-top: 12px">
            <button type="button" class="btn primary" :disabled="busy === 'scan'" @click="scan">
              {{ busy === 'scan' ? 'Analizando…' : 'Analizar e indexar todo' }}
            </button>
            <JobProgress v-if="busy === 'scan'" :job="job" label="analizando la biblioteca…" />
          </div>
        </Card>

        <Card
          title="Carpetas omitidas"
          note="No se indexan. Util para material de trabajo o copias."
        >
          <div style="display: flex; gap: 6px; flex-wrap: wrap; margin-bottom: 10px">
            <button
              v-for="e in folders.exclusions"
              :key="e.pattern"
              type="button"
              class="chip x"
              :title="(e.note ? e.note + ' · ' : '') + 'Quitar de las omitidas'"
              :aria-label="'Dejar de omitir ' + e.pattern"
              @click="removeExclusion(e.pattern)"
            >
              {{ e.pattern }} ×
            </button>
            <span v-if="!folders.exclusions.length" style="color: var(--muted2); font-size: 12px">
              ninguna</span
            >
          </div>
          <div style="display: flex; gap: 8px; align-items: flex-end">
            <TextField
              v-model="newPattern"
              width="100%"
              placeholder="Secuencias  o  */Copias/*"
              aria-label="Carpeta o patrón que no se indexa"
              @enter="addExclusion"
            />
            <button type="button" class="btn" :disabled="!newPattern.trim()" @click="addExclusion">
              Omitir
            </button>
          </div>
          <div class="hint">Siempre omitidas: {{ (folders.always_excluded || []).join(', ') }}</div>
        </Card>
      </div>

      <div class="page-col page-col-split">
        <div class="page-col">
          <Card
            title="Formato de archivo"
            note="Unifica la biblioteca en mp3 cuando llega algo en otro formato."
          >
            <ToggleField
              :model-value="settings.convert_mp3"
              title="Convertir a mp3 al importar"
              hint="Si llega un .m4a, .flac, .ogg o .wma, se pasa a mp3 automaticamente"
              @update:model-value="(v) => save('convert_mp3', v)"
            />
            <ToggleField
              :model-value="settings.keep_original"
              title="Conservar el archivo original"
              hint="Ocupa el doble, pero no pierdes la fuente"
              @update:model-value="(v) => save('keep_original', v)"
            />
            <div style="margin-top: 11px">
              <SelectField
                :model-value="settings.quality"
                width="240px"
                label="Calidad"
                :options="[
                  { v: 'high', n: 'Alta', note: '320 kbps' },
                  { v: 'medium', n: 'Media', note: '192 kbps' },
                  { v: 'variable', n: 'Variable', note: 'V0, peso ajustado' }
                ]"
                @update:model-value="(v) => save('quality', v)"
              />
            </div>
            <div class="hint">
              Nunca se convierten: {{ status.never_convert.join(', ') }} — ahi los .wav son material
              de producción y comprimirlos sería perder calidad.
            </div>
            <div v-if="convertibles" style="margin-top: 12px">
              <div style="font-size: 12px; color: var(--muted); margin-bottom: 8px">
                {{ convertibles.total }} archivos en la biblioteca no son mp3
              </div>
              <div v-if="convertibles.total" class="btn-row">
                <button type="button" class="btn mini" :disabled="!!busy" @click="convert(true)">
                  Simular
                </button>
                <button type="button" class="btn mini" :disabled="!!busy" @click="convert(false)">
                  Convertir ahora
                </button>
              </div>
              <JobProgress v-if="busy === 'convert'" :job="job" label="convirtiendo a mp3…" />
            </div>
          </Card>

          <Card
            title="Carpeta de descargas"
            note="Donde va todo lo que bajas de YouTube, y lo que importas desde su Entrada/. Dentro se usan Artistas, Pistas, Secuencias, Tutoriales y Play Along y Entrada, y se crean las que falten."
          >
            <div class="dl-folder" style="margin-top: 0">
              <Icon n="folder" :t="13" />
              <span v-if="downloadFolder?.ready" class="mono">{{ downloadFolder.path }}</span>
              <span v-else>Sin elegir: se pregunta la primera vez que descargues.</span>
              <button class="btn" @click="changeDownloadFolder">
                {{ downloadFolder?.ready ? 'Cambiar…' : 'Elegir…' }}
              </button>
            </div>
          </Card>

          <Card
            title="Sesión de YouTube"
            note="Para bajar listas enteras seguidas: con tu sesión, YouTube no pide confirmar que no eres un robot."
          >
            <YoutubeSession />
          </Card>

          <Card
            title="Inteligencia artificial"
            note="Identifica lo que la huella acustica no logra, busca letra, acordes y datos, y es el asistente. Vale cualquier proveedor: OpenAI, Anthropic, Google Gemini, DeepInfra, OpenRouter, Ollama en tu equipo…"
          >
            <div class="ai-current">
              <span class="ai-current-ico"><Icon n="ai" :t="22" /></span>
              <div class="ai-current-txt">
                <strong v-if="activeAi">{{ activeAi.name }}</strong>
                <strong v-else>Sin proveedor elegido</strong>
                <span v-if="activeAi"
                  >conversación: <span class="mono">{{ activeAi.chat_model || '—' }}</span> ·
                  identificar: <span class="mono">{{ activeAi.model || '—' }}</span></span
                >
                <span v-else
                  >Elige uno y pega su clave; o usa un modelo en tu propio equipo, sin clave.</span
                >
              </div>
              <span class="badge" :class="settings.ai_ready ? 'ok' : 'bad'">
                {{ settings.ai_ready ? 'lista' : settings.ai_reason || 'sin configurar' }}</span
              >
              <div class="btn-row">
                <button v-if="activeAi" class="btn" @click="openAi(activeAi.id)">Ajustar…</button>
                <button class="btn primary" @click="openAi()">
                  {{ activeAi ? 'Cambiar…' : 'Elegir proveedor…' }}
                </button>
                <button v-if="!activeAi" class="btn" :disabled="tryingFree" @click="tryFree">
                  {{ tryingFree ? 'Buscando uno que responda…' : 'Probar gratis, sin clave' }}
                </button>
                <button v-else class="btn" :disabled="checkingKey" @click="checkKey">
                  {{ checkingKey ? 'Probando…' : 'Probar' }}
                </button>
              </div>
            </div>
            <div v-if="freeResult" class="key-state" :class="freeResult.ok ? 'ok' : 'bad'">
              <Icon :n="freeResult.ok ? 'check' : 'warning'" :t="14" />
              <span v-if="freeResult.ok"
                >Listo: {{ freeResult.name }} con
                <span class="mono">{{ freeResult.chat_model }}</span
                >, gratis y sin cuenta. Tiene límites y tus preguntas pasan por un servicio de
                terceros: para uso serio, pon tu clave o usa un modelo en tu equipo.</span
              >
              <span v-else>{{ freeResult.reason }}</span>
            </div>
            <div v-if="keyState" class="key-state" :class="keyState.ok ? 'ok' : 'bad'">
              <Icon :n="keyState.ok ? 'check' : 'warning'" :t="14" />
              <span v-if="keyState.ok"
                >Funciona · {{ keyState.model }} responde en {{ keyState.latency_ms }} ms
                <span v-if="keyState.tools_ok">
                  · el asistente puede usar {{ keyState.chat_model }}</span
                >
                <span v-else style="color: var(--amber)">
                  · {{ keyState.chat_model }}: {{ keyState.tools_reason }}</span
                >
              </span>
              <span v-else>{{ keyState.reason }}</span>
            </div>
            <div v-if="aiProfiles.length > 1" class="ai-profiles">
              <span
                v-for="p in aiProfiles"
                :key="p.id"
                class="ai-profile"
                :class="{ active: p.id === aiInfo.active }"
              >
                <button
                  type="button"
                  class="ai-profile-pick"
                  :aria-pressed="p.id === aiInfo.active"
                  :title="p.id === aiInfo.active ? 'en uso' : 'usar este'"
                  @click="activateAi(p.id)"
                >
                  <Icon v-if="p.id === aiInfo.active" n="check" :t="11" />
                  {{ p.provider_name }}
                </button>
                <button
                  class="field-btn"
                  type="button"
                  title="Ajustar"
                  :aria-label="'Ajustar ' + p.provider_name"
                  @click="openAi(p.id)"
                >
                  <Icon n="pencil" :t="11" />
                </button>
                <button
                  class="field-btn"
                  type="button"
                  title="Quitar"
                  :aria-label="'Quitar ' + p.provider_name"
                  @click="removeAi(p)"
                >
                  <Icon n="close" :t="11" />
                </button>
              </span>
            </div>
            <ToggleField
              :model-value="settings.ai_enabled"
              title="Usar IA"
              hint="Apagada, la app identifica solo por etiquetas y huella, y el asistente se calla"
              @update:model-value="(v) => save('ai_enabled', v)"
            />
            <ToggleField
              v-if="aiInfo"
              :model-value="aiInfo.fallback"
              title="Si el proveedor falla, usar los demás"
              :hint="
                aiInfo.fallbacks?.length
                  ? 'Caído, sin crédito o saturado: se responde con ' +
                    aiInfo.fallbacks.map((f) => f.name).join(', ') +
                    ' y se avisa'
                  : 'No hay otro configurado: añade uno (o el gratuito) y hará de respaldo'
              "
              @update:model-value="setFallback"
            />
            <div v-if="usage" class="ai-usage" :class="{ over: usage.over_budget }">
              <span
                ><strong>Hoy</strong> {{ usage.today.calls }} llamadas ·
                {{ tokens(usage.today) }} tokens · {{ money(usage.today.cost) }}</span
              >
              <span
                ><strong>Este mes</strong> {{ usage.month.calls }} llamadas ·
                {{ tokens(usage.month) }} tokens · {{ money(usage.month.cost) }}
                <span v-if="usage.budget"> de {{ money(usage.budget) }}</span>
                <span v-if="usage.over_budget" class="ai-over"> · pasado el tope</span></span
              >
              <span
                v-for="p in usage.by_provider || []"
                :key="p.provider"
                class="ai-usage-provider"
              >
                {{ p.provider }}: {{ p.calls }} llamadas · {{ money(p.cost) }}</span
              >
              <span v-if="usage.month.unpriced" class="hint" style="margin: 0"
                >{{ usage.month.unpriced }} llamadas sin precio conocido (no cuentan en el
                coste)</span
              >
              <span class="ai-budget">
                <TextField
                  v-model="budgetDraft"
                  type="number"
                  width="150px"
                  compact
                  :placeholder="usage.budget ? 'tope: ' + money(usage.budget) : 'sin tope'"
                  @enter="saveBudget"
                />
                <button
                  class="btn mini"
                  type="button"
                  :disabled="budgetDraft === ''"
                  @click="saveBudget"
                >
                  Avisar al pasar de $ al mes
                </button>
              </span>
            </div>
            <div style="display: flex; gap: 8px; align-items: flex-end; margin: 6px 0 10px">
              <TextField
                v-model="fingerprintKey"
                type="password"
                width="100%"
                label="Clave de AcoustID"
                :placeholder="
                  settings.fingerprint_key ? 'Guardada' : 'gratis en acoustid.org, opcional'
                "
                @enter="saveFingerprintKey"
              />
              <button class="btn" :disabled="!fingerprintKey" @click="saveFingerprintKey">
                Guardar
              </button>
            </div>
            <ToggleField
              :model-value="settings.write_tags"
              title="Escribir etiquetas dentro del archivo"
              hint="Estrellas, letra, portada y tono viajan con el mp3"
              @update:model-value="(v) => save('write_tags', v)"
            />
            <div v-if="aiInfo" class="hint">
              Catálogo de modelos (models.dev): {{ aiInfo.catalog_status.models }} modelos de
              {{ aiInfo.catalog_status.providers }} proveedores, comprobado
              {{ formatAgo(aiInfo.catalog_status.checked_at) }}. Se vuelve a consultar cada vez que
              abres el selector.
            </div>
          </Card>

          <AiProviderModal
            :open="aiModal"
            :initial="aiInitial"
            @close="aiModal = false"
            @saved="afterAiSaved"
          />
        </div>

        <div class="page-col">
          <Card
            v-if="player?.supported || openInBackground !== null"
            title="Abrir canciones con DanPlay"
            note="Para que al abrir una canción desde el explorador de archivos suene aquí."
          >
            <ToggleField
              v-if="openInBackground !== null"
              :model-value="openInBackground"
              title="Sonar sin abrir el reproductor"
              hint="Al abrir una canción desde fuera, suena sin que salga la ventana: la controlas desde el icono de la bandeja o los botones de música del sistema. Sin icono en la bandeja, la ventana sale igual."
              @update:model-value="setOpenInBackground"
            />
            <div v-if="player?.supported" class="setting-row">
              <div>
                <div>
                  {{
                    player.is_default
                      ? 'Las canciones se abren con DanPlay.'
                      : 'Ahora mismo las abre otro programa.'
                  }}
                </div>
                <div v-if="!player.direct" class="hint">
                  Windows no deja que un programa se ponga solo: DanPlay queda en «Abrir con» y el
                  último clic lo das tú en Ajustes.
                </div>
                <div v-else-if="player.is_default" class="hint">
                  Puedes volver a cambiarlo desde los ajustes de tu escritorio.
                </div>
              </div>
              <button
                class="btn"
                :disabled="claiming || (player.is_default && player.direct)"
                @click="claimDefault"
              >
                {{
                  claiming
                    ? 'un momento…'
                    : player.is_default
                      ? player.direct
                        ? 'Ya está puesto'
                        : 'Volver a Ajustes'
                      : 'Abrirlas con DanPlay'
                }}
              </button>
            </div>
            <div v-if="player?.note" class="hint">{{ player.note }}</div>
          </Card>

          <Card
            title="Pistas separadas"
            note="Batería, voces, bajo… cada una aparte, para callar o dejar sola la que quieras en el modo estudio."
          >
            <template v-if="sep.known">
              <div v-if="!sep.ok" class="hint" style="color: var(--amber)">
                No se puede separar en este equipo: {{ sep.reason }}.
              </div>
              <template v-else>
                <div class="path-row">
                  <span class="path">Separador · Demucs v4, en dos pasadas</span>
                  <span class="badge" :class="sep.installed ? 'ok' : ''">
                    {{ sep.installed ? 'bajado' : 'sin bajar' }} ·
                    {{ separation.megabytes(sep.bytes) }}</span
                  >
                  <button
                    v-if="sep.bytes > sep.pending"
                    type="button"
                    class="btn mini"
                    :disabled="separation.busy.value"
                    title="Borrar lo bajado del separador (se baja otra vez al usarlo)"
                    @click="removeSeparator"
                  >
                    Borrar
                  </button>
                </div>
                <div style="margin-top: 11px">
                  <SelectField
                    :model-value="settings.stems_format || 'flac'"
                    width="240px"
                    label="Guardar las pistas en"
                    :options="[
                      { v: 'flac', n: 'FLAC', note: 'sin pérdida' },
                      {
                        v: 'ogg',
                        n: 'Ogg Vorbis',
                        note: sep.ogg
                          ? 'unas 4 veces menos; suenan al momento'
                          : 'este ffmpeg no sabe hacerlo'
                      },
                      {
                        v: 'opus',
                        n: 'Opus',
                        note: sep.opus
                          ? 'unas 4 veces menos; hay que prepararlas la primera vez'
                          : 'este ffmpeg no sabe hacerlo'
                      }
                    ]"
                    @update:model-value="saveStemsFormat"
                  />
                </div>
                <div class="hint">
                  Se separa en tu equipo, sin internet (el separador se baja una vez, la primera que
                  se usa). En unos minutos tienes las pistas; después se mejoran la batería y el
                  bajo, sin cortar lo que suena. Solo salen las que están en la canción. Quedan en
                  <b>{{ sep.folder }}/</b> dentro de tu biblioteca: se abren con cualquier programa.
                </div>
                <div v-if="separation.busy.value" class="btn-row" style="margin-top: 8px">
                  <span class="hint" style="margin: 0">
                    {{ sep.message || 'Separando…' }}
                    <template v-if="sep.queue.length">
                      · {{ sep.queue.length }} en la cola</template
                    >
                  </span>
                  <button type="button" class="btn mini" @click="separation.cancel()">Parar</button>
                </div>
              </template>
            </template>
            <Loading v-else text="mirando el separador…" />
          </Card>

          <Card title="Sistema">
            <div style="display: flex; gap: 8px; flex-wrap: wrap; margin-top: 6px">
              <span class="badge" :class="status.ai ? 'ok' : 'bad'"
                >IA {{ status.ai ? status.provider || 'lista' : 'sin configurar' }}</span
              >
              <span class="badge" :class="status.rust ? 'ok' : 'bad'"
                >Rust {{ status.rust ? 'activo' : 'no compilado' }}</span
              >
              <span class="badge" :class="status.ffmpeg ? 'ok' : 'bad'">ffmpeg</span>
              <span class="badge" :class="status.fingerprint ? 'ok' : 'bad'">Huella acustica</span>
            </div>
            <div v-if="!status.fingerprint" class="hint">{{ status.fingerprint_reason }}</div>
            <div class="hint">Ajustes en {{ settings.settings_file }}</div>
          </Card>
        </div>
      </div>
    </div>
  </div>
  <div v-else class="page"><Loading text="cargando ajustes…" /></div>
</template>
