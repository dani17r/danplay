<script setup>
/**
 * La cola del reproductor del celular, encima del reproductor entero.
 *
 * Va aparte del reproductor porque este se repinta con cada aviso de Rust
 * (cuatro por segundo: la hora y la barra) y la cola iba dentro: con «Tocar
 * todo» en la música del teléfono eran miles de filas repasadas cuatro veces
 * por segundo. Aquí solo cambia cuando cambia la cola, la canción o si suena.
 *
 * Y se pinta por tramos: un trozo alrededor de la que suena, y más con sus
 * botones (las de antes y las de después).
 */
import { ref, computed, watch, nextTick, onMounted } from 'vue'
import Icon from '../components/Icon.vue'
import { formatTime } from '../utils/format.js'

const props = defineProps({
  queue: { type: Array, required: true },
  /** el id de la que suena */
  currentId: { type: Number, default: null },
  playing: Boolean,
  /** de dónde salió («Mis pistas», una lista…) */
  origin: { type: String, default: '' }
})
const emit = defineEmits(['close', 'jump'])

/** Cuántas se enseñan antes y después de la que suena, y cuántas más cada vez. */
const BEFORE = 20
const AFTER = 100
const STEP = 200

const at = computed(() =>
  Math.max(
    0,
    props.queue.findIndex((s) => s.id === props.currentId)
  )
)
const from = ref(0)
const to = ref(0)
function around() {
  from.value = Math.max(0, at.value - BEFORE)
  to.value = Math.min(props.queue.length, at.value + AFTER)
}
around()
// otra cola: otra vez alrededor de la que suena
watch(() => props.queue, around)
// la que suena salió de lo que se ve (siguiente, aleatorio): se sigue
watch(at, (i) => {
  if (i < from.value || i >= to.value) around()
})
const rows = computed(() => props.queue.slice(from.value, to.value))

onMounted(() =>
  nextTick(() => document.querySelector('.m-queue-row.now')?.scrollIntoView?.({ block: 'center' }))
)
</script>

<template>
  <div class="m-queue" role="region" aria-label="Cola de reproducción">
    <div class="m-queue-head">
      <strong>Cola</strong>
      <span>{{ queue.length }} canciones · {{ origin }}</span>
      <button type="button" class="m-icon" aria-label="Cerrar la cola" @click="emit('close')">
        <Icon n="close" :t="22" />
      </button>
    </div>
    <ol class="m-queue-list" :start="from + 1">
      <li v-if="from > 0">
        <button type="button" class="m-queue-more" @click="from = Math.max(0, from - STEP)">
          Ver las {{ Math.min(STEP, from) }} de antes
        </button>
      </li>
      <li v-for="(s, i) in rows" :key="s.id">
        <button
          type="button"
          class="m-queue-row"
          :class="{ now: currentId === s.id }"
          :aria-current="currentId === s.id ? 'true' : undefined"
          @click="emit('jump', s.id)"
        >
          <span class="m-queue-n">
            <span v-if="currentId === s.id && playing" class="m-eq"><i></i><i></i><i></i></span>
            <template v-else>{{ from + i + 1 }}</template>
          </span>
          <span class="m-queue-text">
            <span class="m-queue-title">{{ s.title }}</span>
            <span class="m-queue-sub">{{ s.artist || '—' }}</span>
          </span>
          <span class="m-queue-dur">{{ s.duration ? formatTime(s.duration) : '' }}</span>
        </button>
      </li>
      <li v-if="to < queue.length">
        <button type="button" class="m-queue-more" @click="to = Math.min(queue.length, to + STEP)">
          Ver {{ Math.min(STEP, queue.length - to) }} más (quedan {{ queue.length - to }})
        </button>
      </li>
    </ol>
  </div>
</template>
