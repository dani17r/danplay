/**
 * Deshacer y rehacer en una caja de texto, con su propio historial.
 *
 * El del navegador no basta: dentro de la app (WebKitGTK) Ctrl+Z en la caja
 * del chat no devolvía lo borrado, y además se pierde en cuanto el texto se
 * cambia desde el código (al enviar, al devolver un mensaje que falló). Aquí
 * cada cambio queda apuntado con dónde estaba el cursor:
 *
 * - lo tecleado seguido (letras, o borrar letra a letra) va en un solo paso,
 *   hasta una pausa, un salto de línea o un cambio de tipo (de escribir a
 *   borrar);
 * - pegar, cortar, arrastrar o borrar una selección es un paso por sí solo;
 * - lo que cambia el código (vaciar al enviar) también, así que Ctrl+Z tras
 *   enviar devuelve lo enviado.
 */

/** Lo que se teclea letra a letra: se junta en un paso. */
const TYPING = new Set([
  'insertText',
  'insertCompositionText',
  'deleteContentBackward',
  'deleteContentForward'
])

/**
 * @typedef {{value: string, start: number, end: number}} TextState
 */

/**
 * @param {{limit?: number, mergeMs?: number}} [opts]
 */
export function createTextHistory({ limit = 200, mergeMs = 1200 } = {}) {
  /** @type {TextState[]} */
  let stack = [{ value: '', start: 0, end: 0 }]
  let at = 0
  let lastKind = ''
  let lastTime = 0

  /** El texto que el historial cree que hay. */
  const current = () => stack[at].value

  /**
   * Apunta un cambio.
   * @param {string} value @param {number} start @param {number} end
   * @param {string} [kind]  el `inputType` del evento, o «set» si lo cambió el código
   * @param {number} [now]
   */
  function record(value, start, end, kind = 'set', now = Date.now()) {
    const top = stack[at]
    if (top.value === value) {
      top.start = start
      top.end = end
      return
    }
    // lo que se había deshecho deja de poder rehacerse
    stack = stack.slice(0, at + 1)
    const single = Math.abs(value.length - top.value.length) <= 2
    const merge =
      at > 0 &&
      TYPING.has(kind) &&
      kind === lastKind &&
      single &&
      now - lastTime < mergeMs &&
      !value.endsWith('\n')
    if (merge) {
      stack[at] = { value, start, end }
    } else {
      stack.push({ value, start, end })
      if (stack.length > limit) stack = stack.slice(stack.length - limit)
      at = stack.length - 1
    }
    lastKind = kind
    lastTime = now
  }

  /** Un paso atrás: el estado al que volver, o null si no hay. */
  function undo() {
    if (at === 0) return null
    at--
    lastKind = ''
    return { ...stack[at] }
  }

  /** Un paso adelante (lo deshecho), o null. */
  function redo() {
    if (at >= stack.length - 1) return null
    at++
    lastKind = ''
    return { ...stack[at] }
  }

  /** Empieza de cero con este texto. @param {string} value */
  function reset(value = '') {
    stack = [{ value, start: value.length, end: value.length }]
    at = 0
    lastKind = ''
  }

  return {
    record,
    undo,
    redo,
    reset,
    current,
    canUndo: () => at > 0,
    canRedo: () => at < stack.length - 1
  }
}
