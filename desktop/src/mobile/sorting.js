// @ts-check
// El orden de la lista del celular (Mis pistas, Favoritas y la música del
// teléfono; una lista hecha a mano lleva su propio orden). Se ordena aquí:
// la app ya tiene todas las canciones de lo que se ve.

/**
 * @typedef {{id: string, label: string, phone?: boolean}} Sort
 * `phone: false`: no vale para la música del teléfono (no trae tono ni tempo).
 */

/** @type {Sort[]} */
export const SORTS = [
  { id: 'title', label: 'Título' },
  { id: 'artist', label: 'Artista' },
  { id: 'recent', label: 'Lo más reciente' },
  { id: 'key', label: 'Tono', phone: false },
  { id: 'bpm', label: 'Tempo', phone: false },
  { id: 'duration', label: 'Duración' }
]

const collator = new Intl.Collator('es', { sensitivity: 'base', numeric: true })
const text = (/** @type {any} */ v) => String(v ?? '').trim()
const number = (/** @type {any} */ v) => Number(v) || 0

/** Lo vacío, al final (una canción sin artista o sin tono no va la primera). */
function byText(/** @type {string} */ a, /** @type {string} */ b) {
  if (!a || !b) return a ? -1 : b ? 1 : 0
  return collator.compare(a, b)
}
/** De menos a más, y lo que no lo dice (0), al final. */
function byNumber(/** @type {number} */ a, /** @type {number} */ b) {
  if (!a || !b) return a ? -1 : b ? 1 : 0
  return a - b
}

/** El nombre del orden, para decirlo. @param {string} id */
export const sortLabel = (id) => (SORTS.find((s) => s.id === id) || SORTS[0]).label

/**
 * Las canciones en ese orden (una copia; el título desempata siempre).
 * @param {any[]} songs @param {string} by
 */
export function sortSongs(songs, by) {
  const title = (/** @type {any} */ a, /** @type {any} */ b) =>
    byText(text(a.title || a.file), text(b.title || b.file))
  /** @type {(a: any, b: any) => number} */
  const main =
    {
      artist: (/** @type {any} */ a, /** @type {any} */ b) =>
        byText(text(a.artist), text(b.artist)),
      recent: (/** @type {any} */ a, /** @type {any} */ b) => number(b.added) - number(a.added),
      key: (/** @type {any} */ a, /** @type {any} */ b) => byText(text(a.key), text(b.key)),
      bpm: (/** @type {any} */ a, /** @type {any} */ b) => byNumber(number(a.bpm), number(b.bpm)),
      duration: (/** @type {any} */ a, /** @type {any} */ b) =>
        byNumber(number(a.duration), number(b.duration))
    }[by] || (() => 0)
  return songs.slice().sort((a, b) => main(a, b) || title(a, b))
}
