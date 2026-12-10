<script setup>
/**
 * La lista de canciones del celular, hecha para los dedos.
 *
 * - Doble toque en la canción: suena (o, con «Un toque la pone», un toque).
 * - Un toque: la elige y abre debajo sus botones grandes (sonar, estudiar,
 *   letra), para no tener que acertar en nada pequeño.
 * - La carátula es un botón de sonar.
 * - Mantener pulsado o el ⋮: el resto de opciones.
 *
 * El doble toque se cuenta a mano con los `click`: el WebView de Android no
 * siempre manda `dblclick` al tocar, y por eso en 1.26 no sonaba nada.
 *
 * Con `editing` (ordenar una lista) cada fila lleva subir, bajar y quitar.
 * Con `picking` (elegir varias) un toque marca o desmarca la canción.
 *
 * Las filas se pintan por tramos: las primeras, y más según se baja. Con la
 * música del teléfono hay miles de canciones, y pintarlas todas de golpe (cada
 * una con su carátula y sus botones) dejaba la lista parada varios segundos.
 * Y cada fila recuerda cómo quedó (`v-memo`): un toque (elegir, sonar,
 * pausar) repasa solo las que cambian, no las miles ya pintadas.
 */
import { ref, computed, watch, nextTick, onMounted, onUnmounted, useTemplateRef } from 'vue'
import Icon from '../components/Icon.vue'
import CoverArt from '../components/ui/CoverArt.vue'
import { formatDuration } from '../utils/format.js'

const props = defineProps({
  songs: { type: Array, required: true },
  selectedId: { type: Number, default: null },
  playingId: { type: Number, default: null },
  /** suena de verdad (no en pausa) */
  playing: Boolean,
  /** un toque pone la canción (si no, la elige y el doble toque la pone) */
  tapPlays: Boolean,
  editing: Boolean,
  /** se están eligiendo varias: un toque marca la canción */
  picking: Boolean,
  /** los ids de las elegidas */
  picked: { type: Array, default: () => [] },
  label: { type: String, default: 'Canciones' },
  /** cambia cuando la lista es OTRA (otra vista, otra búsqueda, otro orden) */
  resetKey: { type: String, default: '' }
})
const emit = defineEmits(['select', 'play', 'menu', 'study', 'lyrics', 'move', 'remove', 'pick'])

// ------------------------------------------------------- por tramos
/** Cuántas filas se pintan de entrada y cuántas más cada vez que se llega abajo. */
const STEP = 120
const limit = ref(STEP)
const shown = computed(() =>
  props.songs.length > limit.value ? props.songs.slice(0, limit.value) : props.songs
)
const more = useTemplateRef('more')
/** @type {IntersectionObserver | null} */
let watcher = null
function grow() {
  if (limit.value < props.songs.length) limit.value += STEP
}
onMounted(() => {
  // sin observador (un WebView muy viejo, las pruebas): todas, como antes
  if (typeof IntersectionObserver !== 'function') {
    limit.value = Infinity
    return
  }
  watcher = new IntersectionObserver(
    (entries) => {
      if (entries.some((e) => e.isIntersecting)) grow()
    },
    // antes de llegar: que al bajar deprisa no se vea el final
    { rootMargin: '600px 0px' }
  )
  watch(
    more,
    (el, old) => {
      if (old) watcher?.unobserve(old)
      if (el) watcher?.observe(el)
    },
    { immediate: true }
  )
})
onUnmounted(() => watcher?.disconnect())
// otra lista (otra vista, otra búsqueda, otro orden): otra vez desde arriba.
// No al cambiar `songs` sin más: marcar una favorita pone una lista nueva, y
// las filas de abajo desaparecerían bajo el dedo.
watch(
  () => props.label + '|' + props.resetKey,
  () => {
    if (limit.value !== Infinity) limit.value = STEP
  }
)

/**
 * Lleva la lista hasta esa canción (la que suena, al volver a su lista),
 * pintando antes las filas que falten.
 * @param {number} id
 */
async function reveal(id) {
  const i = props.songs.findIndex((c) => c.id === id)
  if (i < 0) return
  if (i >= limit.value) limit.value = i + STEP
  await nextTick()
  document.getElementById('m-song-' + id)?.scrollIntoView?.({ block: 'center' })
}
defineExpose({ reveal })

const isPicked = (c) => props.picked.includes(c.id)

const DOUBLE_MS = 330
const HOLD_MS = 480
let lastTap = { id: null, t: 0 }
let hold = null
let held = false
let startXY = null

function tap(song) {
  if (held) {
    held = false
    return
  }
  if (props.editing) return
  if (props.picking) return emit('pick', song)
  const now = Date.now()
  const double = lastTap.id === song.id && now - lastTap.t < DOUBLE_MS
  lastTap = double ? { id: null, t: 0 } : { id: song.id, t: now }
  if (double) {
    // el primer toque ya la eligió: el segundo la pone a sonar
    if (props.playingId !== song.id || !props.playing) emit('play', song)
    return
  }
  if (props.tapPlays && props.playingId !== song.id) emit('play', song)
  emit('select', song)
}

/** La carátula: sonar (o pausar), salvo que se acabe de mantener pulsada. */
function coverTap(song) {
  if (held) {
    held = false
    return
  }
  if (props.picking) return emit('pick', song)
  if (!props.editing) emit('play', song)
}

// mantener pulsado: las opciones (el WebView también manda `contextmenu`,
// pero no en todos los teléfonos, y a veces después de soltar)
function down(song, e) {
  if (props.editing || props.picking) return
  clearTimeout(hold)
  held = false
  startXY = [e.clientX, e.clientY]
  hold = setTimeout(() => {
    held = true
    navigator.vibrate?.(12)
    emit('menu', { clientX: startXY[0], clientY: startXY[1] }, song)
  }, HOLD_MS)
}
function move(e) {
  if (!startXY) return
  if (Math.abs(e.clientX - startXY[0]) > 10 || Math.abs(e.clientY - startXY[1]) > 10) {
    clearTimeout(hold)
  }
}
function up() {
  clearTimeout(hold)
  startXY = null
}
function context(song, e) {
  if (held || props.editing || props.picking) return
  clearTimeout(hold)
  held = true
  emit('menu', e, song)
}
onUnmounted(() => clearTimeout(hold))

/**
 * La canción de la que se pide la carátula: ninguna si ya se sabe que no
 * tiene (`cover: ''`, como todas las del teléfono y las pistas que vinieron
 * sin portada). Se pedía siempre, y cada fila eran dos peticiones para nada
 * (la dirección de siempre y la alternativa).
 */
const coverId = (c) => (c.cover === '' ? null : c.id)

function sub(c) {
  return [c.artist || '—', c.key, c.duration ? formatDuration(c.duration) : '']
    .filter(Boolean)
    .join(' · ')
}
</script>

<template>
  <ul class="m-songs" :class="{ 'm-picking': picking }" :aria-label="label">
    <li
      v-for="(c, i) in shown"
      :id="'m-song-' + c.id"
      :key="c.id"
      v-memo="[
        c,
        selectedId === c.id,
        playingId === c.id,
        playing && playingId === c.id,
        editing,
        picking,
        picking && isPicked(c),
        editing && i,
        editing && i === songs.length - 1
      ]"
      class="m-song-item"
      :class="{
        sel: selectedId === c.id && !editing && !picking,
        now: playingId === c.id,
        picked: picking && isPicked(c)
      }"
    >
      <!-- la fila entera es la zona de toque; los botones de dentro paran el suyo -->
      <!-- eslint-disable-next-line vuejs-accessibility/click-events-have-key-events, vuejs-accessibility/no-static-element-interactions -->
      <div
        class="m-song"
        :aria-current="playingId === c.id ? 'true' : undefined"
        @click="tap(c)"
        @pointerdown="down(c, $event)"
        @pointermove="move"
        @pointerup="up"
        @pointercancel="up"
        @pointerleave="up"
        @contextmenu.prevent="context(c, $event)"
      >
        <button
          type="button"
          class="m-song-cover"
          :aria-label="
            (playingId === c.id && playing ? 'Pausar ' : 'Reproducir ') + (c.title || c.file)
          "
          @click.stop="coverTap(c)"
        >
          <CoverArt :id="coverId(c)" :size="96" :icon-size="20" :alt="''" />
          <span v-if="!editing && !picking" class="m-song-cover-veil" aria-hidden="true">
            <span v-if="playingId === c.id && playing" class="m-eq"><i></i><i></i><i></i></span>
            <Icon v-else :n="playingId === c.id ? 'pause' : 'play'" :t="18" />
          </span>
        </button>
        <div class="m-song-text">
          <div class="m-song-title">{{ c.title || c.file }}</div>
          <div class="m-song-sub">
            <Icon v-if="c.favorite" n="heartFull" :t="12" class="m-song-fav" />{{ sub(c) }}
          </div>
        </div>
        <template v-if="editing">
          <button
            type="button"
            class="m-icon"
            :disabled="i === 0"
            :aria-label="'Subir ' + (c.title || c.file)"
            @click.stop="emit('move', i, i - 1)"
          >
            <Icon n="up" :t="20" />
          </button>
          <button
            type="button"
            class="m-icon"
            :disabled="i === songs.length - 1"
            :aria-label="'Bajar ' + (c.title || c.file)"
            @click.stop="emit('move', i, i + 1)"
          >
            <Icon n="down" :t="20" />
          </button>
          <button
            type="button"
            class="m-icon m-danger"
            :aria-label="'Quitar de la lista ' + (c.title || c.file)"
            @click.stop="emit('remove', c)"
          >
            <Icon n="close" :t="18" />
          </button>
        </template>
        <!-- eligiendo varias: la casilla (la fila entera es la que se toca) -->
        <span
          v-else-if="picking"
          class="m-song-pick"
          role="checkbox"
          :aria-checked="isPicked(c) ? 'true' : 'false'"
          :aria-label="'Elegir ' + (c.title || c.file)"
        >
          <span class="pick-box" :class="{ on: isPicked(c) }" aria-hidden="true">
            <Icon v-if="isPicked(c)" n="check" :t="12" :weight="2.6" />
          </span>
        </span>
        <button
          v-else
          type="button"
          class="m-icon m-song-more"
          :aria-label="'Opciones de ' + (c.title || c.file)"
          @click.stop="emit('menu', $event, c)"
        >
          <Icon n="moreVertical" :t="20" />
        </button>
      </div>
      <transition name="m-expand">
        <div v-if="selectedId === c.id && !editing && !picking" class="m-song-actions">
          <button type="button" class="m-chip-btn m-primary" @click="emit('play', c)">
            <Icon :n="playingId === c.id && playing ? 'pause' : 'play'" :t="16" />
            {{ playingId === c.id && playing ? 'Pausar' : 'Reproducir' }}
          </button>
          <button type="button" class="m-chip-btn" @click="emit('study', c)">
            <Icon n="academic" :t="16" /> Estudiar
          </button>
          <button
            type="button"
            class="m-chip-btn"
            :disabled="!c.has_lyrics && !c.has_chords"
            @click="emit('lyrics', c)"
          >
            <Icon n="lyrics" :t="16" /> Letra
          </button>
        </div>
      </transition>
    </li>
    <!-- al llegar aquí se pintan más filas -->
    <li v-if="songs.length > shown.length" ref="more" class="m-songs-more" aria-hidden="true">
      {{ songs.length - shown.length }} más…
    </li>
  </ul>
</template>
