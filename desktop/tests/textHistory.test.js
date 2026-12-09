import { describe, it, expect } from 'vitest'
import { createTextHistory } from '../src/composables/textHistory.js'

/** Teclea `text` letra a letra sobre `base`, cada una 100 ms después. */
function type(h, base, text, t0 = 1000) {
  let v = base
  let t = t0
  for (const ch of text) {
    v += ch
    t += 100
    h.record(v, v.length, v.length, 'insertText', t)
  }
  return { value: v, time: t }
}

describe('el historial de la caja del chat', () => {
  it('lo tecleado seguido se deshace de una vez', () => {
    const h = createTextHistory()
    type(h, '', 'hola')
    expect(h.undo()?.value).toBe('')
    expect(h.undo()).toBeNull()
    expect(h.redo()?.value).toBe('hola')
    expect(h.redo()).toBeNull()
  })

  it('pegar una lista y borrarla sin querer: Ctrl+Z la devuelve', () => {
    const h = createTextHistory()
    const list = 'vigilia:\n1. Digno - Marcos Brunet\n2. Fiel - Majo y Dan'
    h.record(list, list.length, list.length, 'insertFromPaste', 1000)
    h.record('', 0, 0, 'deleteContentBackward', 1100)
    const back = h.undo()
    expect(back?.value).toBe(list)
    expect(h.redo()?.value).toBe('')
  })

  it('una pausa, un salto de línea o pasar de escribir a borrar abren otro paso', () => {
    const h = createTextHistory()
    const { value, time } = type(h, '', 'abc')
    h.record(value + 'd', 4, 4, 'insertText', time + 5000)
    expect(h.undo()?.value).toBe('abc')
    h.redo()
    h.record('abc', 3, 3, 'deleteContentBackward', time + 5100)
    expect(h.undo()?.value).toBe('abcd')
  })

  it('lo que cambia el código también se deshace, y escribir tras deshacer corta lo rehecho', () => {
    const h = createTextHistory()
    type(h, '', 'mensaje')
    h.record('', 0, 0, 'set', 5000) // enviado: la caja se vacía
    expect(h.undo()?.value).toBe('mensaje')
    h.record('mensaje!', 8, 8, 'insertText', 6000)
    expect(h.canRedo()).toBe(false)
  })

  it('guarda el cursor de cada paso y tiene un tope', () => {
    const h = createTextHistory({ limit: 3 })
    for (const [k, v] of ['a', 'ab', 'abc', 'abcd'].entries()) {
      h.record(v, 1, 1, 'insertFromPaste', 1000 + k * 5000)
    }
    expect(h.undo()?.value).toBe('abc')
    const st = h.undo()
    expect(st).toEqual({ value: 'ab', start: 1, end: 1 })
    expect(h.undo()).toBeNull()
  })
})
